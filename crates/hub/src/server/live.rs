//! The view, and every change to it as it happens.

use super::{AppState, Failure};
use crate::Hub;
use crate::hub::blocking;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use futures::stream::{self, StreamExt as _};
use pico_protocol::{Patch, ProblemCode, View};
use serde::Deserialize;
use std::convert::Infallible;
use tokio_stream::wrappers::BroadcastStream;

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/view", get(view)).route("/v1/stream", get(stream))
}

async fn view(State(s): State<AppState>) -> Result<Json<View>, Failure> {
    Ok(Json(blocking(&s.hub, Hub::view).await?))
}

#[derive(Deserialize)]
struct After {
    #[serde(default)]
    after: u64,
}

async fn stream(State(s): State<AppState>, q: Result<Query<After>, QueryRejection>) -> Result<Response, Failure> {
    let Query(q) = q?;
    // Resuming from past the log's end (another log, one started anew): nothing would ever come.
    // The client loads the view again instead.
    let cursor = blocking(&s.hub, Hub::cursor).await?;
    if q.after > cursor {
        return Err(Failure(
            StatusCode::CONFLICT,
            ProblemCode::Ahead,
            format!("the log ends at {cursor}, before {}", q.after),
        ));
    }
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
