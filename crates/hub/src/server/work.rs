//! What you say, and the work that comes of it.

use super::{AppState, Failure, NamedKey};
use crate::hub::blocking;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use pico_protocol::{Request, Say, Task};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/say", post(say))
        .route("/v1/requests/{key}/retry", post(retry))
        .route("/v1/tasks/{key}/stop", post(stop_task))
}

async fn say(State(s): State<AppState>, body: Result<Json<Say>, JsonRejection>) -> Result<Json<Request>, Failure> {
    let Json(body) = body?;
    Ok(Json(blocking(&s.hub, move |hub| hub.tell(body)).await??))
}

async fn retry(State(s): State<AppState>, key: NamedKey) -> Result<Json<Request>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.retry(&key)).await??))
}

async fn stop_task(State(s): State<AppState>, key: NamedKey) -> Result<Json<Task>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.stop_task(&key)).await??))
}
