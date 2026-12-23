//! Talk to coding agents (Claude Code, Codex) through one session type.
//!
//! A [`Backend`] starts a [`Session`] and hands you its [`Events`]: a bounded channel, so a slow
//! reader slows the agent down instead of growing a buffer. Permission requests arrive as values
//! you can answer whenever you like, minutes or hours later; dropping one unanswered denies it.
//! A turn always ends with [`Event::TurnEnded`]; set [`StartOptions::output_schema`] and the
//! turn's final output arrives as JSON in [`TurnOutcome::structured`]. Dropping a [`Session`]
//! stops its agent.
//!
//! ```no_run
//! # async fn demo() -> Result<(), pico_agents::AgentError> {
//! use pico_agents::{Backend, Event, StartOptions, claude::ClaudeBackend};
//!
//! let (session, mut events) =
//!     ClaudeBackend::default().start(StartOptions::new("/code/app", "Fix the flaky test")).await?;
//! while let Some(event) = events.recv().await {
//!     match event {
//!         Event::Permission(request) => request.allow()?,
//!         Event::TurnEnded(outcome) => {
//!             println!("{:?}", outcome.structured);
//!             break;
//!         }
//!         _ => {}
//!     }
//! }
//! session.stop().await;
//! # Ok(()) }
//! ```

mod account;
pub mod claude;
pub mod codex;
mod link;
mod process;
#[cfg(feature = "testkit")]
pub mod scripted;
mod usage;

pub use account::{Account, Model};
pub use usage::{ModelTokens, Trouble, TurnUsage, UsageLimit, Window};

use async_trait::async_trait;
use serde_json::Value;
use std::path::PathBuf;
use tokio::sync::{mpsc, oneshot};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AgentError {
    #[error("could not start {program}")]
    Spawn {
        program: String,
        #[source]
        source: std::io::Error,
    },
    #[error("the agent session has ended")]
    Closed,
    #[error("{0}")]
    Unavailable(String),
}

/// Everything a session's agent does, in order. Ends after [`Event::Exited`].
pub type Events = mpsc::Receiver<Event>;

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct StartOptions {
    /// Working directory the agent runs in.
    pub cwd: PathBuf,
    /// The first prompt.
    pub prompt: String,
    /// The agent's own session id, to continue an earlier session.
    pub resume: Option<String>,
    pub model: Option<String>,
    /// How hard the model thinks: `low`, `medium`, `high`, `xhigh` or `max` (each agent takes
    /// the nearest it has; unset: its own default).
    pub effort: Option<String>,
    /// JSON Schema the final output of every turn must match.
    pub output_schema: Option<Value>,
    /// Extra system-prompt text, appended to the agent's own.
    pub append_system_prompt: Option<String>,
    /// A system prompt that replaces the agent's own (for agents that aren't coding).
    pub system_prompt: Option<String>,
    pub access: Access,
    /// Don't keep the session: it can't be resumed, and leaves nothing on disk.
    pub ephemeral: bool,
    /// Folders of the agent's own besides `cwd`.
    pub add_dirs: Vec<PathBuf>,
    /// Folders the agent needs to read besides its own, not to change.
    pub read_dirs: Vec<PathBuf>,
    /// Files and folders the agent may never read, whatever its own settings allow.
    pub private: Vec<PathBuf>,
    /// Folders the agent may never change files in, whatever its own settings allow.
    pub untouched: Vec<PathBuf>,
    /// Commands the agent may run without asking, by how they start (`git add`). Only Claude Code
    /// can be told: Codex asks for each one its sandbox stops.
    pub allowed_commands: Vec<String>,
    /// Extra environment variables for the agent process.
    pub env: Vec<(String, String)>,
}

/// What an agent may do on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Access {
    /// Work: change files in its folders, and ask for the rest ([`Event::Permission`]).
    #[default]
    Work,
    /// Read and search: change nothing, ask nothing, and none of the person's own additions
    /// (their settings, commands and servers).
    Look,
}

impl StartOptions {
    pub fn new(cwd: impl Into<PathBuf>, prompt: impl Into<String>) -> StartOptions {
        StartOptions { cwd: cwd.into(), prompt: prompt.into(), ..Default::default() }
    }
}

impl AgentError {
    /// Its program isn't on this Mac.
    pub fn is_missing(&self) -> bool {
        matches!(self, AgentError::Spawn { source, .. } if source.kind() == std::io::ErrorKind::NotFound)
    }
}

#[async_trait]
pub trait Backend: Send + Sync {
    /// Short stable name, stored with tasks (`"claude"`, `"scripted"`).
    fn name(&self) -> &str;
    /// Start a session and send `opts.prompt` as its first turn.
    async fn start(&self, opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError>;
    /// The account its program is signed in to, asked without running the agent: it uses nothing
    /// of the plan.
    async fn account(&self, env: &[(String, String)]) -> Result<Account, AgentError>;
    /// Sign in the program's own way, in the browser it opens; done when it is. Dropping this
    /// gives up.
    async fn sign_in(&self, env: &[(String, String)]) -> Result<(), AgentError>;
}

/// A running agent. Dropping it stops the agent.
#[async_trait]
pub trait Session: Send + Sync {
    /// Send the next prompt. Only call this after the previous turn ended.
    async fn prompt(&self, text: &str) -> Result<(), AgentError>;
    /// Stop the current turn without ending the session.
    async fn interrupt(&self) -> Result<(), AgentError>;
    /// End the session and its process tree. [`Event::Exited`] follows.
    async fn stop(&self);
    /// The agent's own session id, once known. Pass it as [`StartOptions::resume`] later.
    fn native_id(&self) -> Option<String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PermissionDecision {
    Allow,
    Deny { message: String },
}

/// A tool the agent wants to use. The agent waits until you [`allow`](Self::allow) or
/// [`deny`](Self::deny) it; dropping the request unanswered denies it.
#[derive(Debug)]
pub struct PermissionRequest {
    pub id: String,
    pub tool: String,
    pub input: Value,
    pub description: Option<String>,
    reply: oneshot::Sender<PermissionDecision>,
}

impl PermissionRequest {
    /// For backend implementations: the request, and the receiver the backend awaits. The
    /// receiver yields an error when the request was dropped unanswered; treat that as a denial.
    pub fn new(
        id: impl Into<String>,
        tool: impl Into<String>,
        input: Value,
        description: Option<String>,
    ) -> (PermissionRequest, oneshot::Receiver<PermissionDecision>) {
        let (reply, rx) = oneshot::channel();
        (PermissionRequest { id: id.into(), tool: tool.into(), input, description, reply }, rx)
    }

    /// [`AgentError::Closed`] when the agent is gone and can no longer use the answer.
    pub fn respond(self, decision: PermissionDecision) -> Result<(), AgentError> {
        self.reply.send(decision).map_err(|_| AgentError::Closed)
    }

    pub fn allow(self) -> Result<(), AgentError> {
        self.respond(PermissionDecision::Allow)
    }

    pub fn deny(self, message: impl Into<String>) -> Result<(), AgentError> {
        self.respond(PermissionDecision::Deny { message: message.into() })
    }
}

/// What backends tell the agent when a permission request was dropped unanswered.
pub const DROPPED_PERMISSION: &str = "Nobody answered this permission request.";

#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct TurnOutcome {
    pub native_id: Option<String>,
    pub is_error: bool,
    /// The final text of the turn.
    pub result: Option<String>,
    /// The final output as JSON, when [`StartOptions::output_schema`] was set and the agent
    /// produced one.
    pub structured: Option<Value>,
    /// Tools that were refused during the turn.
    pub denied_tools: Vec<String>,
    /// The turn couldn't run for the state its account is in, not for anything in the work.
    pub trouble: Option<Trouble>,
    /// What the turn used, when the agent reports it.
    pub usage: Option<TurnUsage>,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Event {
    /// The agent confirmed the session; `native_id` is its own session id.
    Started {
        native_id: String,
        model: Option<String>,
        /// How hard the model thinks, when the agent says.
        effort: Option<String>,
        /// The agent's own version, when it reports one.
        agent_version: Option<String>,
    },
    /// Where the account's plan stands, as the agent just learned it.
    Windows(Vec<Window>),
    /// Text the agent wrote.
    Text(String),
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        id: String,
        is_error: bool,
        content: String,
    },
    Permission(PermissionRequest),
    TurnEnded(TurnOutcome),
    /// The agent process ended. Follows [`Session::stop`] too.
    Exited {
        code: Option<i32>,
        stderr_tail: String,
        /// What a turn that never ended had used by then, as far as the agent said.
        unfinished: Option<TurnUsage>,
    },
    /// Anything this crate doesn't model, untouched.
    Raw(Value),
    /// The agent spoke a version of its protocol this crate's typed model doesn't fully cover.
    /// The line was still handled, by a tolerant reader. Reported once per kind of message per
    /// session; see `docs/claude-protocol.md` for what to do about it.
    Drift(ProtocolDrift),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProtocolDrift {
    /// The message's `type` (or `"version"` for an agent newer than the one tested).
    pub message_type: String,
    /// Why the typed model didn't cover it.
    pub reason: String,
    /// The agent's version, once known.
    pub agent_version: Option<String>,
    /// The agent version this crate's protocol model was tested against.
    pub tested_version: String,
}
