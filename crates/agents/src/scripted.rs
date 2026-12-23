//! A fake agent that follows a script, for tests of anything built on this crate: no process, no
//! model, deterministic. Turn events are sent from `start` and `prompt` before they return; a
//! permission answer continues the turn on a spawned task, so let the runtime run (yield) before
//! reading what follows it.
//!
//! ```
//! use pico_agents::scripted::{Script, ScriptedBackend};
//! use serde_json::json;
//!
//! let backend = ScriptedBackend::new();
//! backend.push(
//!     Script::new()
//!         .turn(|t| {
//!             t.text("Looking at the test")
//!                 .permission("Bash", json!({"command": "cargo test"}))
//!                 .end(json!({"status": "needs_decision", "summary": "Retry or skip?"}))
//!         })
//!         .turn(|t| t.end(json!({"status": "done", "summary": "Retried", "proof": "cargo test: ok"}))),
//! );
//! ```

use crate::{
    Access, Account, AgentError, Backend, DROPPED_PERMISSION, Event, Events, ModelTokens, PermissionDecision,
    PermissionRequest, Session, StartOptions, Trouble, TurnOutcome, TurnUsage, UsageLimit, Window,
};
use async_trait::async_trait;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::mpsc;

/// What every scripted turn says it used: 1000 tokens in (800 from the cache), 100 out, 1¢.
pub fn scripted_usage() -> TurnUsage {
    TurnUsage {
        models: vec![ModelTokens {
            model: "scripted".into(),
            input: 200,
            output: 100,
            cache_read: 800,
            cache_write: 0,
            reasoning: 0,
            cost_usd: Some(0.01),
        }],
        duration_ms: Some(1500),
        api_ms: Some(1200),
    }
}

/// Plenty for any scenario; a test that fills it is stuck in a loop.
const EVENT_BUFFER: usize = 4096;

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Text(String),
    ToolUse {
        name: String,
        input: Value,
    },
    /// The agent learns where the account's plan stands.
    Windows(Vec<Window>),
    /// Ask permission. On allow, the turn continues; on deny, `on_deny` runs instead of the rest.
    Permission {
        tool: String,
        input: Value,
        on_deny: Vec<Step>,
    },
    /// End the turn. `structured` is the turn's final JSON output, if any.
    End {
        structured: Option<Value>,
        result: Option<String>,
        is_error: bool,
        trouble: Option<Trouble>,
    },
    /// The process dies.
    Exit {
        code: Option<i32>,
    },
    /// Stop here without ending the turn: the agent goes quiet (for silence detection tests).
    Hang,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Turn {
    pub steps: Vec<Step>,
}

impl Turn {
    #[must_use]
    pub fn text(mut self, s: &str) -> Turn {
        self.steps.push(Step::Text(s.into()));
        self
    }
    #[must_use]
    pub fn tool(mut self, name: &str, input: Value) -> Turn {
        self.steps.push(Step::ToolUse { name: name.into(), input });
        self
    }
    #[must_use]
    pub fn windows(mut self, windows: &[Window]) -> Turn {
        self.steps.push(Step::Windows(windows.to_vec()));
        self
    }
    #[must_use]
    pub fn permission(mut self, tool: &str, input: Value) -> Turn {
        self.steps.push(Step::Permission { tool: tool.into(), input, on_deny: vec![] });
        self
    }
    #[must_use]
    pub fn permission_or(mut self, tool: &str, input: Value, on_deny: Turn) -> Turn {
        self.steps.push(Step::Permission { tool: tool.into(), input, on_deny: on_deny.steps });
        self
    }
    /// End the turn with this structured output.
    #[must_use]
    pub fn end(mut self, structured: Value) -> Turn {
        let result = Some(structured.to_string());
        self.steps.push(Step::End { structured: Some(structured), result, is_error: false, trouble: None });
        self
    }
    /// End the turn out of usage (resetting at `resets_at`, Unix seconds), having done nothing.
    #[must_use]
    pub fn out_of_usage(mut self, resets_at: Option<u64>) -> Turn {
        let message = "You've hit your 5-hour limit · resets 2:10am (America/New_York)".to_string();
        self.steps.push(Step::End {
            structured: None,
            result: Some(message.clone()),
            is_error: true,
            trouble: Some(Trouble::OutOfUsage(UsageLimit { resets_at, message })),
        });
        self
    }
    /// End the turn for nobody being signed in, having done nothing.
    #[must_use]
    pub fn signed_out(mut self) -> Turn {
        self.steps.push(Step::End {
            structured: None,
            result: Some("Not logged in · Please run /login".into()),
            is_error: true,
            trouble: Some(Trouble::SignedOut),
        });
        self
    }
    /// End the turn with plain text and no structured output.
    #[must_use]
    /// Say `text`, then end the turn with a report: like Claude Code with a structured report,
    /// whose `result` is the report and whose last words are the text before it.
    pub fn end_after(self, text: &str, structured: Value) -> Turn {
        self.text(text).end(structured)
    }

    pub fn end_text(mut self, text: &str) -> Turn {
        self.steps.push(Step::End { structured: None, result: Some(text.into()), is_error: false, trouble: None });
        self
    }
    #[must_use]
    pub fn exit(mut self, code: Option<i32>) -> Turn {
        self.steps.push(Step::Exit { code });
        self
    }
    #[must_use]
    pub fn hang(mut self) -> Turn {
        self.steps.push(Step::Hang);
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct Script {
    pub native_id: Option<String>,
    pub turns: VecDeque<Turn>,
}

impl Script {
    pub fn new() -> Script {
        Script::default()
    }
    /// Use this native session id instead of a generated one.
    #[must_use]
    pub fn id(mut self, native_id: &str) -> Script {
        self.native_id = Some(native_id.into());
        self
    }
    #[must_use]
    pub fn turn(mut self, build: impl FnOnce(Turn) -> Turn) -> Script {
        self.turns.push_back(build(Turn::default()));
        self
    }
}

/// What the fake agents were asked to do, for assertions.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    Start {
        native_id: String,
        prompt: String,
        resume: Option<String>,
        cwd: String,
        system: Option<String>,
        env: Vec<(String, String)>,
        model: Option<String>,
        effort: Option<String>,
    },
    Prompt {
        native_id: String,
        text: String,
    },
    Permission {
        native_id: String,
        tool: String,
        decision: PermissionDecision,
    },
    Interrupt {
        native_id: String,
    },
    Stop {
        native_id: String,
    },
    SignIn,
}

struct Live {
    turns: VecDeque<Turn>,
    stopped: bool,
    events: mpsc::Sender<Event>,
}

#[derive(Default)]
struct State {
    queue: VecDeque<Script>,
    sessions: HashMap<String, Live>,
    calls: Vec<Call>,
    account: Account,
    next_id: u64,
    next_request: u64,
}

/// See the [module docs](self).
#[derive(Clone)]
pub struct ScriptedBackend {
    name: String,
    state: Arc<Mutex<State>>,
    /// Those of the agents it starts only to look, when they have their own.
    looks: Option<Arc<Mutex<State>>>,
}

impl Default for ScriptedBackend {
    fn default() -> Self {
        ScriptedBackend::named("scripted")
    }
}

impl ScriptedBackend {
    pub fn new() -> ScriptedBackend {
        ScriptedBackend::default()
    }

    /// Another fake agent (another account or provider), with its own scripts and sessions,
    /// signed in.
    pub fn named(name: &str) -> ScriptedBackend {
        let backend = ScriptedBackend { name: name.into(), state: Arc::default(), looks: None };
        backend.set_account(Account { signed_in: true, ..Account::default() });
        backend
    }

    /// The agents it starts only to look ([`Access::Look`]), from here on with scripts, sessions
    /// and calls of their own: what of this backend starts them.
    #[must_use]
    pub fn lookers(&mut self) -> ScriptedBackend {
        let state = Arc::clone(self.looks.get_or_insert_with(Arc::default));
        ScriptedBackend { name: self.name.clone(), state, looks: None }
    }

    /// What the agent says of its account from now on.
    pub fn set_account(&self, account: Account) {
        self.state().account = account;
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        // A panicking test thread must not hide the real failure behind a poison error.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Queue a script for the next session started without `resume`.
    pub fn push(&self, script: Script) {
        self.state().queue.push_back(script);
    }

    /// Everything the fake agents were asked to do, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.state().calls.clone()
    }

    /// Prompts (including first prompts) received by the session with this native id.
    pub fn prompts_for(&self, native_id: &str) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter_map(|c| match c {
                Call::Start { native_id: n, prompt, .. } | Call::Prompt { native_id: n, text: prompt }
                    if n == native_id =>
                {
                    Some(prompt)
                }
                _ => None,
            })
            .collect()
    }

    /// Scripts not yet used.
    pub fn unused_scripts(&self) -> usize {
        self.state().queue.len()
    }

    /// Play steps until the turn ends, pauses at a permission, or hangs.
    fn play(&self, native_id: &str, steps: Vec<Step>) {
        let mut st = self.state();
        let request = st.next_request + 1;
        let Some(live) = st.sessions.get_mut(native_id) else { return };
        if live.stopped {
            return;
        }
        let events = live.events.clone();
        let send = |ev: Event| {
            // A full buffer means a runaway test; a closed one means the reader gave up.
            if let Err(mpsc::error::TrySendError::Full(_)) = events.try_send(ev) {
                panic!("scripted session {native_id}: event buffer full");
            }
        };
        let mut steps = VecDeque::from(steps);
        let mut used_request = false;
        while let Some(step) = steps.pop_front() {
            match step {
                Step::Text(s) => send(Event::Text(s)),
                Step::Windows(windows) => send(Event::Windows(windows)),
                Step::ToolUse { name, input } => send(Event::ToolUse { id: format!("tool-{name}"), name, input }),
                Step::Permission { tool, input, on_deny } => {
                    used_request = true;
                    let (req, answer) = PermissionRequest::new(format!("perm-{request}"), tool.clone(), input, None);
                    send(Event::Permission(req));
                    let (me, id, rest) = (self.clone(), native_id.to_string(), Vec::from(steps));
                    tokio::spawn(async move {
                        let decision =
                            answer.await.unwrap_or(PermissionDecision::Deny { message: DROPPED_PERMISSION.into() });
                        me.state().calls.push(Call::Permission {
                            native_id: id.clone(),
                            tool,
                            decision: decision.clone(),
                        });
                        let next = if decision == PermissionDecision::Allow { rest } else { on_deny };
                        me.play(&id, next);
                    });
                    break;
                }
                Step::End { structured, result, is_error, trouble } => {
                    send(Event::TurnEnded(TurnOutcome {
                        native_id: Some(native_id.to_string()),
                        is_error,
                        result,
                        structured,
                        denied_tools: vec![],
                        usage: trouble.is_none().then(scripted_usage),
                        trouble,
                    }));
                    break;
                }
                Step::Exit { code } => {
                    live.stopped = true;
                    send(Event::Exited { code, stderr_tail: String::new(), unfinished: None });
                    break;
                }
                Step::Hang => break,
            }
        }
        if used_request {
            st.next_request = request;
        }
    }

    fn next_turn(&self, native_id: &str) -> Result<Turn, AgentError> {
        self.state()
            .sessions
            .get_mut(native_id)
            .and_then(|l| l.turns.pop_front())
            .ok_or_else(|| AgentError::Unavailable(format!("script for {native_id} has no turn left")))
    }
}

#[async_trait]
impl Backend for ScriptedBackend {
    fn name(&self) -> &str {
        &self.name
    }

    async fn start(&self, opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError> {
        if let Some(looks) = self.looks.clone().filter(|_| opts.access == Access::Look) {
            return ScriptedBackend { name: self.name.clone(), state: looks, looks: None }.start(opts).await;
        }
        let (tx, rx) = mpsc::channel(EVENT_BUFFER);
        let native_id = {
            let mut st = self.state();
            let native_id = if let Some(id) = &opts.resume {
                // Continue an earlier session: same remaining turns, a new channel (as after a restart).
                let live = st
                    .sessions
                    .get_mut(id)
                    .ok_or_else(|| AgentError::Unavailable(format!("no scripted session {id} to resume")))?;
                live.events = tx.clone();
                live.stopped = false;
                id.clone()
            } else {
                let script = st
                    .queue
                    .pop_front()
                    .ok_or_else(|| AgentError::Unavailable("no script queued for this session".into()))?;
                st.next_id += 1;
                let id = script.native_id.clone().unwrap_or_else(|| format!("scripted-{}", st.next_id));
                st.sessions.insert(id.clone(), Live { turns: script.turns, stopped: false, events: tx.clone() });
                id
            };
            st.calls.push(Call::Start {
                native_id: native_id.clone(),
                prompt: opts.prompt.clone(),
                resume: opts.resume.clone(),
                cwd: opts.cwd.display().to_string(),
                system: opts.append_system_prompt.clone(),
                env: opts.env.clone(),
                model: opts.model.clone(),
                effort: opts.effort.clone(),
            });
            native_id
        };
        let _ = tx.try_send(Event::Started {
            native_id: native_id.clone(),
            model: Some(opts.model.clone().unwrap_or_else(|| "scripted".into())),
            effort: opts.effort,
            agent_version: None,
        });
        let turn = self.next_turn(&native_id)?;
        self.play(&native_id, turn.steps);
        Ok((Box::new(ScriptedSession { backend: self.clone(), native_id }), rx))
    }

    async fn account(&self, _env: &[(String, String)]) -> Result<Account, AgentError> {
        Ok(self.state().account.clone())
    }

    async fn sign_in(&self, _env: &[(String, String)]) -> Result<(), AgentError> {
        let mut state = self.state();
        state.calls.push(Call::SignIn);
        state.account.signed_in = true;
        Ok(())
    }
}

struct ScriptedSession {
    backend: ScriptedBackend,
    native_id: String,
}

#[async_trait]
impl Session for ScriptedSession {
    async fn prompt(&self, text: &str) -> Result<(), AgentError> {
        {
            let mut st = self.backend.state();
            st.calls.push(Call::Prompt { native_id: self.native_id.clone(), text: text.into() });
            if st.sessions.get(&self.native_id).is_none_or(|l| l.stopped) {
                return Err(AgentError::Closed);
            }
        }
        let turn = self.backend.next_turn(&self.native_id)?;
        self.backend.play(&self.native_id, turn.steps);
        Ok(())
    }

    async fn interrupt(&self) -> Result<(), AgentError> {
        self.backend.state().calls.push(Call::Interrupt { native_id: self.native_id.clone() });
        Ok(())
    }

    async fn stop(&self) {
        let mut st = self.backend.state();
        st.calls.push(Call::Stop { native_id: self.native_id.clone() });
        if let Some(live) = st.sessions.get_mut(&self.native_id)
            && !live.stopped
        {
            live.stopped = true;
            let _ = live.events.try_send(Event::Exited { code: None, stderr_tail: String::new(), unfinished: None });
        }
    }

    fn native_id(&self) -> Option<String> {
        Some(self.native_id.clone())
    }
}

/// Like a real agent process, a dropped session ends (silently: no [`Call::Stop`] is recorded).
impl Drop for ScriptedSession {
    fn drop(&mut self) {
        let mut st = self.backend.state();
        if let Some(live) = st.sessions.get_mut(&self.native_id)
            && !live.stopped
        {
            live.stopped = true;
            let _ = live.events.try_send(Event::Exited { code: None, stderr_tail: String::new(), unfinished: None });
        }
    }
}
