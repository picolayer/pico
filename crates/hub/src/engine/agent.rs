//! An agent's start, and its end: its process gone, and what its turn came to, or why it didn't.

use super::Engine;
use crate::agents::Refusal;
use crate::backends;
use crate::events::By;
use pico_agents::{AgentError, Event, Events, Session, StartOptions, TurnOutcome, TurnUsage};
use pico_protocol::{AgentId, Problem, ProblemCode};
use std::time::Duration;

/// How long a stopped agent has to be gone (it's killed after 3 s).
const GONE: Duration = Duration::from_secs(5);

/// Why an agent's turn came to nothing.
pub(super) enum Wrong {
    /// Its agent could do no more for now.
    Refused(Refusal),
    /// Something else, for you to know of.
    Failed(Problem),
}

impl Engine {
    /// Start what `by` says.
    pub(super) async fn start(&self, by: &By, mut opts: StartOptions) -> Result<(Box<dyn Session>, Events), Problem> {
        opts.model = by.model.as_deref().map(Into::into);
        opts.effort = by.effort.as_deref().map(Into::into);
        let Some(agent) = self.agents.get(&by.agent) else { return Err(missing(by.agent)) };
        agent.start(opts).await.map_err(|e| not_started(by.agent, &e))
    }
}

/// End an agent, and be back once it and all it started are gone (one that went by itself has
/// its `events` closed already): what a turn that never ended had used.
pub(super) async fn end(session: Box<dyn Session>, mut events: Events) -> Option<TurnUsage> {
    session.stop().await;
    let gone = async {
        loop {
            match events.recv().await {
                Some(Event::Exited { unfinished, .. }) => return unfinished,
                Some(_) => {}
                None => return None,
            }
        }
    };
    let gone = tokio::time::timeout(GONE, gone).await;
    gone.unwrap_or_else(|_| {
        tracing::warn!("an agent didn't go when stopped");
        None
    })
}

/// What an agent's turn was to end with, or why it didn't.
pub(super) fn structured<T: serde::de::DeserializeOwned>(outcome: TurnOutcome) -> Result<T, Wrong> {
    if let Some(trouble) = &outcome.trouble {
        return Err(Wrong::Refused(backends::refusal(trouble)));
    }
    let said = outcome.result.unwrap_or_default();
    let why = match outcome.structured {
        Some(json) => match serde_json::from_value(json) {
            Ok(answer) => return Ok(answer),
            Err(e) => format!("Its answer wasn't in the form asked for: {e}"),
        },
        None if outcome.is_error && !said.trim().is_empty() => said.trim().to_string(),
        None => "It ended without an answer".into(),
    };
    Err(Wrong::Failed(problem(ProblemCode::AgentFailed, &why)))
}

pub(super) fn missing(agent: AgentId) -> Problem {
    problem(ProblemCode::NoAgent, &format!("{} isn't installed on this Mac, or Pico can't find it", agent.name()))
}

pub(super) fn not_started(agent: AgentId, e: &AgentError) -> Problem {
    match e {
        e if e.is_missing() => missing(agent),
        AgentError::Spawn { program, source } => {
            problem(ProblemCode::NoAgent, &format!("{program} couldn't start: {source}"))
        }
        e => problem(ProblemCode::AgentFailed, &e.to_string()),
    }
}

/// An agent that went before it was done, `stderr` its last words.
pub(super) fn exited(agent: AgentId, stderr: &str) -> Problem {
    let stopped = format!("{} stopped before it was done", agent.name());
    problem(
        ProblemCode::AgentFailed,
        &match stderr.trim() {
            "" => stopped,
            said => format!("{stopped}: {said}"),
        },
    )
}

pub(super) fn problem(code: ProblemCode, message: &str) -> Problem {
    Problem { code, message: message.into() }
}
