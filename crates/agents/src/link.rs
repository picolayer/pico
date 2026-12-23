//! What reads an agent's output has of its session: the way to its owner (events), and back to
//! the agent (its stdin).

use crate::{AgentError, DROPPED_PERMISSION, Event, PermissionDecision, PermissionRequest, ProtocolDrift};
use serde_json::Value;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::mpsc;

/// The agent's own id for the session, once known: shared with the session's handle.
pub(crate) type NativeId = Arc<Mutex<Option<String>>>;

pub(crate) struct Link {
    pub stdin: mpsc::Sender<String>,
    events: mpsc::Sender<Event>,
    native_id: NativeId,
    /// The agent's version, once it said.
    version: Option<String>,
    /// The version what reads it was made for.
    tested: &'static str,
    /// Kinds of message already reported as drift.
    drifted: HashSet<String>,
}

impl Link {
    pub fn new(
        native_id: NativeId,
        events: mpsc::Sender<Event>,
        stdin: mpsc::Sender<String>,
        tested: &'static str,
    ) -> Link {
        Link { stdin, events, native_id, version: None, tested, drifted: HashSet::new() }
    }

    pub async fn emit(&self, event: Event) -> Result<(), AgentError> {
        self.events.send(event).await.map_err(|_| AgentError::Closed)
    }

    pub fn native_id(&self) -> Option<String> {
        self.native_id.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn set_native_id(&self, id: &str) {
        if !id.is_empty() {
            *self.native_id.lock().unwrap_or_else(PoisonError::into_inner) = Some(id.to_string());
        }
    }

    /// The agent said its version. One newer than what this reads was made for is drift.
    pub async fn set_version(&mut self, version: Option<String>) -> Result<(), AgentError> {
        self.version = version;
        match &self.version {
            Some(v) if is_newer(v, self.tested) => {
                let reason = format!("{v} is newer than {}, the version this was tested with", self.tested);
                self.drift("version", reason).await
            }
            _ => Ok(()),
        }
    }

    /// Report a kind of message that isn't as this crate knows it, once per kind per session.
    pub async fn drift(&mut self, message_type: &str, reason: String) -> Result<(), AgentError> {
        if !self.drifted.insert(message_type.to_string()) {
            return Ok(());
        }
        self.emit(Event::Drift(ProtocolDrift {
            message_type: message_type.to_string(),
            reason,
            agent_version: self.version.clone(),
            tested_version: self.tested.to_string(),
        }))
        .await
    }

    /// Ask the owner about a tool, and send the agent what `answer` makes of what they say.
    pub async fn ask(
        &self,
        id: &str,
        tool: String,
        input: Value,
        description: Option<String>,
        answer: impl FnOnce(PermissionDecision) -> String + Send + 'static,
    ) -> Result<(), AgentError> {
        let decision = self.question(id, tool, input, description).await?;
        let stdin = self.stdin.clone();
        tokio::spawn(async move {
            let _ = stdin.send(answer(decision.await)).await;
        });
        Ok(())
    }

    /// Ask the owner about a tool, and get what they say: no, when they never do.
    pub async fn question(
        &self,
        id: &str,
        tool: String,
        input: Value,
        description: Option<String>,
    ) -> Result<impl Future<Output = PermissionDecision> + Send + 'static, AgentError> {
        let (request, decision) = PermissionRequest::new(id, tool, input, description);
        self.emit(Event::Permission(request)).await?;
        Ok(async { decision.await.unwrap_or(PermissionDecision::Deny { message: DROPPED_PERMISSION.into() }) })
    }
}

/// Whether version `agent` is newer than `tested` (`2.1.334`, whatever follows a space or dash
/// aside). One that isn't a version isn't.
fn is_newer(agent: &str, tested: &str) -> bool {
    let parts =
        |v: &str| -> Option<Vec<u64>> { v.split([' ', '-']).next()?.split('.').map(|p| p.parse().ok()).collect() };
    matches!((parts(agent), parts(tested)), (Some(a), Some(t)) if a > t)
}

pub(crate) fn str_at<'v>(v: &'v Value, pointer: &str) -> Option<&'v str> {
    v.pointer(pointer).and_then(Value::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(is_newer("2.1.340", "2.1.334"));
        for not in ["2.1.334", "2.1.99", "2.1.334 (Claude Code)", "nightly"] {
            assert!(!is_newer(not, "2.1.334"), "{not}");
        }
    }
}
