//! The Pico daemon: one process that owns the store, runs the lead loop, supervises workers,
//! and serves the HTTP API the CLI, desktop app and phone use.
//!
//! Request handlers record what you say directly in the store (so replies are instant even while
//! the lead is mid-thought) and wake the lead loop. Reads (the brief, messages) are queries and
//! never wait for the lead. Clients that stay open (the desktop app, the web UI) follow
//! `GET /v1/events`, which pushes the brief whenever it changes and each new lead message.
//!
//! The daemon also serves the web UI (`ui/dist`, embedded in release builds) at `/`. The page
//! holds no data; it asks for the token (`pico open` hands it over in the URL fragment).

pub mod attachments;
pub mod client;
pub mod island;
pub mod links;
pub mod logview;
pub mod preview;
pub mod prs;
pub mod push;
pub mod signin;
pub mod slack;
pub mod suggest;
mod transcripts;
mod ui;
pub mod usage;

pub use pico_home as paths;

use axum::extract::{Extension, Path, Query, Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{self, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::Stream;
use pico_core::intake::{self, IntakeError};
use pico_core::{Clock, Core, WorkerPool};
use pico_protocol::api::{
    Ack, ActRequest, AnswerRequest, AnswerResponse, AskRequest, AskResponse, Attachment, Devices, DismissRequest,
    ErrorBody, IslandRegistration, LaterRequest, LinkOffer, LinkRequest, LinkResponse, LogPage, Messages,
    ProjectMoveRequest, ProjectRenameRequest, ProjectSpaceRequest, PushEnv, PushRegistration, PushTest, SayRequest,
    SendRequest, StopResponse, StreamEvent, Suggestion, Tailnet, TaskTrace, UiEvents,
};
use pico_protocol::{Brief, Card, CardId, Decision, DecisionId, MessageId, Notification, SignalKind, TaskId};
use pico_store::{LogQuery, Store, StoreError};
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
    pub activity: pico_core::Activity,
    /// Bearer token every request (except health and the UI's static files) must carry.
    pub token: String,
    /// Notifications for the desktop app to post (see [`DesktopNotifier`]).
    pub notifications: Notifications,
    /// Answers questions about decisions (the lead's model). Without one, questions get "no
    /// one to ask".
    pub chat: std::sync::OnceLock<Arc<dyn pico_core::LeadModel>>,
    /// Sends the replies you approve (Slack), while it's connected.
    pub replies: std::sync::RwLock<Option<Arc<dyn ReplySender>>>,
    /// Slack's connection, for `GET /v1/slack`.
    pub slack: watch::Sender<pico_protocol::api::SlackStatus>,
    /// Where Slack's tokens live. Unset (tests): Slack is off.
    pub slack_files: std::sync::OnceLock<slack::SlackFiles>,
    /// `[slack] channels` from the config, until channels are set in Settings.
    pub slack_default_channels: std::sync::OnceLock<Vec<String>>,
    /// Tells the Slack watcher to look again (connected, disconnected, other channels).
    pub slack_reload: Notify,
    /// Look at the sign-ins (AWS) again now.
    pub signin_check: Notify,
    /// What the lead runs on changed (Settings → Agents): build it again.
    pub relead: Notify,
    /// What the lead runs on now (set by the daemon each time it's built).
    pub lead_in_use: std::sync::RwLock<Option<pico_protocol::ModelChoice>>,
    /// The config, for what workers run on. Unset (tests): not said.
    pub config: std::sync::OnceLock<pico_core::Config>,
    /// Slack's Web API, while connected: reading, finding people, drafting.
    pub slack_client: std::sync::RwLock<Option<pico_slack::Client>>,
    /// Where the files you attach are kept. Unset: attaching isn't available.
    pub attachments: std::sync::OnceLock<std::path::PathBuf>,
    /// Developer mode (Settings), shared with the lead: ids in the panel, and the heavy logs.
    pub developer: pico_core::developer::Developer,
    /// How much work may do without asking (shared with the lead).
    pub access: std::sync::OnceLock<pico_core::access::AccessMode>,
    /// The projects on this machine, for suggestions (the daemon sets the folders to look in).
    pub projects: std::sync::Mutex<pico_core::projects::Projects>,
    /// Slack's directory, for suggestions.
    pub people: suggest::People,
    /// What links are, kept for showing them as mentions.
    pub previews: preview::Previews,
    /// Slack's channels, kept for suggestions.
    pub channels: suggest::Channels,
    /// Phones linked to this Mac (over Tailscale).
    pub links: links::Links,
    /// The port the API is on: phones reach it there on the tailnet too.
    pub port: std::sync::OnceLock<u16>,
    /// The agent accounts Pico runs on (the workers' and the lead's), for their usage.
    pub agents: std::sync::OnceLock<Vec<usage::Agent>>,
    /// Apple's push service, for notifications on the phones.
    pub push: std::sync::OnceLock<Arc<push::Apns>>,
    /// How long anything held waits, instead of Settings' seconds (tests make it short).
    pub send_delay: std::sync::RwLock<Option<Duration>>,
    /// One reply going out, or one undo, at a time: an undo never races its reply out the door.
    pub sends: tokio::sync::Mutex<()>,
}

impl AppState {
    /// How long something of `kind` you send or decide waits before it counts, so you can take
    /// it back (Settings → Undo); None: it counts at once.
    pub async fn held_for(&self, kind: pico_protocol::HoldKind) -> Result<Option<Duration>, StoreError> {
        let wait = pico_core::hold::load(&self.store).await?.of(kind);
        let instead = *self.send_delay.read().unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(wait.map(|w| instead.unwrap_or(w)))
    }
}

/// Sends a reply you approved to where it goes (Slack), as you.
#[async_trait::async_trait]
pub trait ReplySender: Send + Sync {
    /// Ok once it's out; Err says why not, in plain words.
    async fn send(&self, reply: &pico_protocol::ReplyDraft, text: &str) -> Result<(), String>;
    /// React to message `ts` in `channel` with emoji `name` (no colons), as you.
    async fn react(&self, channel: &str, ts: &str, name: &str) -> Result<(), String>;
}

impl AppState {
    pub fn new(
        store: Store,
        pool: WorkerPool,
        clock: Arc<dyn Clock>,
        activity: pico_core::Activity,
        token: String,
        notifications: Notifications,
        developer: pico_core::developer::Developer,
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
            replies: std::sync::RwLock::default(),
            slack: watch::Sender::new(pico_protocol::api::SlackStatus::default()),
            slack_files: std::sync::OnceLock::new(),
            slack_default_channels: std::sync::OnceLock::new(),
            slack_reload: Notify::new(),
            signin_check: Notify::new(),
            relead: Notify::new(),
            lead_in_use: std::sync::RwLock::default(),
            config: std::sync::OnceLock::new(),
            slack_client: std::sync::RwLock::default(),
            attachments: std::sync::OnceLock::new(),
            developer,
            projects: std::sync::Mutex::default(),
            people: suggest::People::default(),
            previews: preview::Previews::default(),
            channels: suggest::Channels::default(),
            links: links::Links::default(),
            port: std::sync::OnceLock::new(),
            agents: std::sync::OnceLock::new(),
            push: std::sync::OnceLock::new(),
            access: std::sync::OnceLock::new(),
            send_delay: std::sync::RwLock::new(None),
            sends: tokio::sync::Mutex::new(()),
        })
    }

    /// Who sends approved replies (None while Slack isn't connected).
    pub fn set_replies(&self, sender: Option<Arc<dyn ReplySender>>) {
        *self.replies.write().unwrap_or_else(std::sync::PoisonError::into_inner) = sender;
    }

    /// Answer question `index` about decision `id` in the background, then tell live clients.
    fn answer_question(self: &Arc<Self>, id: DecisionId, index: usize) {
        let s = self.clone();
        tokio::spawn(async move {
            let done = match s.chat.get() {
                Some(model) => pico_core::discuss::answer(&s.store, &**model, &*s.clock, id, index).await,
                None => s
                    .store
                    .answer_asked(
                        id,
                        index,
                        Err("No one to ask: Pico runs without a lead model.".into()),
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

    /// Answer quick question `signal` beside the lead (see `pico_core::quick`); the lead takes it
    /// when it's handed over.
    fn quick_answer(
        self: &Arc<Self>,
        signal: pico_protocol::Signal,
        question: String,
        model: Arc<dyn pico_core::LeadModel>,
    ) {
        let s = self.clone();
        tokio::spawn(async move {
            match pico_core::quick::answer(&s.store, &*model, &*s.clock, &signal, &question).await {
                Ok(pico_core::quick::Outcome::Answered) => s.changed.send_replace(()),
                Ok(pico_core::quick::Outcome::HandedOff(_)) => s.recorded(),
                Err(e) => {
                    tracing::error!(signal = %signal.id, error = %e, "a quick answer failed; the lead takes it");
                    if let Err(e) = s.store.release_signal(signal.id).await {
                        tracing::error!(signal = %signal.id, error = %e, "couldn't hand a quick question to the lead");
                    }
                    s.recorded();
                }
            }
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

impl From<pico_core::camera::CameraError> for ApiError {
    fn from(e: pico_core::camera::CameraError) -> Self {
        match e {
            pico_core::camera::CameraError::Store(e) => e.into(),
            pico_core::camera::CameraError::Invalid(why) => ApiError(StatusCode::BAD_REQUEST, why),
        }
    }
}

impl From<pico_core::people::LearnError> for ApiError {
    fn from(e: pico_core::people::LearnError) -> Self {
        match e {
            pico_core::people::LearnError::Store(e) => e.into(),
            pico_core::people::LearnError::Invalid(why) => ApiError(StatusCode::BAD_REQUEST, why),
        }
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;
type Shared = State<Arc<AppState>>;

pub(crate) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Every API call carries a token: this Mac's (never accepted over the tailnet), or a linked
/// phone's. Who it was goes with the request ([`links::Caller`]).
async fn require_token(State(s): Shared, mut req: Request, next: Next) -> Result<Response, ApiError> {
    let presented =
        req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let tailnet = req.extensions().get::<links::ViaTailnet>().is_some();
    let caller = match presented {
        Some(t) if !tailnet && constant_time_eq(t.as_bytes(), s.token.as_bytes()) => links::Caller::Mac,
        Some(t) => match s.links.check(t, s.clock.now()) {
            Some(id) => links::Caller::Phone(id),
            None => return Err(ApiError(StatusCode::UNAUTHORIZED, "missing or wrong token".into())),
        },
        None => return Err(ApiError(StatusCode::UNAUTHORIZED, "missing or wrong token".into())),
    };
    req.extensions_mut().insert(caller);
    Ok(next.run(req).await)
}

/// Only this Mac links and unlinks phones.
fn on_the_mac(caller: &links::Caller) -> Result<(), ApiError> {
    match caller {
        links::Caller::Mac => Ok(()),
        links::Caller::Phone(_) => Err(ApiError(StatusCode::FORBIDDEN, "only on the Mac: Settings → Phone".into())),
    }
}

/// The push keys this Mac has, for Settings → Phone.
fn push_keys(s: &AppState) -> Vec<PushEnv> {
    s.push.get().map(|p| p.keys().present()).unwrap_or_default()
}

/// `GET /v1/devices`: the linked phones, and whether they can reach this Mac.
async fn devices(State(s): Shared, Extension(caller): Extension<links::Caller>) -> ApiResult<Devices> {
    on_the_mac(&caller)?;
    Ok(Json(Devices { tailnet: links::tailnet().await, devices: s.links.devices(), push_keys: push_keys(&s) }))
}

/// `POST /v1/devices/{id}/push`, from the phone itself: where its notifications go (its token at
/// Apple's push service), or none to stop them.
async fn device_push(
    State(s): Shared,
    Extension(caller): Extension<links::Caller>,
    Path(id): Path<String>,
    Json(req): Json<PushRegistration>,
) -> Result<StatusCode, ApiError> {
    if caller != links::Caller::Phone(id.clone()) {
        return Err(ApiError(StatusCode::FORBIDDEN, "only the phone itself says where its notifications go".into()));
    }
    let target = match req.token {
        Some(t) => {
            let t = t.trim().to_ascii_lowercase();
            if !(32..=200).contains(&t.len()) || !t.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(ApiError(StatusCode::BAD_REQUEST, "that isn't a device token".into()));
            }
            let topic = push::topic(req.topic).map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
            Some(links::PushTarget { token: t, env: req.env, topic })
        }
        None => None,
    };
    let on = target.is_some();
    if !s.links.set_push(&id, target.as_ref()) {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("no phone {id}")));
    }
    tracing::info!(device = %id, on, env = req.env.as_str(), "a phone's notifications");
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/devices/{id}/island`, from the phone itself: where Pico in its Dynamic Island is
/// started and moved from here (`island`), or neither (the island is off).
async fn device_island(
    State(s): Shared,
    Extension(caller): Extension<links::Caller>,
    Path(id): Path<String>,
    Json(req): Json<IslandRegistration>,
) -> Result<StatusCode, ApiError> {
    if caller != links::Caller::Phone(id.clone()) {
        return Err(ApiError(StatusCode::FORBIDDEN, "only the phone itself says where its island goes".into()));
    }
    let token = |t: Option<String>| -> Result<Option<String>, ApiError> {
        let Some(t) = t else { return Ok(None) };
        let t = t.trim().to_ascii_lowercase();
        if !(32..=400).contains(&t.len()) || !t.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(ApiError(StatusCode::BAD_REQUEST, "that isn't a push token".into()));
        }
        Ok(Some(t))
    };
    let (start, activity) = (token(req.start)?, token(req.activity)?);
    let on = start.is_some() || activity.is_some();
    let topic = push::topic(req.topic).map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    let target =
        on.then_some(links::IslandTarget { start, activity, env: req.env, colour: req.colour & 0xff_ff_ff, topic });
    if !s.links.set_island(&id, target) {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("no phone {id}")));
    }
    tracing::info!(device = %id, on, env = req.env.as_str(), "a phone's island");
    // Start or move it now, if there's something to show.
    s.changed.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/devices/{id}/test`: a notification to that phone now, to see they work.
async fn device_test(
    State(s): Shared,
    Extension(caller): Extension<links::Caller>,
    Path(id): Path<String>,
) -> ApiResult<PushTest> {
    on_the_mac(&caller)?;
    let Some(device) = s.links.devices().into_iter().find(|d| d.id == id) else {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("no phone {id}")));
    };
    if device.push.is_none() {
        let problem = "it hasn't turned notifications on: open Pico on the phone and allow them".to_string();
        return Ok(Json(PushTest { sent: false, problem: Some(problem) }));
    }
    let n = Notification {
        priority: pico_protocol::Priority::P1,
        title: "Notifications work".into(),
        body: format!("From {}: what needs you shows up here.", links::mac_name()),
        about: None,
        suggest: None,
        batched: false,
    };
    let outcome = push::deliver(&s, &n, Some(&id)).await.into_iter().next().map(|(_, o)| o);
    Ok(Json(match outcome {
        Some(push::Outcome::Sent) => PushTest { sent: true, problem: None },
        Some(push::Outcome::Gone(why)) => PushTest {
            sent: false,
            problem: Some(format!(
                "Apple says the phone's address is no good ({why}): open Pico on it to send it again"
            )),
        },
        Some(push::Outcome::Failed(why)) => PushTest { sent: false, problem: Some(why) },
        None => PushTest { sent: false, problem: Some("notifications aren't set up on this Mac".into()) },
    }))
}

/// `POST /v1/devices/link`: a code for a phone to scan (the one out before stops working).
async fn link_offer(State(s): Shared, Extension(caller): Extension<links::Caller>) -> ApiResult<LinkOffer> {
    on_the_mac(&caller)?;
    let tailnet = links::tailnet().await;
    if let Some(problem) = tailnet.problem.clone().filter(|_| tailnet.address.is_none()) {
        return Err(ApiError(StatusCode::CONFLICT, problem));
    }
    let (code, expires_at) = s.links.offer(s.clock.now());
    let port = s.port.get().copied().unwrap_or(paths::DEFAULT_PORT);
    let url = links::link_url(&tailnet, port, &code, &links::mac_name())
        .ok_or_else(|| ApiError(StatusCode::CONFLICT, "Tailscale has no address for this Mac yet".into()))?;
    let qr = links::qr_svg(&url)
        .ok_or_else(|| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "couldn't draw the code".into()))?;
    Ok(Json(LinkOffer { url, qr, expires_at }))
}

/// `POST /v1/devices/{id}/unlink`: the phone's token stops working now. A phone may unlink
/// itself; only the Mac unlinks others.
async fn unlink_device(
    State(s): Shared,
    Extension(caller): Extension<links::Caller>,
    Path(id): Path<String>,
) -> ApiResult<Devices> {
    if let links::Caller::Phone(me) = &caller
        && *me != id
    {
        return Err(ApiError(StatusCode::FORBIDDEN, "a phone can only unlink itself".into()));
    }
    if !s.links.unlink(&id) {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("no phone {id}")));
    }
    let tailnet = if caller == links::Caller::Mac { links::tailnet().await } else { Tailnet::default() };
    Ok(Json(Devices { tailnet, devices: s.links.devices(), push_keys: push_keys(&s) }))
}

/// `POST /v1/link` (no token; over the tailnet): a phone trades the code it scanned for a token
/// of its own.
async fn link(State(s): Shared, Json(req): Json<LinkRequest>) -> ApiResult<LinkResponse> {
    let (device, token) =
        s.links.redeem(&req.code, &req.name, req.model.as_deref(), s.clock.now()).map_err(|e| match e {
            links::LinkError::NoName => ApiError(StatusCode::BAD_REQUEST, e.to_string()),
            links::LinkError::Unknown | links::LinkError::Expired => ApiError(StatusCode::UNAUTHORIZED, e.to_string()),
        })?;
    tracing::info!(device = %device.id, name = %device.name, "a phone linked");
    let entry = serde_json::json!({"linked": device.id, "name": device.name});
    if let Err(e) = s.store.append_log(s.clock.now(), "device", None, &entry).await {
        tracing::warn!(error = %e, "couldn't log the link");
    }
    Ok(Json(links::linked(&device, token)))
}

fn decision_id(raw: &str) -> Result<DecisionId, ApiError> {
    raw.parse().map_err(|e: pico_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

fn card_id(raw: &str) -> Result<CardId, ApiError> {
    raw.parse().map_err(|e: pico_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

fn task_id(raw: &str) -> Result<TaskId, ApiError> {
    raw.parse().map_err(|e: pico_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

/// Which client sent a request (`cli`, `desktop`, `browser`), from the `X-Pico-Client` header.
pub const CLIENT_HEADER: &str = "x-pico-client";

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
    // Every change, in developer mode; what failed, always.
    let changed = s.developer.on() && method != Method::GET && method != Method::OPTIONS && path != "/v1/ui-events";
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
    Ok(Json(pico_core::brief::build(&s.store).await?))
}

async fn say(State(s): Shared, Json(req): Json<SayRequest>) -> ApiResult<Ack> {
    let files = req
        .attachments
        .iter()
        .map(|id| {
            s.attachments
                .get()
                .and_then(|dir| attachments::find(dir, id))
                .ok_or_else(|| ApiError(StatusCode::BAD_REQUEST, format!("unknown attachment {id}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // A quick question (the weather, this Mac's disk): answered beside the lead, in seconds.
    if files.is_empty()
        && pico_core::quick::looks_quick(&req.text)
        && let Some(model) = s.chat.get().cloned()
    {
        let (signal, ack) = intake::say_quick(&s.store, s.clock.now(), &req.text).await?;
        s.quick_answer(signal, req.text.clone(), model);
        s.changed.send_replace(());
        return Ok(Json(ack));
    }
    let (signal, ack) = intake::say_with(&s.store, s.clock.now(), &req.text, &files).await?;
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
    activity: watch::Receiver<Option<pico_protocol::LeadActivity>>,
    /// What the lead was doing when the client connected, sent after the first brief.
    initial_activity: Option<pico_protocol::LeadActivity>,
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
        let brief = pico_core::brief::build(&self.state.store).await?;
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
    Extension(caller): Extension<links::Caller>,
    headers: axum::http::HeaderMap,
    Query(q): Query<StreamParams>,
) -> Sse<impl Stream<Item = Result<sse::Event, Infallible>>> {
    // A phone's stream ends the moment it's unlinked.
    let unlinked: std::pin::Pin<Box<dyn Future<Output = ()> + Send>> = match caller {
        links::Caller::Phone(id) => Box::pin(links::Links::gone(s.clone(), id)),
        links::Caller::Mac => Box::pin(std::future::pending()),
    };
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
    Sse::new(futures_util::StreamExt::take_until(stream, unlinked)).keep_alive(KeepAlive::default())
}

async fn decision(State(s): Shared, Path(id): Path<String>) -> ApiResult<Decision> {
    Ok(Json(s.store.decision(decision_id(&id)?).await?))
}

async fn answer(State(s): Shared, Path(id): Path<String>, Json(req): Json<AnswerRequest>) -> ApiResult<AnswerResponse> {
    let id = decision_id(&id)?;
    let decision = s.store.decision(id).await?;
    if !decision.is_open() {
        return Err(ApiError(StatusCode::CONFLICT, format!("{id} is already answered")));
    }
    if decision.held.is_some() {
        return Err(ApiError(StatusCode::CONFLICT, format!("your answer to {id} is already on its way")));
    }
    let Some(wait) = s.held_for(pico_protocol::HoldKind::of(&decision.kind)).await? else {
        let r = intake::answer(&s.store, s.clock.now(), id, &req.answer, req.scope, req.reason).await?;
        s.recorded();
        return Ok(Json(r));
    };
    // Held, to take back until it counts: as it will count (an option's number is the option).
    let intake::Resolved { answer, reason } = intake::resolve_answer(&decision, &req.answer)?;
    let now = s.clock.now();
    let held = pico_protocol::HeldAnswer {
        answer: answer.clone(),
        scope: req.scope,
        reason: reason.or(req.reason),
        at: now + chrono::TimeDelta::from_std(wait).unwrap_or_default(),
    };
    let _one = s.sends.lock().await;
    let decision = s.store.hold_answer(id, Some(&held), now).await?;
    if let Some(at) = decision.held.as_ref().map(|h| h.at) {
        let state = s.clone();
        tokio::spawn(async move {
            tokio::time::sleep(wait).await;
            count_answer(&state, id, at).await;
        });
    }
    s.changed.send_replace(());
    Ok(Json(AnswerResponse { decision_id: id, answer, signal_id: None, held_until: Some(held.at) }))
}

/// `POST /v1/decisions/{id}/unanswer`: take back an answer you gave, before it counts. The
/// decision is back, open.
async fn unanswer(State(s): Shared, Path(id): Path<String>) -> ApiResult<Decision> {
    let id = decision_id(&id)?;
    let _one = s.sends.lock().await;
    let decision = s.store.decision(id).await?;
    if !decision.is_open() {
        return Err(ApiError(StatusCode::CONFLICT, format!("too late: your answer to {id} already counts")));
    }
    if decision.held.is_none() {
        return Err(ApiError(StatusCode::CONFLICT, format!("no answer to {id} is on its way")));
    }
    let decision = s.store.hold_answer(id, None, s.clock.now()).await?;
    s.changed.send_replace(());
    Ok(Json(decision))
}

/// Your held answer to decision `id` counts now, unless you took it back (or answered again)
/// since: it was due `at`.
async fn count_answer(s: &Arc<AppState>, id: DecisionId, at: pico_protocol::Time) {
    let _one = s.sends.lock().await;
    let Ok(d) = s.store.decision(id).await else { return };
    let Some(held) = d.held.filter(|h| h.at == at && d.answer.is_none()) else { return };
    match intake::answer(&s.store, s.clock.now(), id, &held.answer, held.scope, held.reason).await {
        Ok(_) => s.recorded(),
        Err(e) => {
            tracing::warn!(decision = %id, error = %e, "a held answer couldn't count");
            let _ = s.store.hold_answer(id, None, s.clock.now()).await;
            s.changed.send_replace(());
        }
    }
}

/// Answers a restart caught while held: one still due counts when due; one overdue doesn't count
/// late, unasked: the decision is back, to answer again.
pub async fn resume_held_answers(s: &Arc<AppState>) {
    let Ok(open) = s.store.open_decisions().await else { return };
    let now = s.clock.now();
    for d in open {
        let Some(at) = d.held.as_ref().map(|h| h.at) else { continue };
        match (at - now).to_std() {
            Ok(wait) if !wait.is_zero() => {
                let state = s.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(wait).await;
                    count_answer(&state, d.id, at).await;
                });
            }
            _ => {
                if let Err(e) = s.store.hold_answer(d.id, None, now).await {
                    tracing::error!(decision = %d.id, error = %e, "couldn't bring back an answer a restart caught");
                }
            }
        }
    }
}

/// `POST /v1/decisions/{id}/ask`: a question about an open decision. It's kept with the
/// decision at once; the answer follows in the brief.
async fn ask(State(s): Shared, Path(id): Path<String>, Json(req): Json<AskRequest>) -> ApiResult<AskResponse> {
    let question = req.question.trim();
    if question.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "the question is empty".into()));
    }
    let id = decision_id(&id)?;
    if s.store.decision(id).await?.held.is_some() {
        return Err(ApiError(StatusCode::CONFLICT, format!("your answer to {id} is on its way: take it back to ask")));
    }
    let (d, index) = s.store.ask_about(id, question, s.clock.now()).await?;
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
async fn usage(State(s): Shared, Query(p): Query<UsageParams>) -> ApiResult<pico_protocol::UsageReport> {
    let since = s.clock.now() - chrono::TimeDelta::days(i64::from(p.days.unwrap_or(7).clamp(1, 3650)));
    Ok(Json(s.store.usage_report(since, p.top.unwrap_or(10).min(100)).await?))
}

/// `GET /v1/spend?days=7&top=20`: where the tokens and the time went, per project, PR or issue,
/// task and card, and how much a System-1 model could have done.
async fn spend(State(s): Shared, Query(p): Query<UsageParams>) -> ApiResult<pico_protocol::SpendReport> {
    let now = s.clock.now();
    let since = now - chrono::TimeDelta::days(i64::from(p.days.unwrap_or(7).clamp(1, 3650)));
    let top = usize::try_from(p.top.unwrap_or(20).min(200)).unwrap_or(20);
    Ok(Json(pico_core::spend::report(&s.store, since, now, top).await?))
}

/// Longest stretch of your time one report may carry: anything longer was the app left open.
const ATTENTION_MAX_MS: u64 = 30 * 60 * 1000;

/// `POST /v1/attention`: time you spent reading a card or writing to Pico, as the app saw it.
async fn attention(State(s): Shared, Json(a): Json<pico_protocol::Attention>) -> Result<StatusCode, ApiError> {
    if a.ms == 0 || a.ms > ATTENTION_MAX_MS {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("ms must be 1 to {ATTENTION_MAX_MS}")));
    }
    let device = a.device.as_deref().map(|d| d.chars().take(20).collect());
    s.store.record_attention(&pico_protocol::Attention { device, ..a }, s.clock.now()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/opened/{key}`: you opened a card or decision (`c5`, `d12`) on some device: it's no
/// longer new on any of them.
async fn mark_opened(State(s): Shared, Path(key): Path<String>) -> Result<StatusCode, ApiError> {
    let ok = key.len() <= 24
        && matches!(key.chars().next(), Some('c' | 'd'))
        && key.len() > 1
        && key[1..].chars().all(|c| c.is_ascii_digit());
    if !ok {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("{key:?} is not a card or decision")));
    }
    if pico_core::brief::mark_opened(&s.store, &key).await? {
        s.changed.send_replace(());
    }
    Ok(StatusCode::NO_CONTENT)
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

/// `GET /v1/tasks/{id}/steps`: what a task has done so far, a line a step (the newest last), as
/// a history entry shows it: to watch work going on without its transcript.
async fn task_steps(State(s): Shared, Path(id): Path<String>) -> ApiResult<Vec<String>> {
    let id = task_id(&id)?;
    s.store.task(id).await?;
    let q = LogQuery { task: Some(id), tail: Some(HISTORY_STEPS), ..LogQuery::default() };
    Ok(Json(s.store.log(&q).await?.iter().map(logview::summary).collect()))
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
    // The panel's own events are developer mode's; what went wrong is always kept.
    let developer = s.developer.on();
    for ev in batch.events.into_iter().filter(|ev| developer || ev.event.ends_with("error")) {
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

/// `POST /v1/cards/{id}/dismiss`: put a card away, optionally saying why (`{"why": "..."}`),
/// which the lead learns from. Dismissing it again is fine.
async fn dismiss_card(State(s): Shared, Path(id): Path<String>, body: axum::body::Bytes) -> ApiResult<Card> {
    let req: DismissRequest = if body.iter().all(u8::is_ascii_whitespace) {
        DismissRequest::default()
    } else {
        serde_json::from_slice(&body).map_err(|e| ApiError(StatusCode::BAD_REQUEST, format!("bad request: {e}")))?
    };
    let now = s.clock.now();
    let card = s.store.dismiss_card(card_id(&id)?, now).await?;
    let how = match req.why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
        Some(why) => format!("put it away, saying \"{}\"", why.chars().take(160).collect::<String>()),
        None => "put it away (done)".to_string(),
    };
    tell_related(&s, &card, &how).await;
    if let Some(why) = req.why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
        let why: String = why.chars().take(500).collect();
        pico_core::feedback::record(&s.store, now, &card.title, &why).await?;
        let entry = serde_json::json!({"card": card.id, "why": why});
        s.store.append_log(now, "card_dismissed_why", None, &entry).await?;
        // Your words, so the lead may learn a rule from them (it's how you want things, whose
        // something is, how your team works), and does things that way from then on.
        let what = format!(
            "The user put away the card \"{}\", saying: \"{why}\". If that says how they want things, whose \
             something is, or how their team works, and it will apply again, remember it (replacing the rule \
             it corrects). If it's only about this card, do nothing. Say nothing either way.",
            card.title
        );
        intake::scheduled(&s.store, now, &what, None).await?;
        s.recorded();
    }
    s.changed.send_replace(());
    Ok(Json(card))
}

/// The user finished `card` (`how`): when open cards may be about the same thing, the lead looks
/// and puts away what it settled, or folds in what's the same, so one thing done is done everywhere.
async fn tell_related(s: &AppState, card: &Card, how: &str) {
    let Ok(open) = s.store.open_cards().await else { return };
    let others = pico_core::cards::related(card, &open);
    if others.is_empty() {
        return;
    }
    let what = pico_core::cards::finished_note(card, how, &others);
    match intake::scheduled(&s.store, s.clock.now(), &what, None).await {
        Ok(_) => s.recorded(),
        Err(e) => {
            tracing::warn!(card = %card.id, error = %e, "couldn't tell the lead about cards like the one finished")
        }
    }
}

/// `POST /v1/cards/{id}/later` and `POST /v1/decisions/{id}/later`: out of sight until `until`,
/// then back with a notification.
async fn card_later(State(s): Shared, Path(id): Path<String>, Json(req): Json<LaterRequest>) -> ApiResult<Brief> {
    let card = s.store.card(card_id(&id)?).await?;
    put_off(&s, &format!("c{}", card.id.get()), &card.title, req.until).await
}

async fn decision_later(State(s): Shared, Path(id): Path<String>, Json(req): Json<LaterRequest>) -> ApiResult<Brief> {
    let id: DecisionId =
        id.parse().map_err(|_| ApiError(StatusCode::BAD_REQUEST, format!("{id:?} is not a decision")))?;
    let d = s.store.decision(id).await?;
    put_off(&s, &format!("d{}", d.id.get()), d.question.lines().next().unwrap_or_default(), req.until).await
}

async fn put_off(s: &AppState, key: &str, title: &str, until: pico_protocol::Time) -> ApiResult<Brief> {
    if until <= s.clock.now() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "that time has passed".into()));
    }
    let mut later = pico_core::later::Later::load(&s.store).await?;
    later.snooze(key, title, until);
    later.save(&s.store).await?;
    let entry = serde_json::json!({"key": key, "until": until});
    s.store.append_log(s.clock.now(), "put_off", None, &entry).await?;
    s.changed.send_replace(());
    Ok(Json(pico_core::brief::build(&s.store).await?))
}

#[derive(serde::Deserialize)]
struct HistoryParams {
    limit: Option<i64>,
}

/// Most steps of the work shown with a history entry (the newest).
const HISTORY_STEPS: u32 = 300;

/// `GET /v1/history/{key}`: one thing you handled (`c5`, `d12`), in full, with what the work
/// behind it did.
async fn history_detail(State(s): Shared, Path(key): Path<String>) -> ApiResult<pico_protocol::HistoryDetail> {
    let items = pico_core::history::build(&s.store, 500).await?;
    let Some(item) = items.into_iter().find(|i| i.key == key) else {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("{key} isn't in history")));
    };
    let (card, decision) = match key.chars().next() {
        Some('c') => (Some(s.store.card(card_id(&key)?).await?), None),
        Some('d') => {
            let id: DecisionId =
                key.parse().map_err(|_| ApiError(StatusCode::BAD_REQUEST, format!("{key:?} is not a decision")))?;
            (None, Some(s.store.decision(id).await?))
        }
        _ => (None, None),
    };
    let task_id = card.as_ref().and_then(|c| c.task_id).or_else(|| decision.as_ref().and_then(|d| d.task_id));
    let decision = decision.map(pico_protocol::DecisionDetail::from);
    let steps = match task_id {
        Some(task) => {
            let q = LogQuery { task: Some(task), tail: Some(HISTORY_STEPS), ..LogQuery::default() };
            s.store.log(&q).await?.iter().map(logview::summary).collect()
        }
        None => vec![],
    };
    Ok(Json(pico_protocol::HistoryDetail { item, card, decision, task_id, steps }))
}

/// `GET /v1/history`: what you handled and how (cards put away, decisions made), newest first.
async fn history(State(s): Shared, Query(p): Query<HistoryParams>) -> ApiResult<Vec<pico_protocol::HistoryItem>> {
    Ok(Json(pico_core::history::build(&s.store, p.limit.unwrap_or(100).clamp(1, 500)).await?))
}

/// `GET /v1/threads`: everything about one thing together (what started it, the work, what
/// Pico said, the cards and how you answered), the one with the newest activity first.
async fn threads(State(s): Shared, Query(p): Query<HistoryParams>) -> ApiResult<Vec<pico_protocol::ThreadSummary>> {
    let limit = usize::try_from(p.limit.unwrap_or(200).clamp(1, 1000)).unwrap_or(200);
    let all = pico_core::threads::build(&s.store).await?;
    Ok(Json(all.into_iter().take(limit).map(|t| t.summary).collect()))
}

/// `GET /v1/threads/{key}`: the thread `key` (`c5`, `d12`, `t9`, `m871`) is in, in full.
async fn thread(State(s): Shared, Path(key): Path<String>) -> ApiResult<pico_protocol::Thread> {
    match pico_core::threads::find(&s.store, &key).await? {
        Some(t) => Ok(Json(t)),
        None => Err(ApiError(StatusCode::NOT_FOUND, format!("{key} isn't in a thread"))),
    }
}

/// `POST /v1/later/{key}/cancel`: a card you put off comes back now; scheduled work won't happen.
async fn cancel_later(State(s): Shared, Path(key): Path<String>) -> ApiResult<Brief> {
    let mut later = pico_core::later::Later::load(&s.store).await?;
    if !later.cancel(&key) {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("nothing for later is {key}")));
    }
    later.save(&s.store).await?;
    s.changed.send_replace(());
    Ok(Json(pico_core::brief::build(&s.store).await?))
}

/// A project's name as given: trimmed, one line, not empty.
fn project(raw: &str) -> Result<String, ApiError> {
    let p = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if p.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "the project's name is empty".into()));
    }
    Ok(p.chars().take(40).collect())
}

/// `POST /v1/projects/rename`: call a project by another name from now on, everywhere.
async fn rename_project(State(s): Shared, Json(req): Json<ProjectRenameRequest>) -> ApiResult<Brief> {
    let (from, to) = (project(&req.from)?, project(&req.to)?);
    let mut naming = pico_core::projects::Naming::load(&s.store).await?;
    naming.rename(&from, &to);
    naming.save(&s.store).await?;
    let entry = serde_json::json!({"from": from, "to": to});
    s.store.append_log(s.clock.now(), "project_renamed", None, &entry).await?;
    s.changed.send_replace(());
    Ok(Json(pico_core::brief::build(&s.store).await?))
}

/// `GET /v1/worktrees`: the worktrees Pico made for work that are still on disk (or whose work
/// is still going), newest first, with how far each has come.
async fn worktrees(State(s): Shared) -> ApiResult<Vec<pico_protocol::WorktreeInfo>> {
    let naming = pico_core::projects::Naming::load(&s.store).await?;
    let tasks = s.store.tasks_with_worktrees().await?;
    let found = tokio::task::spawn_blocking(move || {
        tasks
            .into_iter()
            .rev()
            .filter_map(|t| {
                let w = t.worktree.clone()?;
                let state = pico_core::worktree::state(&w);
                (state.exists || t.status.is_open()).then_some((t, w, state))
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let out = found
        .into_iter()
        .map(|(t, w, state)| {
            let folder = pico_core::projects::repo_name(&w.repo);
            pico_protocol::WorktreeInfo {
                task_id: t.id,
                title: t.title,
                status: t.status,
                project: naming.name(&folder, &[]),
                worktree: w,
                exists: state.exists,
                uncommitted: state.uncommitted,
                ahead: state.ahead,
            }
        })
        .collect();
    Ok(Json(out))
}

/// `POST /v1/worktrees/{task}/remove`: remove a task's worktree (its branch too when it has
/// nothing its base doesn't). Not while its work is going (409), nor with work not committed
/// unless forced (409).
async fn remove_worktree(
    State(s): Shared,
    Path(id): Path<i64>,
    body: Option<Json<pico_protocol::api::WorktreeRemoveRequest>>,
) -> ApiResult<Vec<pico_protocol::WorktreeInfo>> {
    let force = body.is_some_and(|Json(b)| b.force);
    let task = s.store.task(TaskId(id)).await?;
    let Some(w) = task.worktree.clone() else {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("{} has no worktree", task.id)));
    };
    // Its own work, or a follow-up carrying on in it.
    let going = s
        .store
        .tasks_with_worktrees()
        .await?
        .into_iter()
        .find(|t| t.status.is_open() && t.worktree.as_ref().is_some_and(|o| o.path == w.path));
    if let Some(t) = going {
        let what = format!("{}'s work is still going in it: stop it first", t.id);
        return Err(ApiError(StatusCode::CONFLICT, what));
    }
    let gone = tokio::task::spawn_blocking(move || pico_core::worktree::remove(&w, force))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    gone.map_err(|e| ApiError(StatusCode::CONFLICT, e))?;
    let entry = serde_json::json!({"path": task.worktree.as_ref().map(|w| &w.path), "force": force, "by": "you"});
    s.store.append_log(s.clock.now(), "worktree_removed", Some(task.id), &entry).await?;
    worktrees(State(s)).await
}

/// `PUT /v1/projects/space`: put a project in a space (what it's part of); an empty space takes
/// it out of the one you gave it.
async fn set_space(State(s): Shared, Json(req): Json<ProjectSpaceRequest>) -> ApiResult<Brief> {
    let name = project(&req.project)?;
    let space: String = req.space.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    let mut naming = pico_core::projects::Naming::load(&s.store).await?;
    naming.set_space(&name, &space);
    naming.save(&s.store).await?;
    let entry = serde_json::json!({"project": name, "space": space});
    s.store.append_log(s.clock.now(), "project_space", None, &entry).await?;
    s.changed.send_replace(());
    Ok(Json(pico_core::brief::build(&s.store).await?))
}

/// `POST /v1/cards/{id}/project`: put a card in another project (and learn where things from
/// its source belong).
async fn move_card(State(s): Shared, Path(id): Path<String>, Json(req): Json<ProjectMoveRequest>) -> ApiResult<Card> {
    let card = pico_core::projects::move_card(&s.store, card_id(&id)?, &project(&req.project)?, s.clock.now()).await?;
    s.changed.send_replace(());
    Ok(Json(card))
}

/// `POST /v1/decisions/{id}/project`: put a decision in another project.
async fn move_decision(
    State(s): Shared,
    Path(id): Path<String>,
    Json(req): Json<ProjectMoveRequest>,
) -> ApiResult<Brief> {
    let project = project(&req.project)?;
    let id = decision_id(&id)?;
    pico_core::projects::move_decision(&s.store, id, &project).await?;
    let entry = serde_json::json!({"decision": id, "project": project});
    s.store.append_log(s.clock.now(), "decision_moved", None, &entry).await?;
    s.changed.send_replace(());
    Ok(Json(pico_core::brief::build(&s.store).await?))
}

/// `POST /v1/cards/{id}/send`: send the card's drafted reply as `text` (you may have changed it).
/// Only ever on your say-so, and not at once: it's held (Settings → Undo), and until then
/// `POST /v1/cards/{id}/unsend` stops it. The card leaves the brief's cards for its `sending`.
async fn send_reply(State(s): Shared, Path(id): Path<String>, Json(req): Json<SendRequest>) -> ApiResult<Card> {
    let text = req.text.trim();
    if text.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "the reply is empty".into()));
    }
    let _one = s.sends.lock().await;
    let card = s.store.card(card_id(&id)?).await?;
    let Some(reply) = &card.reply else {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("{} has no reply to send", card.id)));
    };
    if reply.sent_at.is_some() {
        return Err(ApiError(StatusCode::CONFLICT, "that reply was already sent".into()));
    }
    if reply.sends_at.is_some() {
        return Err(ApiError(StatusCode::CONFLICT, "that reply is already on its way".into()));
    }
    // Slack not connected is said now, while you're looking, not in a few seconds.
    if s.replies.read().unwrap_or_else(std::sync::PoisonError::into_inner).is_none() {
        return Err(ApiError(StatusCode::SERVICE_UNAVAILABLE, "Slack isn't connected (`pico slack connect`)".into()));
    }
    // Held, to undo, unless you'd rather it went at once (Settings → Undo).
    let delay = s.held_for(pico_protocol::HoldKind::SlackReply).await?.unwrap_or_default();
    let now = s.clock.now();
    let going = pico_protocol::ReplyDraft {
        edited: Some(text.to_string()),
        sends_at: Some(now + chrono::TimeDelta::from_std(delay).unwrap_or_default()),
        failed: None,
        ..reply.clone()
    };
    let card = s.store.set_reply(card.id, &going, "reply_sending", now).await?;
    // As stored, so the reply that goes is this one (not one sent again after an undo).
    if let Some(at) = card.reply.as_ref().and_then(|r| r.sends_at) {
        let state = s.clone();
        let id = card.id;
        tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            deliver(&state, id, at).await;
        });
    }
    s.changed.send_replace(());
    Ok(Json(card))
}

/// `POST /v1/cards/{id}/unsend`: Undo, before a reply you sent goes out. It's a draft again, as you
/// had changed it; the card comes back.
async fn unsend_reply(State(s): Shared, Path(id): Path<String>) -> ApiResult<Card> {
    let _one = s.sends.lock().await;
    let card = s.store.card(card_id(&id)?).await?;
    let Some(reply) = &card.reply else {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("{} has no reply to send", card.id)));
    };
    if reply.sent_at.is_some() {
        return Err(ApiError(StatusCode::CONFLICT, format!("too late: it already went to {}", reply.to)));
    }
    if reply.sends_at.is_none() {
        return Err(ApiError(StatusCode::CONFLICT, "that reply isn't on its way".into()));
    }
    let back = pico_protocol::ReplyDraft { sends_at: None, ..reply.clone() };
    let card = s.store.set_reply(card.id, &back, "reply_unsent", s.clock.now()).await?;
    s.changed.send_replace(());
    Ok(Json(card))
}

/// The reply you sent on card `id` goes out now, unless you undid it (or sent it again) since: it
/// was due `at`. When it can't go, the card comes back saying why, with what you'd written.
async fn deliver(s: &Arc<AppState>, id: CardId, at: pico_protocol::Time) {
    let _one = s.sends.lock().await;
    let Ok(card) = s.store.card(id).await else { return };
    let Some(reply) = card.reply.as_ref().filter(|r| r.sent_at.is_none() && r.sends_at == Some(at)) else {
        return;
    };
    if let Err(why) = send_now(s, &card, reply).await {
        tracing::warn!(card = %id, error = %why, "slack: a reply you sent didn't go out");
        let back = pico_protocol::ReplyDraft { sends_at: None, failed: Some(why), ..reply.clone() };
        if let Err(e) = s.store.set_reply(id, &back, "reply_failed", s.clock.now()).await {
            tracing::error!(card = %id, error = %e, "couldn't bring back a reply that didn't go out");
        }
    }
    s.changed.send_replace(());
}

/// Send `reply` (on `card`) as you, now; then learn from your changes, put the card away, and
/// settle the decision it hands over. Err says why it didn't go, in plain words.
async fn send_now(s: &AppState, card: &Card, reply: &pico_protocol::ReplyDraft) -> Result<(), String> {
    let text = reply.edited.as_deref().unwrap_or(&reply.draft);
    let sender = s.replies.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let Some(sender) = sender else {
        return Err("Slack isn't connected (`pico slack connect`)".into());
    };
    sender.send(reply, text).await.map_err(|e| format!("Slack said no: {e}"))?;
    // Out: from here on, whatever happens, it's sent.
    let now = s.clock.now();
    // What you changed in the draft before sending it: drafts learn from it.
    let to = format!("{} in {}", reply.to, reply.place);
    if let Err(e) = pico_core::learned::record_edit(&s.store, now, &to, &reply.draft, text).await {
        tracing::error!(card = %card.id, error = %e, "couldn't learn from a sent reply");
    }
    let card = match s.store.reply_sent(card.id, text, now).await {
        Ok(card) => card,
        Err(e) => {
            tracing::error!(card = %card.id, error = %e, "a reply went out but couldn't be kept as sent");
            return Ok(());
        }
    };
    let first: String = text.lines().find(|l| !l.trim().is_empty()).unwrap_or_default().chars().take(160).collect();
    tell_related(s, &card, &format!("sent {} in {} \"{first}\"", reply.to, reply.place)).await;
    // It handed a decision over: that decision is settled, and the work behind it hears so.
    if let Some(reply) = &card.reply
        && let Some(id) = reply.about.as_deref().and_then(|a| a.parse::<DecisionId>().ok())
    {
        let first: String = text.lines().find(|l| !l.trim().is_empty()).unwrap_or_default().chars().take(160).collect();
        let outcome = format!(
            "Handed over to {} on Slack ({}): \"{first}\". Wait for them; don't act on it yourself.",
            reply.to, reply.place
        );
        match intake::answer(&s.store, now, id, &outcome, None, None).await {
            Ok(_) => s.recorded(),
            Err(e) => {
                tracing::info!(error = %e, decision = %id, "slack: the decision it handed over is already settled")
            }
        }
    }
    Ok(())
}

/// Replies you sent that a restart caught before they went out: one still due goes when due; one
/// overdue doesn't go late, unasked: its card comes back saying so, to send again.
pub async fn resume_sends(s: &Arc<AppState>) {
    let Ok(cards) = s.store.open_cards().await else { return };
    let now = s.clock.now();
    for card in cards {
        let Some(at) = card.reply.as_ref().filter(|r| r.sent_at.is_none()).and_then(|r| r.sends_at) else { continue };
        match (at - now).to_std() {
            Ok(wait) if !wait.is_zero() => {
                let state = s.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(wait).await;
                    deliver(&state, card.id, at).await;
                });
            }
            _ => {
                let reply = card.reply.clone().expect("it has a reply");
                let why = "Pico stopped before it went out: send it again".to_string();
                let back = pico_protocol::ReplyDraft { sends_at: None, failed: Some(why), ..reply };
                if let Err(e) = s.store.set_reply(card.id, &back, "reply_failed", now).await {
                    tracing::error!(card = %card.id, error = %e, "couldn't bring back a reply a restart caught");
                }
            }
        }
    }
}

/// `POST /v1/cards/{id}/react`: answer the message the card is about with a reaction (✅ on a
/// review request) instead of a reply, as you; the card goes, as when a reply is sent.
async fn react(
    State(s): Shared,
    Path(id): Path<String>,
    Json(req): Json<pico_protocol::api::ReactRequest>,
) -> ApiResult<Card> {
    let emoji = req.emoji.trim().trim_matches(':');
    if emoji.is_empty() || !emoji.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '+')) {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("{:?} isn't an emoji's name", req.emoji)));
    }
    let card = s.store.card(card_id(&id)?).await?;
    let Some(reply) = &card.reply else {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("{} answers no message", card.id)));
    };
    if reply.sent_at.is_some() {
        return Err(ApiError(StatusCode::CONFLICT, "that was already answered".into()));
    }
    let Some(ts) = slack::answered_ts(reply) else {
        return Err(ApiError(StatusCode::BAD_REQUEST, "it answers no message to react to (a new message)".into()));
    };
    let sender = s.replies.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let Some(sender) = sender else {
        return Err(ApiError(StatusCode::SERVICE_UNAVAILABLE, "Slack isn't connected (`pico slack connect`)".into()));
    };
    sender.react(&reply.channel, &ts, emoji).await.map_err(|e| ApiError(StatusCode::BAD_GATEWAY, e))?;
    let card = s.store.reply_sent(card.id, &format!(":{emoji}:"), s.clock.now()).await?;
    s.changed.send_replace(());
    Ok(Json(card))
}

/// `POST /v1/cards/{id}/danger`: you say it's an attack; it goes to quarantine.
async fn mark_danger(
    State(s): Shared,
    Path(id): Path<String>,
    Json(req): Json<pico_protocol::api::DangerRequest>,
) -> ApiResult<Card> {
    let why = req.why.as_deref().map(str::trim).filter(|w| !w.is_empty()).unwrap_or("You marked it as an attack");
    let card = s.store.set_card_danger(card_id(&id)?, Some(why), s.clock.now()).await?;
    s.store
        .append_log(s.clock.now(), "quarantined", card.task_id, &serde_json::json!({"card": card.id, "by": "you"}))
        .await?;
    s.changed.send_replace(());
    Ok(Json(card))
}

/// `POST /v1/cards/{id}/safe`: it isn't an attack after all; it leaves quarantine.
async fn mark_safe(State(s): Shared, Path(id): Path<String>) -> ApiResult<Card> {
    let card = s.store.set_card_danger(card_id(&id)?, None, s.clock.now()).await?;
    s.store.append_log(s.clock.now(), "released", card.task_id, &serde_json::json!({"card": card.id})).await?;
    s.changed.send_replace(());
    Ok(Json(card))
}

/// `GET /v1/adversaries`: the sources you treat as adversarial.
async fn adversaries(State(s): Shared) -> ApiResult<Vec<pico_protocol::Adversary>> {
    Ok(Json(pico_core::adversaries::load(&s.store).await?))
}

/// `PUT /v1/adversaries`: the sources to treat as adversarial (added, or left out to stop). The
/// open cards from one go to quarantine at once.
async fn set_adversaries(
    State(s): Shared,
    Json(req): Json<Vec<pico_protocol::Adversary>>,
) -> ApiResult<Vec<pico_protocol::Adversary>> {
    let now = s.clock.now();
    let saved = pico_core::adversaries::save(&s.store, now, &req).await?;
    let brief = pico_core::brief::build(&s.store).await?;
    for card in brief.cards.iter().filter(|c| c.danger.is_none()) {
        let Some(src) = &card.source else { continue };
        let from = saved.iter().find(|a| match a.kind {
            pico_protocol::AdversaryKind::SlackUser => src.from_id.as_deref() == Some(a.id.as_str()),
            pico_protocol::AdversaryKind::SlackChannel => src.channel.as_deref() == Some(a.id.as_str()),
        });
        if let Some(a) = from {
            s.store.set_card_danger(card.id, Some(&format!("{} is treated as adversarial", a.name)), now).await?;
        }
    }
    let entry = serde_json::json!({"adversaries": saved.iter().map(|a| &a.name).collect::<Vec<_>>()});
    s.store.append_log(now, "adversaries_set", None, &entry).await?;
    s.changed.send_replace(());
    Ok(Json(saved))
}

/// `GET /v1/cards/{id}/artifacts/{n}`: what a card's work made for you to read: its write-up,
/// or the file it names (text only, not too big, never from where secrets live).
async fn artifact(
    State(s): Shared,
    Path((id, n)): Path<(String, usize)>,
) -> ApiResult<pico_protocol::api::ArtifactText> {
    let card = s.store.card(card_id(&id)?).await?;
    let Some(a) = card.artifacts.get(n) else {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("{} has no artifact {n}", card.id)));
    };
    let title = a.title.clone();
    if let Some(text) = &a.text {
        return Ok(Json(pico_protocol::api::ArtifactText { title, text: text.clone(), path: None }));
    }
    let Some(path) = &a.path else {
        return Err(ApiError(StatusCode::BAD_REQUEST, "that's a page: open it in the browser".into()));
    };
    let text = read_artifact(std::path::Path::new(path), &paths::home(), &paths::work())
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(pico_protocol::api::ArtifactText { title, text, path: Some(path.clone()) }))
}

#[derive(serde::Deserialize)]
struct AttachParams {
    #[serde(default)]
    name: String,
}

/// `POST /v1/attachments?name=`: keep a file you attach (the body, as is) for a message to name.
async fn attach(
    State(s): Shared,
    Query(p): Query<AttachParams>,
    headers: axum::http::HeaderMap,
    body: Result<axum::body::Bytes, axum::extract::rejection::BytesRejection>,
) -> ApiResult<Attachment> {
    let body = body.map_err(|e| match e.status() {
        StatusCode::PAYLOAD_TOO_LARGE => ApiError(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("That file is too big to attach: up to {} MB", attachments::MAX / (1024 * 1024)),
        ),
        status => ApiError(status, e.body_text()),
    })?;
    let dir = s
        .attachments
        .get()
        .ok_or_else(|| ApiError(StatusCode::SERVICE_UNAVAILABLE, "attaching files isn't available here".into()))?;
    if body.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "the file is empty".into()));
    }
    let mime = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok());
    let kept = attachments::keep(dir, &p.name, mime, &body)
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't keep the file: {e}")))?;
    tracing::info!(id = %kept.id, size = kept.size, mime = %kept.mime, "attached a file");
    Ok(Json(kept))
}

#[derive(serde::Deserialize)]
struct SuggestParams {
    #[serde(default)]
    q: String,
}

/// `GET /v1/suggest?q=`: what the word you're typing might be (people after `@`, files, projects).
async fn suggestions(State(s): Shared, Query(p): Query<SuggestParams>) -> Json<Vec<Suggestion>> {
    Json(suggest::suggest(&s, &p.q).await)
}

#[derive(serde::Deserialize)]
struct PreviewParams {
    url: String,
}

/// `GET /v1/preview?url=`: what a link is (its page's title, its site's name and icon), to show
/// it as a mention; `null` when there's nothing to say (or it isn't on the public internet).
async fn preview(State(s): Shared, Query(p): Query<PreviewParams>) -> Json<Option<pico_protocol::api::LinkPreview>> {
    Json(s.previews.get(&p.url).await)
}

/// Largest file shown as an artifact.
const ARTIFACT_MAX: u64 = 2 * 1024 * 1024;

/// Where secrets live, under your home folder: never read as an artifact (a worker could name
/// anything).
const SECRET_DIRS: [&str; 6] = [".ssh", ".aws", ".gnupg", ".config/gh", ".netrc", ".claude/.credentials.json"];

/// A file (or a folder: its text files, one after another) a card's work made for you, as text.
/// Never from where secrets are kept: your `.ssh` and the like, or Pico's own folder (its token,
/// Slack's tokens), except `work`, where tasks keep what they make for you.
fn read_artifact(path: &std::path::Path, pico: &std::path::Path, work: &std::path::Path) -> Result<String, String> {
    let real = path.canonicalize().map_err(|e| format!("can't open {}: {e}", path.display()))?;
    let under = |dir: &std::path::Path| dir.canonicalize().is_ok_and(|d| real.starts_with(d));
    let secret = std::env::home_dir().is_some_and(|home| SECRET_DIRS.iter().any(|d| real.starts_with(home.join(d))))
        || (under(pico) && !under(work));
    if secret {
        return Err(format!("{} is somewhere secrets are kept; it isn't shown here", path.display()));
    }
    let meta = std::fs::metadata(&real).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        return Ok(read_folder(&real));
    }
    if !meta.is_file() {
        return Err(format!("{} isn't a file", path.display()));
    }
    if meta.len() > ARTIFACT_MAX {
        return Err(format!("{} is too big to show here ({} KB)", path.display(), meta.len() / 1024));
    }
    let bytes = std::fs::read(&real).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|_| format!("{} isn't text", path.display()))
}

/// A folder, to read: each text file in it (markdown as is, the rest as code), by name, up to
/// [`ARTIFACT_MAX`] in all; then what else is in it.
fn read_folder(dir: &std::path::Path) -> String {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map(|r| r.filter_map(Result::ok).filter(|e| !e.file_name().to_string_lossy().starts_with('.')).collect())
        .unwrap_or_default();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    let mut out = String::new();
    let mut rest = vec![];
    let mut left = ARTIFACT_MAX;
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(meta) = e.metadata() else { continue };
        if meta.is_dir() {
            rest.push(format!("- {name}/"));
            continue;
        }
        let text = (meta.len() <= left)
            .then(|| std::fs::read(e.path()).ok())
            .flatten()
            .and_then(|b| String::from_utf8(b).ok());
        match text {
            Some(text) => {
                left = left.saturating_sub(meta.len());
                if name.ends_with(".md") {
                    out.push_str(&format!("## {name}\n\n{}\n\n", text.trim_end()));
                } else {
                    out.push_str(&format!("## {name}\n\n```\n{}\n```\n\n", text.trim_end()));
                }
            }
            None => rest.push(format!("- {name} ({} KB)", meta.len().div_ceil(1024))),
        }
    }
    if !rest.is_empty() {
        out.push_str(&format!("## Also in it\n\n{}\n", rest.join("\n")));
    }
    if out.is_empty() { "It's empty.".into() } else { out }
}

/// `GET /v1/slack`.
async fn slack_status(State(s): Shared) -> Json<pico_protocol::api::SlackStatus> {
    let mut status = s.slack.borrow().clone();
    status.channels = slack::channels(&s).await;
    Json(status)
}

/// `GET /v1/slack/manifest`: the app to create in Slack.
async fn slack_manifest() -> Json<serde_json::Value> {
    Json(pico_slack::manifest("Pico"))
}

/// `POST /v1/slack/connect`: check the tokens with Slack, keep them, connect.
async fn slack_connect(
    State(s): Shared,
    Json(req): Json<pico_protocol::api::SlackConnectRequest>,
) -> ApiResult<pico_protocol::api::SlackStatus> {
    let status =
        slack::connect(&s, &req.user_token, &req.app_token).await.map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(status))
}

/// `POST /v1/slack/disconnect`: forget the tokens.
async fn slack_disconnect(State(s): Shared) -> ApiResult<pico_protocol::api::SlackStatus> {
    slack::disconnect(&s).map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let channels = slack::channels(&s).await;
    Ok(Json(pico_protocol::api::SlackStatus { channels, ..Default::default() }))
}

fn slack_client(s: &AppState) -> Result<pico_slack::Client, ApiError> {
    s.slack_client
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
        .ok_or_else(|| ApiError(StatusCode::SERVICE_UNAVAILABLE, "Slack isn't connected (Settings → Slack)".into()))
}

fn slack_error(e: &pico_slack::Error) -> ApiError {
    ApiError(StatusCode::BAD_GATEWAY, format!("Slack: {}", e.plain()))
}

#[derive(serde::Deserialize)]
struct SlackReadParams {
    link: String,
    limit: Option<usize>,
}

#[derive(serde::Deserialize)]
struct SlackSearchParams {
    q: String,
    limit: Option<usize>,
}

/// `GET /v1/slack/search?q=`: messages matching Slack's search (words, `from:@anna`, `in:#ops`),
/// newest first, with their links.
async fn slack_search(State(s): Shared, Query(p): Query<SlackSearchParams>) -> ApiResult<Vec<pico_slack::Found>> {
    let q = p.q.trim();
    if q.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "search for something".into()));
    }
    let client = slack_client(&s)?;
    let found = client.search(q, p.limit.unwrap_or(20)).await.map_err(|e| {
        if e.code() == Some("missing_scope") {
            ApiError(
                StatusCode::BAD_GATEWAY,
                "Slack needs the app updated to search: in Slack's app settings, paste the manifest from Settings \
                 again and reinstall"
                    .into(),
            )
        } else {
            slack_error(&e)
        }
    })?;
    Ok(Json(found))
}

/// `GET /v1/slack/read?link=`: a message and its thread, or a conversation's latest messages.
async fn slack_read(State(s): Shared, Query(p): Query<SlackReadParams>) -> ApiResult<pico_slack::Read> {
    let client = slack_client(&s)?;
    Ok(Json(client.read(&p.link, p.limit.unwrap_or(30)).await.map_err(|e| slack_error(&e))?))
}

#[derive(serde::Deserialize)]
struct PeopleParams {
    q: String,
}

#[derive(serde::Deserialize)]
struct RenewRequest {
    /// `aws`, for now.
    kind: String,
    profile: String,
}

/// `POST /v1/signin/renew`: sign in again where it expired. Starts the sign-in (it opens your
/// browser) and answers at once; the card goes once you're through.
async fn renew_signin(State(s): Shared, Json(req): Json<RenewRequest>) -> ApiResult<serde_json::Value> {
    if req.kind != "aws" {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("can't renew {} sign-ins yet", req.kind)));
    }
    let entry = serde_json::json!({"kind": req.kind, "profile": req.profile});
    s.store.append_log(s.clock.now(), "signin_renew", None, &entry).await?;
    let state = s.clone();
    tokio::spawn(async move {
        if let Err(e) = signin::renew(state.clone(), req.profile.clone()).await {
            tracing::warn!(error = %e, profile = %req.profile, "signin: renewing failed");
            let _ = state.store.insert_message(&e, None, state.clock.now()).await;
            state.changed.send_replace(());
        }
    });
    Ok(Json(serde_json::json!({"started": true})))
}

/// What the lead and workers run on now, the defaults worked out.
fn in_use(s: &AppState, models: &pico_protocol::Models) -> Option<pico_protocol::Models> {
    let lead = s.lead_in_use.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone()?;
    let cfg = s.config.get()?;
    let agent = pico_core::models::default_agent(cfg, models);
    let (model, effort) = pico_core::models::worker_model(cfg, models, &agent);
    let workers = pico_protocol::ModelChoice {
        harness: Some(agent),
        model,
        effort: effort.as_deref().and_then(pico_protocol::Effort::named),
    };
    Some(pico_protocol::Models { lead, workers })
}

/// The settings the daemon keeps, as they are now.
async fn current_settings(s: &AppState) -> Result<pico_protocol::api::Settings, StoreError> {
    let models = pico_core::models::load(&s.store).await?;
    Ok(pico_protocol::api::Settings {
        developer: s.developer.on(),
        access: s.access.get().map(pico_core::access::AccessMode::get).unwrap_or_default(),
        time_zone: Some(pico_core::zone::chosen(&s.store).await?.unwrap_or_default()),
        mac_time_zone: Some(pico_core::zone::Zone::mac().name().to_string()),
        hold: Some(pico_core::hold::load(&s.store).await?),
        auto_resume: Some(pico_core::usage::auto_resume(&s.store).await?),
        reserve: Some(pico_core::reserve::load(&s.store).await?),
        agent_projects: Some(pico_core::reserve::agent_projects(&s.store).await?),
        models: Some(models.clone()),
        models_in_use: in_use(s, &models),
        project_setups: Some(pico_core::worktree::setups(&s.store).await?),
        project_looks: Some(pico_core::looks::looks(&s.store).await?),
    })
}

/// `GET /v1/settings`: the settings the daemon keeps (developer mode, the access work has, the
/// time zone).
async fn settings(State(s): Shared) -> ApiResult<pico_protocol::api::Settings> {
    Ok(Json(current_settings(&s).await?))
}

/// `PUT /v1/settings`: change them. A time zone left out stays; empty follows the Mac; one that
/// isn't a zone is a 400.
async fn set_settings(
    State(s): Shared,
    Json(req): Json<pico_protocol::api::Settings>,
) -> ApiResult<pico_protocol::api::Settings> {
    let zone = req.time_zone.as_deref().map(str::trim);
    if let Some(z) = zone.filter(|z| !z.is_empty() && pico_core::zone::Zone::named(z).is_none()) {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("{z:?} isn't a time zone")));
    }
    s.developer.save(&s.store, req.developer).await?;
    if let Some(access) = s.access.get() {
        access.save(&s.store, req.access).await?;
    }
    if let Some(z) = zone {
        pico_core::zone::save(&s.store, Some(z).filter(|z| !z.is_empty())).await?;
    }
    let hold = match &req.hold {
        Some(h) => Some(pico_core::hold::save(&s.store, h).await?),
        None => None,
    };
    if let Some(on) = req.auto_resume {
        pico_core::usage::save_auto_resume(&s.store, on).await?;
    }
    let reserve = match &req.reserve {
        Some(r) => Some(pico_core::reserve::save(&s.store, r).await?),
        None => None,
    };
    let agent_projects = match &req.agent_projects {
        Some(a) => Some(pico_core::reserve::save_agent_projects(&s.store, a).await?),
        None => None,
    };
    let models = match &req.models {
        Some(m) => {
            let before = pico_core::models::load(&s.store).await?;
            let saved = pico_core::models::save(&s.store, m).await?;
            if saved.lead != before.lead {
                s.relead.notify_one();
            }
            Some(saved)
        }
        None => None,
    };
    let project_setups = match &req.project_setups {
        Some(p) => Some(pico_core::worktree::save_setups(&s.store, p).await?),
        None => None,
    };
    let project_looks = match &req.project_looks {
        Some(l) => Some(pico_core::looks::save(&s.store, l).await?),
        None => None,
    };
    let entry = serde_json::json!({
        "project_setups": project_setups,
        "project_looks": project_looks,
        "developer": req.developer,
        "access": req.access,
        "time_zone": zone,
        "hold": hold,
        "auto_resume": req.auto_resume,
        "reserve": reserve,
        "agent_projects": agent_projects,
        "models": models,
    });
    s.store.append_log(s.clock.now(), "settings", None, &entry).await?;
    Ok(Json(current_settings(&s).await?))
}

/// `GET /v1/learned`: what Pico learned about how you want things and how your team works.
async fn learned(State(s): Shared) -> ApiResult<Vec<pico_protocol::Learned>> {
    Ok(Json(pico_core::learned::load(&s.store).await?))
}

/// `PUT /v1/learned`: the rules as you left them in Settings (changed, added with id 0, or
/// deleted by leaving them out).
async fn set_learned(
    State(s): Shared,
    Json(req): Json<Vec<pico_protocol::Learned>>,
) -> ApiResult<Vec<pico_protocol::Learned>> {
    if req.len() > pico_core::learned::MAX {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("at most {} rules", pico_core::learned::MAX)));
    }
    let saved = pico_core::learned::save(&s.store, s.clock.now(), &req).await?;
    s.store.append_log(s.clock.now(), "learned_set", None, &serde_json::json!({"rules": saved.len()})).await?;
    Ok(Json(saved))
}

/// `GET /v1/people`: everyone Pico knows (Slack's directory and who it learned about), with what
/// it learned.
async fn people(State(s): Shared) -> ApiResult<Vec<pico_protocol::Person>> {
    Ok(Json(pico_core::people::load(&s.store).await?))
}

/// `PUT /v1/people/{id}`: what you changed about someone, kept as you wrote it (their name,
/// handle and photo stay Slack's).
async fn set_person(
    State(s): Shared,
    Path(id): Path<u32>,
    Json(mut req): Json<pico_protocol::Person>,
) -> ApiResult<pico_protocol::Person> {
    req.id = id;
    let now = s.clock.now();
    let saved = pico_core::people::edit(&s.store, now, &req).await?;
    s.store.append_log(now, "person_set", None, &serde_json::json!({"person": id})).await?;
    s.changed.send_replace(());
    Ok(Json(saved))
}

/// `GET /v1/feedback`: what you said about cards without putting them away, newest first.
async fn feedback(State(s): Shared) -> ApiResult<Vec<pico_protocol::CardFeedback>> {
    let mut all = pico_core::feedback::notes(&s.store).await?;
    all.reverse();
    Ok(Json(all))
}

/// `POST /v1/feedback`: what you say about a card or decision (`c5`, `d12`); it stays up. Kept with
/// the card as it was, to go over later.
async fn add_feedback(
    State(s): Shared,
    Json(req): Json<pico_protocol::FeedbackRequest>,
) -> ApiResult<pico_protocol::CardFeedback> {
    let said: String = req.said.trim().chars().take(4000).collect();
    if said.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "say something about it".into()));
    }
    let about = req.about.trim();
    let (title, snapshot) = if about.starts_with('d') {
        let d = s.store.decision(decision_id(about)?).await?;
        (d.question.clone(), serde_json::to_string(&d).ok())
    } else {
        let c = s.store.card(card_id(about)?).await?;
        (c.title.clone(), serde_json::to_string(&c).ok())
    };
    let now = s.clock.now();
    let saved = pico_core::feedback::comment(&s.store, now, about, &title, &said, snapshot).await?;
    s.store.append_log(now, "card_feedback", None, &serde_json::json!({"id": saved.id, "about": about})).await?;
    Ok(Json(saved))
}

/// `PUT /v1/feedback/{id}`: a comment dealt with (`{"addressed": "how"}`), or open again (`{}`).
async fn address_feedback(
    State(s): Shared,
    Path(id): Path<u32>,
    Json(req): Json<pico_protocol::FeedbackAddressed>,
) -> ApiResult<pico_protocol::CardFeedback> {
    pico_core::feedback::address(&s.store, s.clock.now(), id, req.addressed.as_deref())
        .await?
        .map(Json)
        .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, format!("no feedback {id}")))
}

/// `GET /v1/camera/modes`: the modes of Pico's camera on the iPhone (Pico's own until you change
/// them).
async fn camera_modes(State(s): Shared) -> ApiResult<Vec<pico_protocol::CameraMode>> {
    Ok(Json(pico_core::camera::load(&s.store).await?))
}

/// `PUT /v1/camera/modes`: the modes as you left them (changed, added with no id, removed by
/// leaving them out). Ask stays, first; more than [`pico_core::camera::MAX`] is a 400.
async fn set_camera_modes(
    State(s): Shared,
    Json(req): Json<Vec<pico_protocol::CameraMode>>,
) -> ApiResult<Vec<pico_protocol::CameraMode>> {
    let saved = pico_core::camera::save(&s.store, &req).await?;
    let entry = serde_json::json!({"modes": saved.iter().map(|m| &m.name).collect::<Vec<_>>()});
    s.store.append_log(s.clock.now(), "camera_modes_set", None, &entry).await?;
    Ok(Json(saved))
}

/// `GET /v1/contexts`: work, personal and so on, as you described them.
async fn contexts(State(s): Shared) -> ApiResult<Vec<pico_protocol::LifeContext>> {
    Ok(Json(pico_core::contexts::load(&s.store).await?))
}

/// `PUT /v1/contexts`: describe them anew.
async fn set_contexts(
    State(s): Shared,
    Json(req): Json<Vec<pico_protocol::LifeContext>>,
) -> ApiResult<Vec<pico_protocol::LifeContext>> {
    let saved = pico_core::contexts::save(&s.store, &req).await?;
    let entry = serde_json::json!({"contexts": saved.iter().map(|c| &c.name).collect::<Vec<_>>()});
    s.store.append_log(s.clock.now(), "contexts_set", None, &entry).await?;
    Ok(Json(saved))
}

/// `GET /v1/slack/style`: how you write, as learned from your Slack messages (null before).
async fn slack_style(State(s): Shared) -> ApiResult<Option<pico_protocol::WritingStyle>> {
    Ok(Json(pico_core::style::load(&s.store).await?))
}

/// `POST /v1/slack/style`: learn it again now.
async fn learn_slack_style(State(s): Shared) -> ApiResult<pico_protocol::WritingStyle> {
    let client = slack_client(&s)?;
    slack::learn_style(&s, &client).await.map(Json).map_err(|e| ApiError(StatusCode::BAD_GATEWAY, e))
}

/// `GET /v1/slack/people?q=`: who in the workspace matches.
async fn slack_people(State(s): Shared, Query(p): Query<PeopleParams>) -> ApiResult<Vec<pico_slack::Person>> {
    let client = slack_client(&s)?;
    let people = client.people(p.q.trim().trim_start_matches('@')).await.map_err(|e| slack_error(&e))?;
    Ok(Json(people.into_iter().take(10).collect()))
}

/// The people a draft is `to`: one, or several, by commas or "and" (`Adilbek, Ken`, `Adil and
/// Ken`), or several @handles (`@adil @ken484`).
fn recipients(to: &str) -> Vec<&str> {
    let words: Vec<&str> = to.split_whitespace().collect();
    if words.len() > 1 && words.iter().all(|w| w.starts_with('@')) {
        return words.into_iter().map(|w| w.trim_end_matches(',')).collect();
    }
    to.split([',', '&']).flat_map(|part| part.split(" and ")).map(str::trim).filter(|p| !p.is_empty()).collect()
}

/// The one person in Slack `query` names (a name, @handle or id), or why not: no one, or who it
/// could be.
async fn person(client: &pico_slack::Client, query: &str) -> Result<pico_slack::Person, ApiError> {
    let bare = query.trim_start_matches('@');
    let mut people = client.people(bare).await.map_err(|e| slack_error(&e))?;
    let exact: Vec<_> = people
        .iter()
        .filter(|p| p.id == bare || p.handle.eq_ignore_ascii_case(bare) || p.name.eq_ignore_ascii_case(bare))
        .cloned()
        .collect();
    if exact.len() == 1 {
        people = exact;
    }
    match people.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(ApiError(StatusCode::NOT_FOUND, format!("no one in Slack matches \"{query}\""))),
        many => {
            let who: Vec<String> = many.iter().take(6).map(|p| format!("{} (@{})", p.name, p.handle)).collect();
            Err(ApiError(StatusCode::CONFLICT, format!("\"{query}\" could be: {}. Say which.", who.join(", "))))
        }
    }
}

/// `Adilbek`, `Adilbek and Ken`, `Adilbek, Ken and Sam`.
fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// `POST /v1/slack/drafts`: a message drafted for you to send, as a card with Send. Nothing
/// goes out from here.
async fn slack_draft(State(s): Shared, Json(req): Json<pico_protocol::api::SlackDraftRequest>) -> ApiResult<Card> {
    let text = req.text.trim();
    if text.is_empty() {
        return Err(ApiError(StatusCode::BAD_REQUEST, "the message is empty".into()));
    }
    let client = slack_client(&s)?;
    let to = req.to.trim();
    // A channel (`#random`, or its id): a new message in it, to no one in particular.
    let channel_target = match pico_slack::Link::parse(to) {
        Some(link) if !to.contains('/') => Some(suggest::channel(&s, &link.channel).await),
        _ => match to.strip_prefix('#').filter(|n| !n.is_empty() && !n.contains(char::is_whitespace)) {
            Some(name) => Some(suggest::channel(&s, name).await),
            None => None,
        },
    };
    let (name, place, said, url, channel, thread_ts) = match (channel_target, pico_slack::Link::parse(to)) {
        (Some(found), _) => {
            let c = found
                .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, format!("no Slack channel \"{to}\" you can post in")))?;
            let place = format!("#{}", c.name);
            (place.clone(), place, String::new(), None, c.id, None)
        }
        // A link: a reply in that message's thread.
        (None, Some(link)) if to.contains('/') => {
            let read = client.read(to, 50).await.map_err(|e| slack_error(&e))?;
            let at = link.ts.clone().or(link.thread_ts.clone());
            let msg = read.messages.iter().find(|m| Some(&m.ts) == at.as_ref()).or(read.messages.first());
            let name = msg.map_or_else(|| read.place.clone(), |m| m.from.clone());
            let said = msg.map(|m| m.text.clone()).unwrap_or_default();
            (name, read.place, said, Some(to.to_string()), read.channel, read.thread_ts.or(at))
        }
        _ => {
            // A person, or several (one message to them together: a group DM). Each exactly one
            // person, or say who it could be.
            let mut people = Vec::new();
            for query in recipients(to) {
                let person = person(&client, query).await?;
                if !people.iter().any(|p: &pico_slack::Person| p.id == person.id) {
                    people.push(person);
                }
            }
            let ids: Vec<&str> = people.iter().map(|p| p.id.as_str()).collect();
            let channel = client.open_dm(&ids).await.map_err(|e| {
                if e.code() == Some("missing_scope") {
                    ApiError(
                        StatusCode::BAD_GATEWAY,
                        "Slack needs the app updated to open DMs: in Slack's app settings, paste the manifest \
                         from Settings again and reinstall"
                            .into(),
                    )
                } else {
                    slack_error(&e)
                }
            })?;
            let names: Vec<String> = people.into_iter().map(|p| p.name).collect();
            let place = if names.len() > 1 { "group DM" } else { "DM" };
            (and_list(&names), place.to_string(), String::new(), None, channel, None)
        }
    };
    let title = req
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map_or_else(|| format!("Message {name}"), |t| pico_protocol::one_line(t, 120));
    // A decision it hands over: `d12` (anything else isn't one).
    let about = req.about.as_deref().map(str::trim).filter(|a| a.parse::<DecisionId>().is_ok()).map(str::to_string);
    // What it's about, not where it goes: Slack shows on the card itself.
    let project = pico_core::projects::of_message(
        &s.store,
        &title,
        &format!("{text} {said}"),
        about.as_deref().and_then(|a| a.parse().ok()),
    )
    .await?;
    let card = pico_store::NewCard {
        key: None,
        title,
        body: None,
        tone: pico_protocol::CardTone::Info,
        task_id: req.task,
        situation_id: None,
        priority: pico_protocol::Priority::P1,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project,
        refs: vec![],
        origin: None,
        reply: Some(pico_protocol::ReplyDraft {
            via: "slack".into(),
            to: name,
            place,
            said,
            draft: text.to_string(),
            url,
            channel,
            thread_ts,
            sent_at: None,
            about,
            edited: None,
            sends_at: None,
            failed: None,
        }),
        artifacts: vec![],
        by: pico_protocol::CardBy::Lead,
    };
    // Drafting again replaces the draft not sent yet from the same task to the same conversation,
    // or for the same thread: one reply per thread, the newest. A task drafting to several people
    // (everyone it found waiting on you) makes a card each.
    let reply = card.reply.as_ref().expect("a draft card has its reply");
    let earlier = s.store.open_cards().await?.into_iter().find(|c| {
        c.reply.as_ref().is_some_and(|r| {
            r.unsent()
                && r.channel == reply.channel
                && ((req.task.is_some() && c.task_id == req.task)
                    || (r.thread_ts.is_some() && r.thread_ts == reply.thread_ts))
        })
    });
    let card = match earlier {
        Some(c) => s.store.update_card(c.id, &card, s.clock.now()).await?,
        None => s.store.show_card(&card, s.clock.now()).await?,
    };
    s.changed.send_replace(());
    Ok(Json(card))
}

/// `PUT /v1/slack/channels`.
async fn slack_channels(
    State(s): Shared,
    Json(req): Json<pico_protocol::api::SlackChannelsRequest>,
) -> ApiResult<pico_protocol::api::SlackStatus> {
    slack::set_channels(&s, &req.channels).await?;
    let mut status = s.slack.borrow().clone();
    status.channels = slack::channels(&s).await;
    Ok(Json(status))
}

/// `GET /v1/slack/groups`: the workspace's user groups, yours first, and which you follow.
async fn slack_groups(State(s): Shared) -> ApiResult<Vec<pico_protocol::api::SlackGroup>> {
    let all = slack_user_groups(&s).await?;
    let followed = slack::groups(&s).await;
    Ok(Json(groups_view(all, &followed)))
}

/// `PUT /v1/slack/groups`: follow these groups' mentions (by id), and no others.
async fn follow_slack_groups(
    State(s): Shared,
    Json(req): Json<pico_protocol::api::SlackGroupsRequest>,
) -> ApiResult<Vec<pico_protocol::api::SlackGroup>> {
    let all = slack_user_groups(&s).await?;
    let followed: Vec<pico_slack::Group> = all.iter().filter(|g| req.groups.contains(&g.id)).cloned().collect();
    if let Some(unknown) = req.groups.iter().find(|id| !all.iter().any(|g| &g.id == *id)) {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("Slack has no group {unknown}")));
    }
    slack::set_groups(&s, &followed).await?;
    Ok(Json(groups_view(all, &followed)))
}

/// Slack's user groups, or why not in plain words (an app installed before groups were followed
/// lacks `usergroups:read`).
async fn slack_user_groups(s: &AppState) -> Result<Vec<pico_slack::Group>, ApiError> {
    slack_client(s)?.groups().await.map_err(|e| {
        if e.code() == Some("missing_scope") {
            ApiError(
                StatusCode::BAD_GATEWAY,
                "Slack needs the app updated to see your groups: in Slack's app settings, paste the manifest from \
                 Settings again and reinstall"
                    .into(),
            )
        } else {
            slack_error(&e)
        }
    })
}

fn groups_view(all: Vec<pico_slack::Group>, followed: &[pico_slack::Group]) -> Vec<pico_protocol::api::SlackGroup> {
    all.into_iter()
        .map(|g| pico_protocol::api::SlackGroup {
            followed: followed.iter().any(|f| f.id == g.id),
            id: g.id,
            handle: g.handle,
            name: g.name,
            mine: g.mine,
        })
        .collect()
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

/// The API: every route needs a token ([`require_token`]).
fn api(state: &Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/v1/brief", get(brief))
        .route("/v1/events", get(events))
        .route("/v1/messages", post(say).get(messages))
        .route("/v1/decisions/{id}", get(decision))
        .route("/v1/decisions/{id}/answer", post(answer))
        .route("/v1/decisions/{id}/unanswer", post(unanswer))
        .route("/v1/decisions/{id}/ask", post(ask))
        .route("/v1/stop", post(stop))
        .route("/v1/log", get(log))
        .route("/v1/usage", get(usage))
        .route("/v1/spend", get(spend))
        .route("/v1/attention", post(attention))
        .route("/v1/opened/{key}", post(mark_opened))
        .route("/v1/agents/usage", get(usage::agents_usage))
        .route("/v1/tasks/{id}/trace", get(trace))
        .route("/v1/tasks/{id}/steps", get(task_steps))
        .route("/v1/ui-events", post(ui_events))
        .route("/v1/cards/{id}/dismiss", post(dismiss_card))
        .route("/v1/cards/{id}/later", post(card_later))
        .route("/v1/decisions/{id}/later", post(decision_later))
        .route("/v1/later/{key}/cancel", post(cancel_later))
        .route("/v1/history", get(history))
        .route("/v1/threads", get(threads))
        .route("/v1/threads/{key}", get(thread))
        .route("/v1/history/{key}", get(history_detail))
        .route("/v1/cards/{id}/act", post(act))
        .route("/v1/cards/{id}/send", post(send_reply))
        .route("/v1/cards/{id}/unsend", post(unsend_reply))
        .route("/v1/cards/{id}/react", post(react))
        .route("/v1/cards/{id}/danger", post(mark_danger))
        .route("/v1/cards/{id}/safe", post(mark_safe))
        .route("/v1/adversaries", get(adversaries).put(set_adversaries))
        .route("/v1/cards/{id}/project", post(move_card))
        .route("/v1/decisions/{id}/project", post(move_decision))
        .route("/v1/projects/rename", post(rename_project))
        .route("/v1/projects/space", axum::routing::put(set_space))
        .route("/v1/worktrees", get(worktrees))
        .route("/v1/worktrees/{id}/remove", post(remove_worktree))
        .route("/v1/cards/{id}/artifacts/{n}", get(artifact))
        .route("/v1/slack", get(slack_status))
        .route("/v1/slack/manifest", get(slack_manifest))
        .route("/v1/slack/connect", post(slack_connect))
        .route("/v1/slack/disconnect", post(slack_disconnect))
        .route("/v1/slack/channels", axum::routing::put(slack_channels))
        .route("/v1/slack/groups", get(slack_groups).put(follow_slack_groups))
        .route("/v1/slack/read", get(slack_read))
        .route("/v1/slack/search", get(slack_search))
        .route("/v1/slack/people", get(slack_people))
        .route("/v1/slack/drafts", post(slack_draft))
        .route("/v1/slack/style", get(slack_style).post(learn_slack_style))
        .route("/v1/signin/renew", post(renew_signin))
        .route("/v1/contexts", get(contexts).put(set_contexts))
        .route("/v1/learned", get(learned).put(set_learned))
        .route("/v1/feedback", get(feedback).post(add_feedback))
        .route("/v1/feedback/{id}", axum::routing::put(address_feedback))
        .route("/v1/people", get(people))
        .route("/v1/people/{id}", axum::routing::put(set_person))
        .route("/v1/camera/modes", get(camera_modes).put(set_camera_modes))
        .route("/v1/settings", get(settings).put(set_settings))
        .route("/v1/attachments", post(attach).layer(axum::extract::DefaultBodyLimit::max(attachments::MAX)))
        .route("/v1/suggest", get(suggestions))
        .route("/v1/preview", get(preview))
        .route("/v1/devices", get(devices))
        .route("/v1/devices/link", post(link_offer))
        .route("/v1/devices/{id}/unlink", post(unlink_device))
        .route("/v1/devices/{id}/push", post(device_push))
        .route("/v1/devices/{id}/island", post(device_island))
        .route("/v1/devices/{id}/test", post(device_test))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_token))
}

/// What linked phones reach on the tailnet ([`links::run`]): the API (phone tokens only),
/// linking, and health; not the web UI. Answers tailnet addresses only, unless `open` (the
/// address was moved for trying the phone app in the Simulator).
pub fn tailnet_router(state: Arc<AppState>, open: bool) -> Router {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/link", post(link))
        .merge(api(&state))
        .layer(middleware::from_fn_with_state(state.clone(), record_requests))
        .layer(middleware::from_fn_with_state(open, links::tailnet_only))
        .with_state(state)
}

pub fn router(state: Arc<AppState>) -> Router {
    let api = api(&state);
    let cors = CorsLayer::new()
        .allow_origin(ALLOWED_ORIGINS.map(HeaderValue::from_static))
        .allow_methods([Method::GET, Method::POST, Method::PUT])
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
    Worker(Option<Box<(TaskId, pico_core::pool::WorkerEvent)>>),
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
    // What Claude Code last said of each plan: back from before the restart, and kept as it changes.
    usage::restore_readings(&state.store).await;
    tokio::spawn(usage::keep_readings(state.store.clone()));
    // Quick answers a restart cut short: the lead takes them.
    match pico_core::quick::release_unfinished(&state.store).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(n, "quick questions a restart cut short went to the lead"),
        Err(e) => tracing::error!(error = %e, "couldn't hand unfinished quick questions to the lead"),
    }
    if let Err(e) = state.answer_open_questions().await {
        tracing::error!(error = %e, "couldn't pick up unanswered questions");
    }
    resume_sends(&state).await;
    resume_held_answers(&state).await;
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut lead = tokio::spawn(run_lead(core, state.wake.clone(), state.changed.clone(), tick, stop_rx.clone()));
    let closing = state.closing.clone();
    let leaving = state.clone();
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
    // The phones' islands say the Mac's gone now, not when what they show goes stale.
    let _ = tokio::time::timeout(Duration::from_secs(3), island::goodbye(&leaving)).await;
    outcome
}

/// Where notifications go out: to the desktop apps following the event stream, which post them
/// as Pico (its name and icon).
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

impl pico_core::Notifier for DesktopNotifier {
    fn send(&self, n: &Notification) {
        let posted = self.0.post(n);
        tracing::info!(priority = n.priority.as_str(), title = %n.title, by_app = posted, "notify");
        #[cfg(target_os = "macos")]
        if !posted {
            let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            let script =
                format!("display notification \"{}\" with title \"Pico\" subtitle \"{}\"", esc(&n.body), esc(&n.title));
            // tokio reaps the child once it exits, so this never leaves a zombie behind.
            if let Err(e) = tokio::process::Command::new("osascript").args(["-e", &script]).spawn() {
                tracing::warn!(error = %e, "desktop notification failed");
            }
        }
    }
}

#[cfg(test)]
mod artifact_tests {
    use super::read_artifact;

    #[test]
    fn what_tasks_make_opens_but_picos_secrets_never_do() {
        let pico = tempfile::tempdir().unwrap();
        let work = pico.path().join("work");
        let task = work.join("t58-clean-pico-build-output");
        std::fs::create_dir_all(&task).unwrap();
        std::fs::write(pico.path().join("token"), "secret").unwrap();
        std::fs::write(task.join("disk.txt"), "before: 11 GB free\nafter: 208 GB free").unwrap();
        std::fs::write(task.join("notes.md"), "# Notes\n\nCleaned.").unwrap();
        std::fs::write(task.join("build.bin"), [0xff_u8, 0x00]).unwrap();
        std::fs::create_dir(task.join("logs")).unwrap();

        let token = read_artifact(&pico.path().join("token"), pico.path(), &work).unwrap_err();
        assert!(token.contains("secrets are kept"), "{token}");
        let file = read_artifact(&task.join("disk.txt"), pico.path(), &work).unwrap();
        assert!(file.contains("208 GB free"));

        // A folder: its text files, one after another; then what else is in it.
        let folder = read_artifact(&task, pico.path(), &work).unwrap();
        assert!(folder.contains("## disk.txt\n\n```\nbefore: 11 GB free"), "{folder}");
        assert!(folder.contains("## notes.md\n\n# Notes\n\nCleaned."), "markdown as is: {folder}");
        assert!(folder.contains("## Also in it\n\n- build.bin (1 KB)\n- logs/"), "{folder}");
        assert!(!folder.contains("secret"));
    }
}
