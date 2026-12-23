//! What clients do with the agents, and ask of what they used:
//!
//! - `POST /v1/agents/look`: ask each agent's program, soon, whose account it's signed in to and
//!   what's left of its plan (no agent is run for it).
//! - `POST /v1/agents/{agent}/sign-in`: open the agent's own sign-in, for you to finish.
//! - `POST /v1/agents/{agent}/resume`: go on with what waits for its usage, now.
//! - `POST /v1/tasks/{key}/now`: have a task go on with what's kept for critical work.
//! - `POST /v1/attention` `{on, how, ms}`: you spent time reading (`read`) or writing about
//!   (`write`) a card, a task or something you said; at most 10 minutes of it count.
//! - `GET /v1/usage?days=N`: where usage and time went over the last `N` days (1 to 30).

use super::{AppState, Failure, NamedKey};
use crate::Hub;
use crate::hub::blocking;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use pico_protocol::{Agent, AgentId, Attended, Spending, Task};
use serde::Deserialize;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/v1/agents/look", post(look))
        .route("/v1/agents/{agent}/sign-in", post(sign_in))
        .route("/v1/agents/{agent}/resume", post(resume))
        .route("/v1/tasks/{key}/now", post(run_now))
        .route("/v1/attention", post(attend))
        .route("/v1/usage", get(usage))
}

type Named = Result<Path<AgentId>, PathRejection>;

async fn look(State(s): State<AppState>) -> StatusCode {
    s.hub.look();
    StatusCode::ACCEPTED
}

async fn sign_in(State(s): State<AppState>, agent: Named) -> Result<Json<Agent>, Failure> {
    let Path(agent) = agent?;
    Ok(Json(blocking(&s.hub, move |hub| hub.sign_in(agent)).await??))
}

async fn resume(State(s): State<AppState>, agent: Named) -> Result<Json<Agent>, Failure> {
    let Path(agent) = agent?;
    Ok(Json(blocking(&s.hub, move |hub| hub.resume(agent)).await??))
}

async fn run_now(State(s): State<AppState>, key: NamedKey) -> Result<Json<Task>, Failure> {
    let Path(key) = key?;
    Ok(Json(blocking(&s.hub, move |hub| hub.run_now(&key)).await??))
}

async fn attend(
    State(s): State<AppState>,
    spent: Result<Json<Attended>, JsonRejection>,
) -> Result<StatusCode, Failure> {
    let Json(spent) = spent?;
    blocking(&s.hub, move |hub: &Hub| hub.attend(spent)).await??;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Range {
    #[serde(default = "a_day")]
    days: u32,
}

fn a_day() -> u32 {
    1
}

async fn usage(State(s): State<AppState>, q: Result<Query<Range>, QueryRejection>) -> Result<Json<Spending>, Failure> {
    let Query(Range { days }) = q?;
    Ok(Json(blocking(&s.hub, move |hub| hub.spending(days)).await?))
}
