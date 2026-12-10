//! The hub's HTTP API, on this machine only, behind a token:
//!
//! - `GET /v1/health`: up, and which build (no token needed).
//! - `POST /v1/say` `{text}`: tell Pico something; the request as shown.
//! - `GET /v1/view`: everything clients show, with its cursor.
//! - `GET /v1/stream?after=N`: server-sent events, one patch each: first what was missed after
//!   `N`, then every change as it happens. Reconnect with the last cursor to resume.
//! - `POST /v1/stop`: finish what's under way, end the streams and exit; for an app that brings
//!   a newer hub.
//!
//! The hub's calls touch SQLite, so they run on the blocking pool, never on the async threads.

use crate::{Hub, SayError};
use axum::extract::{Query, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::stream::{self, StreamExt as _};
use pico_protocol::{Health, Patch, Say, View};
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::wrappers::BroadcastStream;

#[derive(Clone)]
struct AppState {
    hub: Arc<Hub>,
    token: Arc<str>,
    /// Set once the hub is stopping.
    stopping: watch::Sender<bool>,
}

/// The API's routes, for `hub`, accepting `token`; `stopping` is set when a client asks the hub
/// to stop.
pub fn router(hub: Arc<Hub>, token: &str, stopping: watch::Sender<bool>) -> Router {
    let state = AppState { hub, token: token.into(), stopping };
    let authed = Router::new()
        .route("/v1/say", post(say))
        .route("/v1/view", get(view))
        .route("/v1/stream", get(stream))
        .route("/v1/stop", post(stop))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth));
    Router::new().route("/v1/health", get(health)).merge(authed).with_state(state)
}

/// Serve the API on `listener` until a client asks it to stop or the process is told to (Ctrl-C,
/// SIGTERM). Requests under way finish and streams end first.
pub async fn serve(hub: Arc<Hub>, listener: tokio::net::TcpListener, token: &str) -> anyhow::Result<()> {
    let (stopping, mut stopped) = watch::channel(false);
    let on_signal = stopping.clone();
    tokio::spawn(async move {
        signal().await;
        on_signal.send_replace(true);
    });
    axum::serve(listener, router(hub, token, stopping))
        .with_graceful_shutdown(async move {
            let _ = stopped.wait_for(|s| *s).await;
            tracing::info!("stopping");
        })
        .await?;
    Ok(())
}

/// Ctrl-C, or SIGTERM where there is one.
async fn signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { () = ctrl_c => {}, () = term => {} }
}

/// An error the client sees: a status and a sentence.
struct Failure(StatusCode, String);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

impl From<anyhow::Error> for Failure {
    fn from(e: anyhow::Error) -> Failure {
        Failure(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}"))
    }
}

/// Run `f` with the hub on the blocking pool.
async fn blocking<T: Send + 'static>(hub: &Arc<Hub>, f: impl FnOnce(&Hub) -> T + Send + 'static) -> Result<T, Failure> {
    let hub = Arc::clone(hub);
    tokio::task::spawn_blocking(move || f(&hub))
        .await
        .map_err(|e| Failure(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

async fn auth(State(s): State<AppState>, req: Request, next: Next) -> Response {
    let token =
        req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    if token == Some(&*s.token) {
        next.run(req).await
    } else {
        Failure(StatusCode::UNAUTHORIZED, "a token is needed".into()).into_response()
    }
}

async fn stop(State(s): State<AppState>) -> StatusCode {
    s.stopping.send_replace(true);
    StatusCode::ACCEPTED
}

async fn health() -> Json<Health> {
    Json(Health { ok: true, version: env!("CARGO_PKG_VERSION").into() })
}

async fn say(State(s): State<AppState>, Json(body): Json<Say>) -> Result<Json<pico_protocol::Request>, Failure> {
    match blocking(&s.hub, move |hub| hub.say(&body.text)).await? {
        Ok(r) => Ok(Json(r)),
        Err(SayError::Blank) => Err(Failure(StatusCode::UNPROCESSABLE_ENTITY, SayError::Blank.to_string())),
        Err(e @ SayError::Store(_)) => Err(Failure(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn view(State(s): State<AppState>) -> Json<View> {
    Json(s.hub.view())
}

#[derive(Deserialize)]
struct After {
    #[serde(default)]
    after: u64,
}

async fn stream(State(s): State<AppState>, Query(q): Query<After>) -> Result<Response, Failure> {
    // Subscribe before reading what was missed, so nothing falls between the two.
    let live = BroadcastStream::new(s.hub.subscribe());
    let missed = blocking(&s.hub, move |hub| hub.since(q.after)).await??;
    let last = missed.last().map_or(q.after, |p| p.cursor);
    // A client too slow to keep up is cut off, and resumes from its cursor.
    let live = live
        .take_while(|r| std::future::ready(r.is_ok()))
        .filter_map(move |r| std::future::ready(r.ok().filter(|p| p.cursor > last)));
    let mut stopping = s.stopping.subscribe();
    let events = stream::iter(missed)
        .chain(live)
        .filter_map(|p| std::future::ready(sse_event(&p).map(Ok::<_, Infallible>)))
        // A stream would otherwise keep a stopping hub waiting for ever.
        .take_until(async move {
            let _ = stopping.wait_for(|s| *s).await;
        });
    Ok(Sse::new(events).keep_alive(KeepAlive::default()).into_response())
}

/// One patch as a server-sent event, its cursor as the event's id.
fn sse_event(p: &Patch) -> Option<Event> {
    match Event::default().id(p.cursor.to_string()).json_data(p) {
        Ok(e) => Some(e),
        Err(e) => {
            tracing::error!(cursor = p.cursor, "a patch that can't be sent: {e}");
            None
        }
    }
}
