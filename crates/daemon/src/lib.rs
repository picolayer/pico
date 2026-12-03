//! The monism daemon: one process that owns the store, runs the lead loop, supervises workers,
//! and serves the HTTP API the CLI, desktop app and phone use.
//!
//! Request handlers record what you say directly in the store (so replies are instant even while
//! the lead is mid-thought) and wake the lead loop. Reads (the brief, messages) are queries and
//! never wait for the lead.

pub mod client;
pub mod paths;

use axum::extract::{Path, Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use monism_core::intake::{self, IntakeError};
use monism_core::{Clock, Core, WorkerPool};
use monism_protocol::api::{Ack, AnswerRequest, AnswerResponse, ErrorBody, Messages, SayRequest, StopResponse};
use monism_protocol::{Brief, Decision, DecisionId, MessageId, Notification, SignalKind};
use monism_store::{Store, StoreError};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Notify, watch};
use tokio::time::MissedTickBehavior;

pub struct AppState {
    pub store: Store,
    pub pool: WorkerPool,
    pub clock: Arc<dyn Clock>,
    /// Wakes the lead loop when something new was recorded.
    pub wake: Arc<Notify>,
    /// Bearer token every request (except health) must carry.
    pub token: String,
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
            IntakeError::NotFound(_) => ApiError(StatusCode::NOT_FOUND, e.to_string()),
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
    let presented = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    match presented {
        Some(t) if constant_time_eq(t.as_bytes(), s.token.as_bytes()) => Ok(next.run(req).await),
        _ => Err(ApiError(StatusCode::UNAUTHORIZED, "missing or wrong token".into())),
    }
}

fn decision_id(raw: &str) -> Result<DecisionId, ApiError> {
    raw.parse().map_err(|e: monism_protocol::ParseIdError| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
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
    s.wake.notify_one();
    Ok(Json(ack))
}

#[derive(serde::Deserialize)]
struct After {
    #[serde(default = "start")]
    after: MessageId,
}

fn start() -> MessageId {
    MessageId(0)
}

async fn messages(State(s): Shared, Query(q): Query<After>) -> ApiResult<Messages> {
    Ok(Json(Messages { messages: s.store.messages_after(q.after).await? }))
}

async fn decision(State(s): Shared, Path(id): Path<String>) -> ApiResult<Decision> {
    Ok(Json(s.store.decision(decision_id(&id)?).await?))
}

async fn answer(State(s): Shared, Path(id): Path<String>, Json(req): Json<AnswerRequest>) -> ApiResult<AnswerResponse> {
    let r = intake::answer(&s.store, s.clock.now(), decision_id(&id)?, &req.answer, req.scope, req.reason).await?;
    s.wake.notify_one();
    Ok(Json(r))
}

async fn stop(State(s): Shared) -> ApiResult<StopResponse> {
    let stopped = s.pool.stop_all().await;
    intake::stop(&s.store, s.clock.now()).await?;
    s.wake.notify_one();
    Ok(Json(StopResponse { stopped_tasks: stopped }))
}

pub fn router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/v1/brief", get(brief))
        .route("/v1/messages", post(say).get(messages))
        .route("/v1/decisions/{id}", get(decision))
        .route("/v1/decisions/{id}/answer", post(answer))
        .route("/v1/stop", post(stop))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_token));
    Router::new().route("/v1/health", get(health)).merge(api).with_state(state)
}

enum Wake {
    Worker(Option<(monism_protocol::TaskId, monism_core::pool::WorkerEvent)>),
    Intake,
    Tick,
    Shutdown,
}

/// The lead loop: settle, then sleep until something is recorded, a worker does something, or
/// the timer fires (silence checks, notification batches). On shutdown it stops every worker:
/// they run in their own process groups, so a Ctrl-C on the daemon never reaches them.
pub async fn run_lead(mut core: Core, wake: Arc<Notify>, tick: Duration, mut shutdown: watch::Receiver<bool>) {
    match core.recover().await {
        Ok(resumed) if !resumed.is_empty() => tracing::info!(?resumed, "resumed workers after restart"),
        Ok(_) => {}
        Err(e) => tracing::error!(error = %e, "recovery failed"),
    }
    let mut interval = tokio::time::interval(tick);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        if let Err(e) = core.run_until_idle().await {
            tracing::error!(error = %e, "lead loop error");
            tokio::time::sleep(Duration::from_secs(1)).await; // don't spin on a persistent failure
        }
        let woke = tokio::select! {
            ev = core.next_worker_event() => Wake::Worker(ev),
            () = wake.notified() => Wake::Intake,
            _ = interval.tick() => Wake::Tick,
            _ = shutdown.changed() => Wake::Shutdown,
        };
        let result = match woke {
            Wake::Worker(Some(ev)) => core.ingest(vec![ev]).await,
            Wake::Worker(None) | Wake::Shutdown => break,
            Wake::Tick => core.tick().await,
            Wake::Intake => Ok(()),
        };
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
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut lead = tokio::spawn(run_lead(core, state.wake.clone(), tick, stop_rx.clone()));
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
    // Only wait for what's still running: a finished JoinHandle must not be polled again.
    if !lead.is_finished() {
        let _ = tokio::time::timeout(Duration::from_secs(10), &mut lead).await;
    }
    if !server.is_finished() {
        let _ = tokio::time::timeout(Duration::from_secs(5), &mut server).await;
    }
    outcome
}

/// Desktop notifications on macOS, via `osascript`. Logged everywhere.
pub struct DesktopNotifier;

impl monism_core::Notifier for DesktopNotifier {
    fn send(&self, n: &Notification) {
        tracing::info!(priority = n.priority.as_str(), title = %n.title, "notify");
        #[cfg(target_os = "macos")]
        {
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
