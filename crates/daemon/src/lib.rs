//! The monism daemon: one process that owns the store, runs the lead loop, supervises workers,
//! and serves the HTTP API the CLI, desktop app and phone use.
//!
//! Request handlers record what you say directly in the store (so replies are instant even while
//! the lead is mid-thought) and wake the lead loop. Reads (the brief, messages) are queries and
//! never wait for the lead. Clients that stay open (the desktop app, the web UI) follow
//! `GET /v1/events`, which pushes the brief whenever it changes and each new lead message.
//!
//! The daemon also serves the web UI (`ui/dist`, embedded in release builds) at `/`. The page
//! holds no data; it asks for the token (`monism open` hands it over in the URL fragment).

pub mod client;
pub mod logview;
mod transcripts;
mod ui;

pub use monism_home as paths;

use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{self, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::Stream;
use monism_core::intake::{self, IntakeError};
use monism_core::{Clock, Core, WorkerPool};
use monism_protocol::api::{
    Ack, ActRequest, AnswerRequest, AnswerResponse, AskRequest, AskResponse, ErrorBody, LogPage, Messages, SayRequest,
    StopResponse, StreamEvent, TaskTrace, UiEvents,
};
use monism_protocol::{Brief, Card, CardId, Decision, DecisionId, MessageId, Notification, SignalKind, TaskId};
use monism_store::{LogQuery, Store, StoreError};
use std::collections::VecDeque;
use std::convert::Infallible;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Notify, broadcast, watch};
use tokio::time::MissedTickBehavior;
use tower_http::cors::CorsLayer;

pub struct AppState {
    pub store: Store,
    pub pool: WorkerPool,
    pub clock: Arc<dyn Clock>,
    /// Wakes the lead loop when something new was recorded.
    pub wake: Arc<Notify>,
    /// Tells live clients that something may have changed (they re-check the brief).
    pub changed: watch::Sender<()>,
    /// Set when the daemon is shutting down, so live streams end and shutdown isn't held up.
    pub closing: watch::Sender<bool>,
    /// What the lead is doing right now (shared with the lead's core).
    pub activity: monism_core::Activity,
    /// Bearer token every request (except health and the UI's static files) must carry.
    pub token: String,
    /// Notifications for the desktop app to post (see [`DesktopNotifier`]).
    pub notifications: Notifications,
    /// Answers questions about decisions (the lead's model). Without one, questions get "no
    /// one to ask".
    pub chat: std::sync::OnceLock<Arc<dyn monism_core::LeadModel>>,
}

impl AppState {
    pub fn new(
        store: Store,
        pool: WorkerPool,
        clock: Arc<dyn Clock>,
        activity: monism_core::Activity,
        token: String,
        notifications: Notifications,
    ) -> Arc<AppState> {
        Arc::new(AppState {
            store,
            pool,
            clock,
            wake: Arc::default(),
            changed: watch::Sender::new(()),
            closing: watch::Sender::new(false),
            activity,
            token,
            notifications,
            chat: std::sync::OnceLock::new(),
        })
    }

    /// Answer question `index` about decision `id` in the background, then tell live clients.
    fn answer_question(self: &Arc<Self>, id: DecisionId, index: usize) {
        let s = self.clone();
        tokio::spawn(async move {
            let done = match s.chat.get() {
                Some(model) => monism_core::discuss::answer(&s.store, &**model, &*s.clock, id, index).await,
                None => s
                    .store
                    .answer_asked(
                        id,
                        index,
                        Err("No one to ask: monism runs without a lead model.".into()),
                        s.clock.now(),
                    )
                    .await
                    .map(drop),
            };
            if let Err(e) = done {
                tracing::error!(decision = %id, error = %e, "couldn't keep the answer to a question");
            }
            s.changed.send_replace(());
        });
    }

    /// Answer the questions a restart left unanswered.
    pub async fn answer_open_questions(self: &Arc<Self>) -> Result<(), StoreError> {
        for d in self.store.open_decisions().await? {
            for (i, a) in d.asked.iter().enumerate() {
                if a.answer.is_none() && a.error.is_none() {
                    self.answer_question(d.id, i);
                }
            }
        }
        Ok(())
    }

    /// Something was recorded: wake the lead and tell live clients.
    fn recorded(&self) {
        self.wake.notify_one();
        self.changed.send_replace(());
    }
}

pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(ErrorBody { error: self.1 })).into_response()
    }
}

impl From<StoreError> for ApiError {
    fn from(e: StoreError) -> Self {
        let status = match &e {
            StoreError::NotFound(_) => StatusCode::NOT_FOUND,
            StoreError::AlreadyAnswered(_) => StatusCode::CONFLICT,
            _ => {
                tracing::error!(error = %e, "store error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        ApiError(status, e.to_string())
    }
}

impl From<IntakeError> for ApiError {
    fn from(e: IntakeError) -> Self {
        match e {
            IntakeError::Store(e) => e.into(),
            IntakeError::NotFound(_) | IntakeError::NoCard(_) => ApiError(StatusCode::NOT_FOUND, e.to_string()),
            IntakeError::AlreadyAnswered(_) => ApiError(StatusCode::CONFLICT, e.to_string()),
            IntakeError::InvalidAnswer(_) | IntakeError::Empty => ApiError(StatusCode::BAD_REQUEST, e.to_string()),
        }
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;
type Shared = State<Arc<AppState>>;

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn require_token(State(s): Shared, req: Request, next: Next) -> Result<Response, ApiError> {
    let presented =
        req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    match presented {
        Some(t) if constant_time_eq(t.as_bytes(), s.token.as_bytes()) => Ok(next.run(req).await),
        _ => Err(ApiError(StatusCode::UNAUTHORIZED, "missing or wrong token".into())),
    }
}

fn decision_id(raw: &str) -> Result<DecisionId, ApiError> {
    raw.parse().map_err(|e: monism_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

fn card_id(raw: &str) -> Result<CardId, ApiError> {
    raw.parse().map_err(|e: monism_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

fn task_id(raw: &str) -> Result<TaskId, ApiError> {
    raw.parse().map_err(|e: monism_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

/// Which client sent a request (`cli`, `desktop`, `browser`), from the `X-Monism-Client` header.
pub const CLIENT_HEADER: &str = "x-monism-client";

fn client_of(headers: &axum::http::HeaderMap) -> String {
    headers.get(CLIENT_HEADER).and_then(|v| v.to_str().ok()).map_or("unknown", |c| c).chars().take(40).collect()
}

/// Log requests that changed something, and every failed request, to the raw log (kind `api`).
/// Reads aren't logged: the live stream and polling would drown everything else.
async fn record_requests(State(s): Shared, req: Request, next: Next) -> Response {
    let (method, path, client) = (req.method().clone(), req.uri().path().to_string(), client_of(req.headers()));
    let started = std::time::Instant::now();
    let resp = next.run(req).await;
    let status = resp.status();
    let changed = method != Method::GET && method != Method::OPTIONS && path != "/v1/ui-events";
    if path.starts_with("/v1/")
        && path != "/v1/health"
        && (changed || status.is_client_error() || status.is_server_error())
    {
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(%method, %path, status = status.as_u16(), ms, %client, "request");
        let entry = serde_json::json!({"method": method.as_str(), "path": path, "status": status.as_u16(), "ms": ms, "client": client});
        if let Err(e) = s.store.append_log(s.clock.now(), "api", None, &entry).await {
            tracing::warn!(error = %e, "couldn't log a request");
        }
    }
    resp
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"ok": true, "version": env!("CARGO_PKG_VERSION")}))
}

async fn brief(State(s): Shared) -> ApiResult<Brief> {
    Ok(Json(monism_core::brief::build(&s.store).await?))
}

async fn say(State(s): Shared, Json(req): Json<SayRequest>) -> ApiResult<Ack> {
    let (signal, ack) = intake::say(&s.store, s.clock.now(), &req.text).await?;
    if signal.kind == SignalKind::Stop {
        // Don't wait for the lead loop, which may be mid-way through a model call.
        s.pool.stop_all().await;
    }
    s.recorded();
    Ok(Json(ack))
}

#[derive(serde::Deserialize)]
struct After {
    after: Option<MessageId>,
}

#[derive(serde::Deserialize)]
struct StreamParams {
    after: Option<MessageId>,
    /// The client posts notifications itself (the desktop app).
    #[serde(default)]
    notify: bool,
}

async fn messages(State(s): Shared, Query(q): Query<After>) -> ApiResult<Messages> {
    Ok(Json(Messages { messages: s.store.messages_after(q.after.unwrap_or(MessageId(0))).await? }))
}

/// How many earlier messages a new live stream starts with when the client hasn't seen any.
const RECENT_MESSAGES: u32 = 20;

/// Logs a live client connecting, and (when the stream is dropped) disconnecting.
struct Connected {
    state: Arc<AppState>,
    client: String,
    since: std::time::Instant,
}

impl Connected {
    async fn open(state: Arc<AppState>, client: String) -> Connected {
        let entry = serde_json::json!({"client": client});
        if let Err(e) = state.store.append_log(state.clock.now(), "stream_opened", None, &entry).await {
            tracing::warn!(error = %e, "couldn't log a connection");
        }
        Connected { state, client, since: std::time::Instant::now() }
    }
}

impl Drop for Connected {
    fn drop(&mut self) {
        let (state, client) = (self.state.clone(), std::mem::take(&mut self.client));
        let seconds = self.since.elapsed().as_secs();
        if let Ok(rt) = tokio::runtime::Handle::try_current() {
            rt.spawn(async move {
                let entry = serde_json::json!({"client": client, "seconds": seconds});
                let _ = state.store.append_log(state.clock.now(), "stream_closed", None, &entry).await;
            });
        }
    }
}

/// One client's live stream: what it has been sent so far, and what's queued for it.
struct Live {
    _connected: Connected,
    state: Arc<AppState>,
    changed: watch::Receiver<()>,
    activity: watch::Receiver<Option<monism_protocol::LeadActivity>>,
    /// What the lead was doing when the client connected, sent after the first brief.
    initial_activity: Option<monism_protocol::LeadActivity>,
    closing: watch::Receiver<bool>,
    /// Notifications to pass on, for a client that posts them.
    notifications: Option<broadcast::Receiver<Notification>>,
    sent_brief: Option<Brief>,
    last_message: Option<MessageId>,
    queue: VecDeque<StreamEvent>,
}

impl Live {
    /// Queue any new messages, then the brief if it changed since we last sent it. (Messages
    /// first: the lead's "Starting on it" reads before the card the new worker raises.)
    async fn refresh(&mut self) -> Result<(), StoreError> {
        let messages = match self.last_message {
            Some(after) => self.state.store.messages_after(after).await?,
            None => self.state.store.last_messages(RECENT_MESSAGES).await?,
        };
        self.last_message = Some(messages.last().map_or(self.last_message.unwrap_or(MessageId(0)), |m| m.id));
        self.queue.extend(messages.into_iter().map(StreamEvent::Message));
        let brief = monism_core::brief::build(&self.state.store).await?;
        if self.sent_brief.as_ref() != Some(&brief) {
            self.sent_brief = Some(brief.clone());
            self.queue.push_back(StreamEvent::Brief(brief));
        }
        Ok(())
    }

    async fn next(&mut self) -> Option<StreamEvent> {
        loop {
            if let Some(ev) = self.queue.pop_front() {
                return Some(ev);
            }
            tokio::select! {
                biased; // what the lead is doing now goes out before slower brief updates
                activity = self.activity.changed() => {
                    activity.ok()?;
                    let now = self.activity.borrow_and_update().clone();
                    self.queue.push_back(StreamEvent::Activity(now));
                    continue;
                }
                Some(n) = next_notification(self.notifications.as_mut()) => {
                    self.queue.push_back(StreamEvent::Notification(n));
                    continue;
                }
                changed = self.changed.changed() => changed.ok()?,
                _ = self.closing.wait_for(|closing| *closing) => return None,
            }
            // Coalesce a burst of changes (a worker's tool calls) into one look at the store.
            tokio::time::sleep(Duration::from_millis(25)).await;
            self.changed.mark_unchanged();
            if let Err(e) = self.refresh().await {
                tracing::warn!(error = %e, "live stream: reading the brief failed");
            }
            if let Some(now) = self.initial_activity.take() {
                self.queue.push_back(StreamEvent::Activity(Some(now)));
            }
        }
    }
}

/// The next notification for a client that posts them; never ready for one that doesn't. One
/// that fell behind skips what it missed (a notification late is worse than none).
async fn next_notification(rx: Option<&mut broadcast::Receiver<Notification>>) -> Option<Notification> {
    let Some(rx) = rx else { return std::future::pending().await };
    loop {
        match rx.recv().await {
            Ok(n) => return Some(n),
            Err(broadcast::error::RecvError::Lagged(_)) => {}
            Err(broadcast::error::RecvError::Closed) => return std::future::pending().await,
        }
    }
}

/// `GET /v1/events`: server-sent events, see [`StreamEvent`]. Starts with the brief and the last
/// few messages (or those after `?after=`), then follows changes. `?notify=true`: this client
/// posts notifications, so they come here instead of going out from the daemon.
async fn events(
    State(s): Shared,
    headers: axum::http::HeaderMap,
    Query(q): Query<StreamParams>,
) -> Sse<impl Stream<Item = Result<sse::Event, Infallible>>> {
    let mut changed = s.changed.subscribe();
    changed.mark_changed(); // send the current state right away
    let activity = s.activity.subscribe();
    let live = Live {
        initial_activity: s.activity.current(),
        activity,
        _connected: Connected::open(s.clone(), client_of(&headers)).await,
        closing: s.closing.subscribe(),
        notifications: q.notify.then(|| s.notifications.subscribe()),
        state: s,
        changed,
        sent_brief: None,
        last_message: q.after,
        queue: VecDeque::new(),
    };
    let stream = futures_util::stream::unfold(live, |mut live| async move {
        let ev = live.next().await?;
        let data = match &ev {
            StreamEvent::Brief(b) => serde_json::to_string(b),
            StreamEvent::Message(m) => serde_json::to_string(m),
            StreamEvent::Activity(a) => serde_json::to_string(a),
            StreamEvent::Notification(n) => serde_json::to_string(n),
        }
        .expect("protocol types serialize");
        Some((Ok(sse::Event::default().event(ev.name()).data(data)), live))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

async fn decision(State(s): Shared, Path(id): Path<String>) -> ApiResult<Decision> {
    Ok(Json(s.store.decision(decision_id(&id)?).await?))
}

async fn answer(State(s): Shared, Path(id): Path<String>, Json(req): Json<AnswerRequest>) -> ApiResult<AnswerResponse> {
    let r = intake::answer(&s.store, s.clock.now(), decision_id(&id)?, &req.answer, req.scope, req.reason).await?;
    s.recorded();
    Ok(Json(r))
}

/// `POST /v1/decisions/{id}/ask`: a question about an open decision. It's kept with the
/// decision at once; the answer follows in the brief.
async fn ask(State(s): Shared, Path(id): Path<String>, Json(req): Json<AskRequest>) -> ApiResult<AskResponse> {
    let question = req.question.trim();
    if question.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "the question is empty".into()));
    }
    let (d, index) = s.store.ask_about(decision_id(&id)?, question, s.clock.now()).await?;
    s.changed.send_replace(());
    s.answer_question(d.id, index);
    Ok(Json(AskResponse { decision_id: d.id, index: u32::try_from(index).unwrap_or(u32::MAX) }))
}

#[derive(serde::Deserialize)]
struct LogParams {
    after: Option<i64>,
    /// `t3` or `3`.
    task: Option<String>,
    /// Comma-separated kinds.
    kind: Option<String>,
    limit: Option<u32>,
    tail: Option<u32>,
}

/// Most entries one request returns.
const LOG_PAGE_MAX: u32 = 5000;

/// `GET /v1/log`: the raw log, oldest first. `?tail=n` for the last `n`; `?after=seq` to page
/// or follow; `?task=t3`, `?kind=worker_event,lead_step` to filter.
async fn log(State(s): Shared, Query(p): Query<LogParams>) -> ApiResult<LogPage> {
    let q = LogQuery {
        after: p.after.unwrap_or(0),
        task: p.task.as_deref().map(task_id).transpose()?,
        kinds: p
            .kind
            .iter()
            .flat_map(|k| k.split(','))
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(str::to_string)
            .collect(),
        limit: Some(p.limit.unwrap_or(1000).min(LOG_PAGE_MAX)),
        tail: p.tail.map(|n| n.min(LOG_PAGE_MAX)),
    };
    Ok(Json(LogPage { entries: s.store.log(&q).await? }))
}

#[derive(serde::Deserialize)]
struct UsageParams {
    days: Option<u32>,
    top: Option<u32>,
}

/// `GET /v1/usage?days=7&top=10`: tokens and cost per who, agent and model, and the costliest
/// tasks, over the last `days` days.
async fn usage(State(s): Shared, Query(p): Query<UsageParams>) -> ApiResult<monism_protocol::UsageReport> {
    let since = s.clock.now() - chrono::TimeDelta::days(i64::from(p.days.unwrap_or(7).clamp(1, 3650)));
    Ok(Json(s.store.usage_report(since, p.top.unwrap_or(10).min(100)).await?))
}

/// `GET /v1/tasks/{id}/trace`.
async fn trace(State(s): Shared, Path(id): Path<String>) -> ApiResult<TaskTrace> {
    let id = task_id(&id)?;
    let task = s.store.task(id).await?;
    let decisions = s.store.decisions_for_task(id).await?;
    let log = s.store.log(&LogQuery { task: Some(id), ..LogQuery::default() }).await?;
    let transcript = match (&task.native_session_id, task.backend.as_str()) {
        (Some(session), "claude") => transcripts::claude(session).map(|p| p.display().to_string()),
        _ => None,
    };
    Ok(Json(TaskTrace { task, decisions, log, transcript }))
}

/// Most panel events one request may carry.
const UI_BATCH_MAX: usize = 200;
/// Largest `detail` kept, as JSON text.
const UI_DETAIL_MAX: usize = 4000;

/// `POST /v1/ui-events`: what you did in the panel, into the raw log (kind `ui`).
async fn ui_events(State(s): Shared, Json(batch): Json<UiEvents>) -> Result<StatusCode, ApiError> {
    if batch.events.len() > UI_BATCH_MAX {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("at most {UI_BATCH_MAX} events per request")));
    }
    let client: String = batch.client.chars().take(40).collect();
    for ev in batch.events {
        let task = ev.detail.get("task_id").and_then(serde_json::Value::as_i64).map(TaskId);
        let detail =
            if ev.detail.to_string().len() > UI_DETAIL_MAX { serde_json::json!({"clipped": true}) } else { ev.detail };
        let entry = serde_json::json!({"client": client, "event": ev.event, "detail": detail, "client_at": ev.at});
        s.store.append_log(s.clock.now(), "ui", task, &entry).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/cards/{id}/act`: start one of the card's next steps.
async fn act(State(s): Shared, Path(id): Path<String>, Json(req): Json<ActRequest>) -> ApiResult<Ack> {
    let (_, ack) = intake::act(&s.store, s.clock.now(), card_id(&id)?, req.index).await?;
    s.recorded();
    Ok(Json(ack))
}

/// `POST /v1/cards/{id}/dismiss`: put a card away. Dismissing it again is fine.
async fn dismiss_card(State(s): Shared, Path(id): Path<String>) -> ApiResult<Card> {
    let card = s.store.dismiss_card(card_id(&id)?, s.clock.now()).await?;
    s.changed.send_replace(());
    Ok(Json(card))
}

async fn stop(State(s): Shared) -> ApiResult<StopResponse> {
    let stopped = s.pool.stop_all().await;
    intake::stop(&s.store, s.clock.now()).await?;
    s.recorded();
    Ok(Json(StopResponse { stopped_tasks: stopped }))
}

/// Pages that may call the API from another origin: the desktop app's webview and the UI's dev
/// server. Every call still needs the token; this only lets those pages read the responses.
const ALLOWED_ORIGINS: [&str; 4] =
    ["tauri://localhost", "http://tauri.localhost", "http://localhost:5173", "http://127.0.0.1:5173"];

pub fn router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/v1/brief", get(brief))
        .route("/v1/events", get(events))
        .route("/v1/messages", post(say).get(messages))
        .route("/v1/decisions/{id}", get(decision))
        .route("/v1/decisions/{id}/answer", post(answer))
        .route("/v1/decisions/{id}/ask", post(ask))
        .route("/v1/stop", post(stop))
        .route("/v1/log", get(log))
        .route("/v1/usage", get(usage))
        .route("/v1/tasks/{id}/trace", get(trace))
        .route("/v1/ui-events", post(ui_events))
        .route("/v1/cards/{id}/dismiss", post(dismiss_card))
        .route("/v1/cards/{id}/act", post(act))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_token));
    let cors = CorsLayer::new()
        .allow_origin(ALLOWED_ORIGINS.map(HeaderValue::from_static))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::HeaderName::from_static(CLIENT_HEADER)]);
    Router::new()
        .route("/v1/health", get(health))
        .merge(api)
        .fallback(ui::serve)
        .layer(middleware::from_fn_with_state(state.clone(), record_requests))
        .layer(cors)
        .with_state(state)
}

enum Wake {
    Worker(Option<Box<(TaskId, monism_core::pool::WorkerEvent)>>),
    Intake,
    Tick,
    Shutdown,
}

/// The lead loop: settle, then sleep until something is recorded, a worker does something, or
/// the timer fires (silence checks, notification batches). On shutdown it stops every worker:
/// they run in their own process groups, so a Ctrl-C on the daemon never reaches them.
pub async fn run_lead(
    mut core: Core,
    wake: Arc<Notify>,
    changed: watch::Sender<()>,
    tick: Duration,
    mut shutdown: watch::Receiver<bool>,
) {
    match core.recover().await {
        Ok(resumed) if !resumed.is_empty() => tracing::info!(?resumed, "resumed workers after restart"),
        Ok(_) => {}
        Err(e) => tracing::error!(error = %e, "recovery failed"),
    }
    let mut interval = tokio::time::interval(tick);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let settled = core.run_until_idle().await;
        changed.send_replace(());
        if let Err(e) = settled {
            tracing::error!(error = %e, "lead loop error");
            tokio::time::sleep(Duration::from_secs(1)).await; // don't spin on a persistent failure
        }
        let woke = tokio::select! {
            ev = core.next_worker_event() => Wake::Worker(ev.map(Box::new)),
            () = wake.notified() => Wake::Intake,
            _ = interval.tick() => Wake::Tick,
            _ = shutdown.changed() => Wake::Shutdown,
        };
        let result = match woke {
            Wake::Worker(Some(ev)) => core.ingest(vec![*ev]).await,
            Wake::Worker(None) | Wake::Shutdown => break,
            Wake::Tick => core.tick().await,
            Wake::Intake => Ok(()),
        };
        changed.send_replace(());
        if let Err(e) = result {
            tracing::error!(error = %e, "lead loop error");
        }
    }
    let stopping = core.pool().stop_all().await;
    if !stopping.is_empty() {
        tracing::info!(?stopping, "stopping workers");
        // Give them their grace period; the pool drops (and kills) whatever is left.
        let _ = tokio::time::timeout(Duration::from_secs(5), async {
            while !core.pool().live_tasks().is_empty() {
                if let Some(ev) = core.next_worker_event().await {
                    let _ = core.ingest(vec![ev]).await;
                }
            }
        })
        .await;
    }
}

/// Serve the API and run the lead until `shutdown` resolves. Returns an error if the lead loop
/// or the server stops on its own (a panic, a fatal error), so a supervisor such as launchd can
/// restart the daemon instead of it answering "Got it." to messages nobody will handle.
pub async fn serve(
    listener: tokio::net::TcpListener,
    state: Arc<AppState>,
    core: Core,
    tick: Duration,
    shutdown: impl Future<Output = ()> + Send,
) -> anyhow::Result<()> {
    if let Err(e) = state.answer_open_questions().await {
        tracing::error!(error = %e, "couldn't pick up unanswered questions");
    }
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut lead = tokio::spawn(run_lead(core, state.wake.clone(), state.changed.clone(), tick, stop_rx.clone()));
    let closing = state.closing.clone();
    let mut server_stop = stop_rx;
    let server = axum::serve(listener, router(state)).with_graceful_shutdown(async move {
        let _ = server_stop.changed().await;
    });
    let mut server = tokio::spawn(server.into_future());

    let outcome = tokio::select! {
        r = &mut lead => Err(anyhow::anyhow!("the lead loop stopped unexpectedly: {r:?}")),
        r = &mut server => Err(anyhow::anyhow!("the HTTP server stopped unexpectedly: {r:?}")),
        () = shutdown => Ok(()),
    };
    let _ = stop_tx.send(true);
    // End live streams, or graceful shutdown would wait for them forever.
    closing.send_replace(true);
    // Only wait for what's still running: a finished JoinHandle must not be polled again.
    if !lead.is_finished() {
        let _ = tokio::time::timeout(Duration::from_secs(10), &mut lead).await;
    }
    if !server.is_finished() {
        let _ = tokio::time::timeout(Duration::from_secs(5), &mut server).await;
    }
    outcome
}

/// Where notifications go out: to the desktop apps following the event stream, which post them
/// as monism (its name and icon).
#[derive(Clone)]
pub struct Notifications(broadcast::Sender<Notification>);

impl Default for Notifications {
    fn default() -> Self {
        Notifications(broadcast::Sender::new(16))
    }
}

impl Notifications {
    fn subscribe(&self) -> broadcast::Receiver<Notification> {
        self.0.subscribe()
    }

    /// Hand `n` to the desktop apps listening; `false` when none is.
    pub fn post(&self, n: &Notification) -> bool {
        self.0.send(n.clone()).is_ok()
    }
}

/// Desktop notifications: posted by the desktop app when it's running, else (on macOS) through
/// `osascript`, which shows them as Script Editor's. Logged everywhere.
pub struct DesktopNotifier(pub Notifications);

impl monism_core::Notifier for DesktopNotifier {
    fn send(&self, n: &Notification) {
        let posted = self.0.post(n);
        tracing::info!(priority = n.priority.as_str(), title = %n.title, by_app = posted, "notify");
        #[cfg(target_os = "macos")]
        if !posted {
            let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            let script = format!(
                "display notification \"{}\" with title \"monism\" subtitle \"{}\"",
                esc(&n.body),
                esc(&n.title)
            );
            // tokio reaps the child once it exits, so this never leaves a zombie behind.
            if let Err(e) = tokio::process::Command::new("osascript").args(["-e", &script]).spawn() {
                tracing::warn!(error = %e, "desktop notification failed");
            }
        }
    }
}
