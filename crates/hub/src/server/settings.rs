//! How Pico works, as you choose it.

use super::{AppState, Failure};
use crate::hub::blocking;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::routing::put;
use axum::{Json, Router};
use pico_protocol::{Change, Settings};

pub fn routes() -> Router<AppState> {
    Router::new().route("/v1/settings", put(change))
}

async fn change(
    State(s): State<AppState>,
    change: Result<Json<Change>, JsonRejection>,
) -> Result<Json<Settings>, Failure> {
    let Json(change) = change?;
    Ok(Json(blocking(&s.hub, move |hub| hub.change(change)).await??))
}
