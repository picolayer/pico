//! Cards: put up, and what you do with them.

use super::{AppState, Failure, NamedKey};
use crate::hub::blocking;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use pico_protocol::{Answer, Card, CardContent, SetField, Snooze};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/cards", post(put_up))
        .route("/v1/cards/{key}/open", post(open_card))
        .route("/v1/cards/{key}/answer", post(answer))
        .route("/v1/cards/{key}/undo", post(undo))
        .route("/v1/cards/{key}/snooze", post(snooze))
        .route("/v1/cards/{key}/unsnooze", post(unsnooze))
        .route("/v1/cards/{key}/fields", post(set_field))
}

async fn put_up(
    State(s): State<AppState>,
    card: Result<Json<CardContent>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let Json(card) = card?;
    Ok(Json(blocking(&s.hub, move |hub| hub.put_up(card)).await??))
}

async fn open_card(State(s): State<AppState>, key: NamedKey) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.open_card(&key)).await??))
}

async fn answer(
    State(s): State<AppState>,
    key: NamedKey,
    answer: Result<Json<Answer>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let (Path(key), Json(answer)) = (key?, answer?);
    Ok(Json(blocking(&s.hub, move |hub| hub.answer(&key, answer)).await??))
}

async fn undo(State(s): State<AppState>, key: NamedKey) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.undo(&key)).await??))
}

async fn snooze(
    State(s): State<AppState>,
    key: NamedKey,
    snooze: Result<Json<Snooze>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let (Path(key), Json(snooze)) = (key?, snooze?);
    Ok(Json(blocking(&s.hub, move |hub| hub.snooze(&key, snooze.until)).await??))
}

async fn unsnooze(State(s): State<AppState>, key: NamedKey) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.unsnooze(&key)).await??))
}

async fn set_field(
    State(s): State<AppState>,
    key: NamedKey,
    set: Result<Json<SetField>, JsonRejection>,
) -> Result<Json<Card>, Failure> {
    let Path(key) = key?;
    let Json(set) = set?;
    Ok(Json(blocking(&s.hub, move |hub| hub.set_field(&key, set)).await??))
}
