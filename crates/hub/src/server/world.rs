//! What Pico hears, and what it knows of who and what it's about.

use super::{AppState, Failure};
use crate::hub::blocking;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::routing::post;
use axum::{Json, Router};
use pico_protocol::{Entity, Heard, Message};

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/entities", post(claim)).route("/v1/heard", post(hear))
}

async fn claim(
    State(s): State<AppState>,
    entity: Result<Json<Entity>, JsonRejection>,
) -> Result<Json<Entity>, Failure> {
    let Json(entity) = entity?;
    Ok(Json(blocking(&s.hub, move |hub| hub.claim(entity)).await??))
}

async fn hear(
    State(s): State<AppState>,
    message: Result<Json<Heard>, JsonRejection>,
) -> Result<Json<Message>, Failure> {
    let Json(message) = message?;
    Ok(Json(blocking(&s.hub, move |hub| hub.hear(message)).await??))
}
