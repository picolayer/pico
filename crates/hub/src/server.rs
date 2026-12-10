//! The hub's HTTP API, on this machine only, behind a token:
//!
//! - `GET /v1/health`: up, and which build (no token needed).
//! - `POST /v1/say` `{text}`: tell Pico something; the request as shown.
//! - `GET /v1/view`: everything clients show, with its cursor.
//! - `GET /v1/stream?after=N`: server-sent events, one patch each: first what was missed after
//!   `N`, then every change as it happens. Reconnect with the last cursor to resume.

use crate::{Hub, SayError};
use axum::extract::{Query, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::stream::{self, Stream, StreamExt};
use pico_protocol::{Health, Say};
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;
use tokio_stream::wrappers::BroadcastStream;

#[derive(Clone)]
struct AppState {
    hub: Arc<Hub>,
    token: Arc<str>,
}

/// The API's routes, for `hub`, accepting `token`.
pub fn router(hub: Arc<Hub>, token: &str) -> Router {
    let state = AppState { hub, token: token.into() };
    let authed = Router::new()
        .route("/v1/say", post(say))
        .route("/v1/view", get(view))
        .route("/v1/stream", get(stream))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth));
    Router::new().route("/v1/health", get(health)).merge(authed).with_state(state)
}

/// Serve the API on `listener` until the process ends.
pub async fn serve(hub: Arc<Hub>, listener: tokio::net::TcpListener, token: &str) -> anyhow::Result<()> {
    axum::serve(listener, router(hub, token)).await?;
    Ok(())
}

async fn auth(State(s): State<AppState>, req: Request, next: Next) -> Response {
    let ok = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|t| t == &*s.token);
    if ok { next.run(req).await } else { (StatusCode::UNAUTHORIZED, "a token is needed").into_response() }
}

async fn health() -> Json<Health> {
    Json(Health { ok: true, version: env!("CARGO_PKG_VERSION").into() })
}

async fn say(State(s): State<AppState>, Json(body): Json<Say>) -> Response {
    match s.hub.say(&body.text) {
        Ok(r) => Json(r).into_response(),
        Err(SayError::Blank) => (StatusCode::UNPROCESSABLE_ENTITY, "nothing to say").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn view(State(s): State<AppState>) -> Json<pico_protocol::View> {
    Json(s.hub.view())
}

#[derive(Deserialize)]
struct After {
    #[serde(default)]
    after: u64,
}

async fn stream(State(s): State<AppState>, Query(q): Query<After>) -> Response {
    // Subscribe before reading what was missed, so nothing falls between the two.
    let live = BroadcastStream::new(s.hub.subscribe());
    let missed = match s.hub.since(q.after) {
        Ok(p) => p,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let last = missed.last().map_or(q.after, |p| p.cursor);
    let missed = stream::iter(missed.into_iter().map(Ok));
    // A client too slow to keep up is cut off, and resumes from its cursor.
    let live = live
        .take_while(|r| futures::future::ready(r.is_ok()))
        .filter_map(move |r| futures::future::ready(r.ok().filter(|p| p.cursor > last).map(Ok)));
    let events = missed.chain(live).map(|p: Result<pico_protocol::Patch, Infallible>| {
        let p = p.expect("infallible");
        Event::default().id(p.cursor.to_string()).json_data(&p).map_err(|_| unreachable!())
    });
    Sse::new(events_of(events)).keep_alive(KeepAlive::default()).into_response()
}

fn events_of(
    s: impl Stream<Item = Result<Event, Infallible>> + Send + 'static,
) -> impl Stream<Item = Result<Event, Infallible>> + Send {
    s
}
