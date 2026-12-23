//! An agent's end: its process gone, and what its turn came to, or why it didn't.

use pico_agents::{AgentError, Event, Events, Session, TurnOutcome};
use pico_protocol::{Problem, ProblemCode};
use std::time::Duration;

/// How long a stopped agent has to be gone (it's killed after 3 s).
const GONE: Duration = Duration::from_secs(5);

/// End an agent, and be back once it and all it started are gone (one that went by itself has
/// its `events` closed already).
pub(super) async fn end(session: Box<dyn Session>, mut events: Events) {
    session.stop().await;
    let gone = async { while !matches!(events.recv().await, Some(Event::Exited { .. }) | None) {} };
    if tokio::time::timeout(GONE, gone).await.is_err() {
        tracing::warn!("an agent didn't go when stopped");
    }
}

/// What an agent's turn was to end with, or why it didn't.
pub(super) fn structured<T: serde::de::DeserializeOwned>(outcome: TurnOutcome) -> Result<T, Problem> {
    if let Some(limit) = outcome.usage_limit {
        return Err(problem(ProblemCode::OutOfUsage, &limit.message));
    }
    let said = outcome.result.unwrap_or_default();
    match outcome.structured {
        Some(json) => serde_json::from_value(json)
            .map_err(|e| problem(ProblemCode::AgentFailed, &format!("Its answer wasn't in the form asked for: {e}"))),
        None if signed_out(&said) => Err(sign_in()),
        None if outcome.is_error && !said.trim().is_empty() => Err(problem(ProblemCode::AgentFailed, said.trim())),
        None => Err(problem(ProblemCode::AgentFailed, "It ended without an answer")),
    }
}

pub(super) fn not_started(e: &AgentError) -> Problem {
    match e {
        AgentError::Spawn { source, .. } if source.kind() == std::io::ErrorKind::NotFound => {
            problem(ProblemCode::NoAgent, "Claude Code isn't installed on this Mac, or Pico can't find it")
        }
        AgentError::Spawn { program, source } => {
            problem(ProblemCode::NoAgent, &format!("{program} couldn't start: {source}"))
        }
        e => problem(ProblemCode::AgentFailed, &e.to_string()),
    }
}

/// An agent that went before it was done, `stderr` its last words.
pub(super) fn exited(stderr: &str) -> Problem {
    if signed_out(stderr) {
        return sign_in();
    }
    match stderr.trim() {
        "" => problem(ProblemCode::AgentFailed, "Claude Code stopped before it was done"),
        said => problem(ProblemCode::AgentFailed, &format!("Claude Code stopped before it was done: {said}")),
    }
}

pub(super) fn signed_out(said: &str) -> bool {
    let said = said.to_lowercase();
    said.contains("/login") || said.contains("not logged in")
}

pub(super) fn sign_in() -> Problem {
    problem(ProblemCode::SignedOut, "Claude Code isn't signed in: run claude in a terminal, and sign in there")
}

pub(super) fn problem(code: ProblemCode, message: &str) -> Problem {
    Problem { code, message: message.into() }
}
