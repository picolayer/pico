//! Live worker sessions, keyed by task id. Forwards each session's events to the lead as plain
//! [`WorkerEvent`]s on one bounded channel, and keeps permission requests until they're answered.
//!
//! All mutable state sits behind one lock, never held across an `.await` or while answering a
//! permission request (answering can make an agent raise the next request at once).

use pico_agents::{
    AgentError, Backend, Event, Events, PermissionDecision, PermissionRequest, Session, StartOptions, TurnOutcome,
};
use pico_protocol::TaskId;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use tokio::sync::mpsc;

/// Worker events buffered for the lead before workers' own buffers start filling.
const EVENT_BUFFER: usize = 1024;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkerEvent {
    Started {
        native_id: String,
        agent_version: Option<String>,
        model: Option<String>,
    },
    /// What the worker is doing: text, tool calls and their results (clipped for the log; the
    /// agent's own transcript has everything).
    Activity(Activity),
    Permission {
        request_id: String,
        tool: String,
        input: Value,
        description: Option<String>,
    },
    TurnEnded(TurnEnd),
    /// The process ended. `expected` is true when we stopped it.
    Exited {
        code: Option<i32>,
        stderr_tail: String,
        expected: bool,
    },
    /// The agent's protocol has moved past the typed model (see `docs/claude-protocol.md`).
    Drift {
        message_type: String,
        reason: String,
        agent_version: Option<String>,
        tested_version: String,
    },
}

/// Something a worker did mid-turn.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Activity {
    Text {
        text: String,
    },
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
    /// A message type the SDK doesn't model (hooks, status updates, ...).
    Other {
        message_type: Option<String>,
    },
}

/// Longest text, tool output or input string kept in the log, in characters.
const CLIP: usize = 2000;

fn clip(s: String) -> String {
    if s.chars().count() <= CLIP {
        s
    } else {
        format!("{}… [{} chars]", s.chars().take(CLIP).collect::<String>(), s.chars().count())
    }
}

/// `v` with every long string clipped.
fn clip_json(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(clip(s)),
        Value::Array(a) => Value::Array(a.into_iter().map(clip_json).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, clip_json(v))).collect()),
        other => other,
    }
}

/// How a worker's turn ended (the parts of the SDK's [`TurnOutcome`] the lead uses).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnEnd {
    pub native_id: Option<String>,
    pub is_error: bool,
    pub result: Option<String>,
    pub structured: Option<Value>,
    pub cost_usd: Option<f64>,
    pub denied_tools: Vec<String>,
    /// The agent's account ran out of usage, so the turn did nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_of_usage: Option<OutOfUsage>,
    /// What the turn used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<pico_protocol::StepUse>,
    /// What the agent wrote last in the turn, in full (after its last tool call): a write-up,
    /// when it wrote one. (With a structured report, `result` is the report, not this.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_text: Option<String>,
}

/// The SDK's usage, as Pico keeps it.
pub fn step_use(u: pico_agents::TurnUsage) -> pico_protocol::StepUse {
    pico_protocol::StepUse {
        models: u
            .models
            .into_iter()
            .map(|m| pico_protocol::TokenUse {
                model: m.model,
                input_tokens: m.input,
                output_tokens: m.output,
                cache_read_tokens: m.cache_read,
                cache_write_tokens: m.cache_write,
                reasoning_tokens: m.reasoning,
                cost_usd: m.cost_usd,
            })
            .collect(),
        duration_ms: u.duration_ms,
        api_ms: u.api_ms,
    }
}

/// An agent's account is out of usage.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OutOfUsage {
    /// When it resets, in Unix seconds, if the agent said.
    pub resets_at: Option<u64>,
    pub message: String,
}

impl From<pico_agents::UsageLimit> for OutOfUsage {
    fn from(l: pico_agents::UsageLimit) -> Self {
        OutOfUsage { resets_at: l.resets_at, message: l.message }
    }
}

impl From<TurnOutcome> for TurnEnd {
    fn from(o: TurnOutcome) -> Self {
        TurnEnd {
            native_id: o.native_id,
            is_error: o.is_error,
            result: o.result,
            structured: o.structured,
            cost_usd: o.cost_usd,
            denied_tools: o.denied_tools,
            out_of_usage: o.usage_limit.map(Into::into),
            used: o.usage.map(step_use),
            final_text: None,
        }
    }
}

/// The lead's end of the pool: every worker event, tagged with its task id.
pub type WorkerEvents = mpsc::Receiver<(TaskId, WorkerEvent)>;

struct Live {
    generation: u64,
    session: Arc<dyn Session>,
}

#[derive(Default)]
struct State {
    sessions: HashMap<TaskId, Live>,
    /// Keyed by (task, request id): request ids are only unique per agent.
    pending: HashMap<(TaskId, String), PermissionRequest>,
    /// Generations we're stopping on purpose, so their exit isn't reported as a crash.
    stopping: HashSet<u64>,
}

struct Inner {
    backends: HashMap<String, Arc<dyn Backend>>,
    state: Mutex<State>,
    next_generation: AtomicU64,
    events: mpsc::Sender<(TaskId, WorkerEvent)>,
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Cheap to clone. Dropping the last clone drops every session, which stops their agents.
#[derive(Clone)]
pub struct WorkerPool {
    inner: Arc<Inner>,
}

impl WorkerPool {
    pub fn new(backends: Vec<Arc<dyn Backend>>) -> (WorkerPool, WorkerEvents) {
        let (events, rx) = mpsc::channel(EVENT_BUFFER);
        let inner = Inner {
            backends: backends.into_iter().map(|b| (b.name().to_string(), b)).collect(),
            state: Mutex::default(),
            next_generation: AtomicU64::new(1),
            events,
        };
        (WorkerPool { inner: Arc::new(inner) }, rx)
    }

    /// Start a new session for `task_id`, replacing any old one.
    pub async fn start(&self, task_id: TaskId, backend: &str, opts: StartOptions) -> Result<(), AgentError> {
        self.start_in(task_id, backend, opts, None).await
    }

    /// [`start`](Self::start), in a worktree that's made first if it isn't there (with its
    /// project's setup, when it's new). That happens on the session, so it doesn't hold you up.
    pub async fn start_in(
        &self,
        task_id: TaskId,
        backend: &str,
        opts: StartOptions,
        prep: Option<crate::worktree::Prep>,
    ) -> Result<(), AgentError> {
        let mut b = self
            .inner
            .backends
            .get(backend)
            .cloned()
            .ok_or_else(|| AgentError::Unavailable(format!("no agent backend named {backend:?}")))?;
        if let Some(prep) = prep {
            b = Arc::new(crate::worktree::Prepared::new(b, prep));
        }
        let (session, events) = b.start(opts).await?;
        let generation = self.inner.next_generation.fetch_add(1, Ordering::Relaxed);
        // Registered before its events are forwarded, so an early exit can't race the insert.
        self.inner.state().sessions.insert(task_id, Live { generation, session: Arc::from(session) });
        tokio::spawn(forward(Arc::downgrade(&self.inner), task_id, generation, events));
        Ok(())
    }

    pub fn is_live(&self, task_id: TaskId) -> bool {
        self.inner.state().sessions.contains_key(&task_id)
    }

    /// Send a prompt to the live session; [`AgentError::Closed`] when there is none.
    pub async fn prompt(&self, task_id: TaskId, text: &str) -> Result<(), AgentError> {
        let session = self.inner.state().sessions.get(&task_id).map(|l| l.session.clone());
        match session {
            Some(s) => s.prompt(text).await,
            None => Err(AgentError::Closed),
        }
    }

    /// Answer a pending permission request. `false` if it's no longer pending or its agent is gone.
    pub fn answer_permission(&self, task_id: TaskId, request_id: &str, decision: PermissionDecision) -> bool {
        // Take it out first: the lock must not be held while the agent reacts to the answer.
        let request = self.inner.state().pending.remove(&(task_id, request_id.to_string()));
        request.is_some_and(|r| r.respond(decision).is_ok())
    }

    pub fn has_pending_permission(&self, task_id: TaskId, request_id: &str) -> bool {
        self.inner.state().pending.contains_key(&(task_id, request_id.to_string()))
    }

    /// Stop a task's session; its exit will be reported as expected.
    pub async fn stop(&self, task_id: TaskId) {
        let session = {
            let mut st = self.inner.state();
            let live = st.sessions.get(&task_id).map(|l| (l.generation, l.session.clone()));
            if let Some((generation, _)) = &live {
                st.stopping.insert(*generation);
            }
            live.map(|(_, s)| s)
        };
        if let Some(s) = session {
            s.stop().await;
        }
    }

    /// Tasks with a running session, in id order.
    pub fn live_tasks(&self) -> Vec<TaskId> {
        let mut ids: Vec<TaskId> = self.inner.state().sessions.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// Stop every session. Returns the task ids stopped.
    pub async fn stop_all(&self) -> Vec<TaskId> {
        let ids = self.live_tasks();
        for id in &ids {
            self.stop(*id).await;
        }
        ids
    }
}

/// Forward one session's events to the lead until it ends or the pool is gone.
async fn forward(pool: Weak<Inner>, task_id: TaskId, generation: u64, mut events: Events) {
    // What the agent has written since its last tool call: at the end of a turn, its last words.
    let mut said = String::new();
    while let Some(event) = events.recv().await {
        let Some(inner) = pool.upgrade() else { return };
        match &event {
            Event::Text(text) => {
                if !said.is_empty() {
                    said.push_str("\n\n");
                }
                said.push_str(text);
            }
            Event::ToolUse { name, .. } if name != "StructuredOutput" => said.clear(),
            _ => {}
        }
        let ev = match event {
            Event::Started { native_id, agent_version, model } => {
                WorkerEvent::Started { native_id, agent_version, model }
            }
            Event::Text(text) => WorkerEvent::Activity(Activity::Text { text: clip(text) }),
            Event::ToolUse { id, name, input } => {
                WorkerEvent::Activity(Activity::ToolUse { id, name, input: clip_json(input) })
            }
            Event::ToolResult { id, is_error, content } => {
                WorkerEvent::Activity(Activity::ToolResult { id, is_error, content: clip(content) })
            }
            Event::Raw(v) => WorkerEvent::Activity(Activity::Other {
                message_type: v.get("type").and_then(Value::as_str).map(str::to_string),
            }),
            Event::Drift(d) => WorkerEvent::Drift {
                message_type: d.message_type,
                reason: d.reason,
                agent_version: d.agent_version,
                tested_version: d.tested_version,
            },
            Event::Permission(req) => {
                let ev = WorkerEvent::Permission {
                    request_id: req.id.clone(),
                    tool: req.tool.clone(),
                    input: req.input.clone(),
                    description: req.description.clone(),
                };
                inner.state().pending.insert((task_id, req.id.clone()), req);
                ev
            }
            Event::TurnEnded(o) => {
                let mut end: TurnEnd = o.into();
                let last = std::mem::take(&mut said);
                end.final_text = Some(last).filter(|t| !t.trim().is_empty());
                WorkerEvent::TurnEnded(end)
            }
            Event::Exited { code, stderr_tail } => {
                let mut st = inner.state();
                let expected = st.stopping.remove(&generation);
                // Forget the session only if it's still this one (not a newer resume), and drop
                // its unanswered requests: nobody can answer them any more.
                if st.sessions.get(&task_id).is_some_and(|l| l.generation == generation) {
                    st.sessions.remove(&task_id);
                    st.pending.retain(|(t, _), _| *t != task_id);
                }
                WorkerEvent::Exited { code, stderr_tail, expected }
            }
            _ => WorkerEvent::Activity(Activity::Other { message_type: None }),
        };
        let sender = inner.events.clone();
        drop(inner);
        if sender.send((task_id, ev)).await.is_err() {
            return; // the lead is gone
        }
    }
}
