//! Claude Code, driven headless over its stream-json protocol:
//!
//! `claude -p --input-format stream-json --output-format stream-json --verbose
//!         --permission-prompt-tool stdio [--json-schema …] [--resume …]`
//!
//! Prompts go in as `user` lines. Permission prompts come out as `control_request`
//! (`can_use_tool`) and are answered with `control_response`. A turn ends with a `result` line,
//! which carries `structured_output` when `--json-schema` is set.
//!
//! # Parsing: typed first, tolerant fallback
//!
//! Every line is parsed into the typed protocol model of [`claude_codes`], which tracks Claude
//! Code releases. Only a line that model can't read (a newer CLI changed or added a message) goes
//! to a tolerant reader that picks out the few fields Pico needs, and that fallback is reported
//! as [`Event::Drift`] with the agent's version. A CLI newer than the one `claude-codes` was tested
//! against is reported the same way when the session starts. `docs/claude-protocol.md` describes
//! what to do when drift shows up.

use crate::{
    AgentError, Backend, DROPPED_PERMISSION, Event, Events, ModelTokens, PermissionDecision, PermissionRequest,
    ProtocolDrift, Session, StartOptions, TurnOutcome, TurnUsage, UsageLimit,
};
use async_trait::async_trait;
use claude_codes::io::{ContentBlock, ToolResultContent};
use claude_codes::{ClaudeInput, ClaudeOutput, ControlRequestPayload, ControlResponse, PermissionResult};
use serde_json::{Value, json};
use std::cmp::Ordering as CmpOrdering;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Child;
use tokio::sync::{Notify, mpsc};

/// Environment variables a parent Claude Code session sets for itself. A worker must not inherit
/// them, or it may think it is nested inside that session.
const PARENT_SESSION_VARS: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_CHILD_NOTES_DIR",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
];

/// Events buffered before the reader stops reading the agent's output (backpressure).
const EVENT_BUFFER: usize = 256;
/// How long a stopped agent gets to exit before it's killed.
const STOP_GRACE: Duration = Duration::from_secs(3);
/// How much of the agent's stderr to keep for error reports.
const STDERR_TAIL: usize = 4096;

/// The Claude Code version the typed protocol model (`claude-codes`) was tested against. Kept in
/// step with `claude-codes` by `tests/claude_contract.rs`; bump both together.
pub const TESTED_VERSION: &str = "2.1.334";

/// [`TESTED_VERSION`], as a function for symmetry with the agent's reported version.
pub fn tested_version() -> &'static str {
    TESTED_VERSION
}

/// How an agent's version relates to the tested one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionFit {
    Tested,
    /// Newer than tested: new or changed messages may fall back to the tolerant reader.
    Newer,
    /// Older than tested: usually fine; the typed model accepts older shapes.
    Older,
    /// Not a version we can compare.
    Unknown,
}

/// Compare dotted numeric versions (`2.1.334`), ignoring any suffix after a space or dash.
pub fn version_fit(agent: &str, tested: &str) -> VersionFit {
    let parts = |v: &str| -> Option<Vec<u64>> {
        v.split([' ', '-']).next()?.split('.').map(|p| p.parse().ok()).collect::<Option<Vec<u64>>>()
    };
    match (parts(agent), parts(tested)) {
        (Some(a), Some(t)) => match a.cmp(&t) {
            CmpOrdering::Equal => VersionFit::Tested,
            CmpOrdering::Greater => VersionFit::Newer,
            CmpOrdering::Less => VersionFit::Older,
        },
        _ => VersionFit::Unknown,
    }
}

#[derive(Debug, Clone)]
pub struct ClaudeBackend {
    /// What Pico calls it: `claude`, or the account's own name (`claude-work`).
    pub name: String,
    /// The account's Claude Code folder (`CLAUDE_CONFIG_DIR`): its login, settings and sessions.
    /// Unset: your usual one (`~/.claude`).
    pub config_dir: Option<PathBuf>,
    /// The `claude` executable (or a stand-in for tests).
    pub program: PathBuf,
    /// Passed to `--setting-sources` when set (e.g. `"project"` to ignore user settings).
    pub setting_sources: Option<String>,
    /// Any other arguments, appended last.
    pub extra_args: Vec<String>,
}

impl Default for ClaudeBackend {
    fn default() -> Self {
        ClaudeBackend {
            name: "claude".into(),
            config_dir: None,
            program: PathBuf::from("claude"),
            setting_sources: None,
            extra_args: vec![],
        }
    }
}

impl ClaudeBackend {
    /// The arguments `start` passes, in order.
    pub fn args(&self, opts: &StartOptions) -> Vec<String> {
        let mut a: Vec<String> = [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--permission-prompt-tool",
            "stdio",
        ]
        .map(String::from)
        .to_vec();
        let mut flag = |name: &str, value: Option<String>| {
            if let Some(v) = value {
                a.extend([name.to_string(), v]);
            }
        };
        flag("--model", opts.model.clone());
        flag("--effort", opts.effort.clone());
        flag("--resume", opts.resume.clone());
        flag("--json-schema", opts.output_schema.as_ref().map(Value::to_string));
        flag("--append-system-prompt", opts.append_system_prompt.clone());
        flag("--system-prompt", opts.system_prompt.clone());
        flag("--tools", opts.tools.as_ref().map(|t| t.join(",")));
        flag("--allowedTools", (!opts.allowed_tools.is_empty()).then(|| opts.allowed_tools.join(",")));
        flag("--disallowedTools", (!opts.disallowed_tools.is_empty()).then(|| opts.disallowed_tools.join(",")));
        flag("--setting-sources", self.setting_sources.clone());
        if opts.ephemeral {
            a.push("--no-session-persistence".into());
        }
        for dir in &opts.add_dirs {
            a.extend(["--add-dir".into(), dir.display().to_string()]);
        }
        a.extend(self.extra_args.iter().cloned());
        a
    }
}

/// The JSON line that sends `text` as the next user turn.
pub fn user_line(text: &str) -> String {
    to_line(&ClaudeInput::user_message_without_session(text))
}

fn to_line(input: &ClaudeInput) -> String {
    serde_json::to_string(input).expect("claude-codes input types always serialize")
}

fn permission_line(request_id: &str, input: Value, decision: PermissionDecision) -> String {
    let result = match decision {
        PermissionDecision::Allow => PermissionResult::allow(input),
        PermissionDecision::Deny { message } => PermissionResult::deny(message),
    };
    to_line(&ClaudeInput::ControlResponse(ControlResponse::from_result(request_id, result)))
}

fn unsupported_control_line(request_id: &str, subtype: &str) -> String {
    let error = format!("Pico does not handle control request {subtype:?}");
    json!({"type": "control_response", "response": {"subtype": "error", "request_id": request_id, "error": error}})
        .to_string()
}

fn text_of(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(items) => {
            items.iter().filter_map(|i| i.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n")
        }
        other => other.to_string(),
    }
}

fn str_at<'v>(v: &'v Value, pointer: &str) -> Option<&'v str> {
    v.pointer(pointer).and_then(Value::as_str)
}

fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

/// What the stdout reader shares with the session handle.
struct Reader {
    native_id: Arc<Mutex<Option<String>>>,
    agent_version: Mutex<Option<String>>,
    /// The turn's request was refused for usage, with when it resets (`rate_limit_event`).
    rejected: Mutex<Option<Option<u64>>>,
    /// Which account it runs on (its Claude Code folder, or `default`), for [`crate::limits`].
    account: String,
    /// The process's running totals per model (`modelUsage`), to tell one turn's use from them
    /// when Claude Code doesn't say it on its own.
    totals: Mutex<BTreeMap<String, ModelTokens>>,
    /// Message types already reported as drift this session.
    drifted: Mutex<HashSet<String>>,
    events: mpsc::Sender<Event>,
    /// Lines for the agent's stdin.
    stdin: mpsc::Sender<String>,
}

impl Reader {
    fn new(
        native_id: Arc<Mutex<Option<String>>>,
        events: mpsc::Sender<Event>,
        stdin: mpsc::Sender<String>,
        account: String,
    ) -> Reader {
        Reader {
            native_id,
            agent_version: Mutex::default(),
            rejected: Mutex::default(),
            account,
            totals: Mutex::default(),
            drifted: Mutex::default(),
            events,
            stdin,
        }
    }

    fn set_native_id(&self, id: &str) {
        if !id.is_empty() {
            *self.native_id.lock().unwrap_or_else(PoisonError::into_inner) = Some(id.to_string());
        }
    }

    async fn emit(&self, event: Event) -> Result<(), AgentError> {
        self.events.send(event).await.map_err(|_| AgentError::Closed)
    }

    /// Report that the typed model didn't cover a kind of message, once per kind per session.
    async fn drift(&self, message_type: &str, reason: String) -> Result<(), AgentError> {
        if !self.drifted.lock().unwrap_or_else(PoisonError::into_inner).insert(message_type.to_string()) {
            return Ok(());
        }
        let agent_version = self.agent_version.lock().unwrap_or_else(PoisonError::into_inner).clone();
        self.emit(Event::Drift(ProtocolDrift {
            message_type: message_type.to_string(),
            reason,
            agent_version,
            tested_version: tested_version().to_string(),
        }))
        .await
    }

    /// Turn one stdout line into events: through the typed model when it can read the line,
    /// otherwise through the tolerant reader (and report the drift). `Err` when nobody reads the
    /// events any more.
    async fn handle_line(&self, line: &str) -> Result<(), AgentError> {
        let typed_error = match serde_json::from_str::<ClaudeOutput>(line) {
            Ok(output) => match self.typed(output).await? {
                Handled::Yes => return Ok(()),
                Handled::No(reason) => reason,
            },
            Err(e) => e.to_string(),
        };
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            self.drift("(not json)", typed_error).await?;
            return self.emit(Event::Raw(Value::String(line.to_string()))).await;
        };
        let message_type = v.get("type").and_then(Value::as_str).unwrap_or("(no type)").to_string();
        self.drift(&message_type, typed_error).await?;
        self.untyped(v).await
    }

    /// The typed path. `Handled::No` sends the line to the tolerant reader instead.
    async fn typed(&self, output: ClaudeOutput) -> Result<Handled, AgentError> {
        match output {
            ClaudeOutput::System(sys) if sys.is_init() => {
                let Some(init) = sys.as_init() else {
                    return Ok(Handled::No("system init didn't match the typed InitMessage".into()));
                };
                let version = sys.data.get("claude_code_version").and_then(Value::as_str).map(str::to_string);
                *self.agent_version.lock().unwrap_or_else(PoisonError::into_inner) = version.clone();
                self.set_native_id(&init.session_id);
                self.emit(Event::Started {
                    native_id: init.session_id,
                    model: init.model,
                    agent_version: version.clone(),
                })
                .await?;
                if let Some(v) = &version
                    && version_fit(v, tested_version()) == VersionFit::Newer
                {
                    let reason = format!(
                        "claude {v} is newer than {}, the version the protocol model was tested with",
                        tested_version()
                    );
                    self.drift("version", reason).await?;
                }
            }
            ClaudeOutput::Assistant(msg) => {
                for block in msg.message.content {
                    match block {
                        ContentBlock::Text(t) => self.emit(Event::Text(t.text)).await?,
                        ContentBlock::ToolUse(u) => {
                            self.emit(Event::ToolUse { id: u.id, name: u.name, input: u.input }).await?;
                        }
                        _ => {}
                    }
                }
            }
            ClaudeOutput::User(msg) => {
                for block in msg.message.content {
                    if let ContentBlock::ToolResult(r) = block {
                        let content = match r.content {
                            Some(ToolResultContent::Text(s)) => s,
                            Some(ToolResultContent::Structured(items)) => text_of(&Value::Array(items)),
                            None => String::new(),
                        };
                        let is_error = r.is_error.unwrap_or(false);
                        self.emit(Event::ToolResult { id: r.tool_use_id, is_error, content }).await?;
                    }
                }
            }
            ClaudeOutput::Result(r) => {
                let usage = serde_json::to_value(&r).ok().and_then(|v| self.turn_usage(&v));
                let native_id = non_empty(r.session_id);
                if let Some(id) = &native_id {
                    self.set_native_id(id);
                }
                let usage_limit = self.usage_limit(r.is_error, r.result.as_deref());
                self.emit(Event::TurnEnded(TurnOutcome {
                    native_id,
                    is_error: r.is_error,
                    result: r.result,
                    structured: r.structured_output.filter(|s| !s.is_null()),
                    cost_usd: Some(r.total_cost_usd),
                    denied_tools: r.permission_denials.into_iter().map(|d| d.tool_name).collect(),
                    usage_limit,
                    usage,
                }))
                .await?;
            }
            ClaudeOutput::RateLimitEvent(e) => {
                if e.rate_limit_info.status == claude_codes::RateLimitStatus::Rejected {
                    *self.rejected.lock().unwrap_or_else(PoisonError::into_inner) = Some(e.rate_limit_info.resets_at);
                }
                let raw = serde_json::to_value(&e).map(|mut v| {
                    v["type"] = "rate_limit_event".into();
                    v
                });
                if let Ok(v) = &raw {
                    crate::limits::observe(&self.account, v);
                }
                self.emit(Event::Raw(raw.unwrap_or(Value::Null))).await?;
            }
            ClaudeOutput::TranscriptResult(_) => {
                return Ok(Handled::No("a result without a subtype is a transcript line, not a turn end".into()));
            }
            ClaudeOutput::ControlRequest(req) => match req.request {
                ControlRequestPayload::CanUseTool(p) => {
                    // Tools like Bash say what they're for in their own input.
                    let description = p.input.get("description").and_then(Value::as_str).map(str::to_string);
                    self.permission(req.request_id, p.tool_name, p.input, description).await?;
                }
                other => {
                    let subtype = serde_json::to_value(&other)
                        .ok()
                        .and_then(|v| v.get("subtype").and_then(Value::as_str).map(str::to_string))
                        .unwrap_or_else(|| "?".into());
                    let _ = self.stdin.send(unsupported_control_line(&req.request_id, &subtype)).await;
                }
            },
            // Typed, but nothing Pico acts on (rate limits, stream events, progress, ...).
            other => {
                let raw = serde_json::to_value(&other).unwrap_or(Value::Null);
                self.emit(Event::Raw(raw)).await?;
            }
        }
        Ok(Handled::Yes)
    }

    async fn permission(
        &self,
        request_id: String,
        tool: String,
        input: Value,
        description: Option<String>,
    ) -> Result<(), AgentError> {
        let (request, answer) = PermissionRequest::new(request_id.clone(), tool, input.clone(), description);
        let stdin = self.stdin.clone();
        tokio::spawn(async move {
            let decision = answer.await.unwrap_or(PermissionDecision::Deny { message: DROPPED_PERMISSION.into() });
            let _ = stdin.send(permission_line(&request_id, input, decision)).await;
        });
        self.emit(Event::Permission(request)).await
    }

    /// What the turn that just ended used: Claude Code's per-model usage since its last result
    /// (2.1.309+), else the change in the process's running totals (`modelUsage`).
    fn turn_usage(&self, result: &Value) -> Option<TurnUsage> {
        let read = |models: &Value| -> Option<Vec<ModelTokens>> {
            let n = |m: &Value, k: &str| m.get(k).and_then(Value::as_u64).unwrap_or(0);
            let models = models.as_object()?;
            Some(
                models
                    .iter()
                    .map(|(name, m)| ModelTokens {
                        model: name.clone(),
                        input: n(m, "inputTokens"),
                        output: n(m, "outputTokens"),
                        cache_read: n(m, "cacheReadInputTokens"),
                        cache_write: n(m, "cacheCreationInputTokens"),
                        reasoning: n(m, "thinkingTokens"),
                        cost_usd: m.get("costUSD").and_then(Value::as_f64),
                    })
                    .collect(),
            )
        };
        let since_last = result.get("model_usage_since_last_result").and_then(read);
        let running = result.get("modelUsage").and_then(read);
        let mut totals = self.totals.lock().unwrap_or_else(PoisonError::into_inner);
        let models = match (since_last, &running) {
            (Some(turn), _) => turn,
            (None, Some(now)) => now
                .iter()
                .map(|m| {
                    let before = totals.get(&m.model).cloned().unwrap_or_default();
                    ModelTokens {
                        model: m.model.clone(),
                        input: m.input.saturating_sub(before.input),
                        output: m.output.saturating_sub(before.output),
                        cache_read: m.cache_read.saturating_sub(before.cache_read),
                        cache_write: m.cache_write.saturating_sub(before.cache_write),
                        reasoning: m.reasoning.saturating_sub(before.reasoning),
                        cost_usd: m.cost_usd.map(|c| (c - before.cost_usd.unwrap_or(0.0)).max(0.0)),
                    }
                })
                .filter(|m| m.input + m.output + m.cache_read + m.cache_write > 0)
                .collect(),
            (None, None) => return None,
        };
        if let Some(now) = running {
            *totals = now.into_iter().map(|m| (m.model.clone(), m)).collect();
        }
        Some(TurnUsage {
            models,
            duration_ms: result.get("duration_ms").and_then(Value::as_u64),
            api_ms: result.get("duration_api_ms").and_then(Value::as_u64),
        })
    }

    /// Whether a turn that just ended ran out of usage: it failed, and Claude refused the request
    /// for usage (a `rate_limit_event`) or said so in its result.
    fn usage_limit(&self, is_error: bool, result: Option<&str>) -> Option<UsageLimit> {
        let rejected = self.rejected.lock().unwrap_or_else(PoisonError::into_inner).take();
        if !is_error {
            return None;
        }
        let said = result.and_then(UsageLimit::from_message);
        match (rejected, said) {
            (None, None) => None,
            (rejected, said) => {
                let message = said.as_ref().map(|s| s.message.clone()).or_else(|| result.map(str::to_string));
                Some(UsageLimit {
                    resets_at: rejected.flatten().or(said.and_then(|s| s.resets_at)),
                    message: message.unwrap_or_else(|| "out of usage".into()),
                })
            }
        }
    }

    /// The tolerant reader, for lines the typed model can't read: picks out only the fields
    /// Pico needs, by name, and passes everything else on as [`Event::Raw`].
    async fn untyped(&self, v: Value) -> Result<(), AgentError> {
        match v.get("type").and_then(Value::as_str).unwrap_or("") {
            "system" if str_at(&v, "/subtype") == Some("init") => {
                let id = str_at(&v, "/session_id").unwrap_or_default();
                self.set_native_id(id);
                let agent_version = str_at(&v, "/claude_code_version").map(str::to_string);
                *self.agent_version.lock().unwrap_or_else(PoisonError::into_inner) = agent_version.clone();
                let model = str_at(&v, "/model").map(str::to_string);
                self.emit(Event::Started { native_id: id.to_string(), model, agent_version }).await
            }
            "assistant" => {
                for block in v.pointer("/message/content").and_then(Value::as_array).into_iter().flatten() {
                    let event = match block.get("type").and_then(Value::as_str) {
                        Some("text") => Event::Text(str_at(block, "/text").unwrap_or_default().to_string()),
                        Some("tool_use") => Event::ToolUse {
                            id: str_at(block, "/id").unwrap_or_default().to_string(),
                            name: str_at(block, "/name").unwrap_or_default().to_string(),
                            input: block.get("input").cloned().unwrap_or(Value::Null),
                        },
                        _ => continue,
                    };
                    self.emit(event).await?;
                }
                Ok(())
            }
            "user" => {
                for block in v.pointer("/message/content").and_then(Value::as_array).into_iter().flatten() {
                    if block.get("type").and_then(Value::as_str) == Some("tool_result") {
                        self.emit(Event::ToolResult {
                            id: str_at(block, "/tool_use_id").unwrap_or_default().to_string(),
                            is_error: block.get("is_error").and_then(Value::as_bool).unwrap_or(false),
                            content: text_of(block.get("content").unwrap_or(&Value::Null)),
                        })
                        .await?;
                    }
                }
                Ok(())
            }
            "result" => {
                let id = str_at(&v, "/session_id").filter(|s| !s.is_empty()).map(str::to_string);
                if let Some(id) = &id {
                    self.set_native_id(id);
                }
                let denied_tools = v
                    .get("permission_denials")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|d| d.get("tool_name").and_then(Value::as_str).map(str::to_string))
                    .collect();
                let is_error = v.get("is_error").and_then(Value::as_bool).unwrap_or(false);
                let result = str_at(&v, "/result").map(str::to_string);
                self.emit(Event::TurnEnded(TurnOutcome {
                    native_id: id,
                    is_error,
                    usage_limit: self.usage_limit(is_error, result.as_deref()),
                    usage: self.turn_usage(&v),
                    result,
                    structured: v.get("structured_output").filter(|s| !s.is_null()).cloned(),
                    cost_usd: v.get("total_cost_usd").and_then(Value::as_f64),
                    denied_tools,
                }))
                .await
            }
            "rate_limit_event" => {
                if str_at(&v, "/rate_limit_info/status") == Some("rejected") {
                    let resets_at = v.pointer("/rate_limit_info/resetsAt").and_then(Value::as_u64);
                    *self.rejected.lock().unwrap_or_else(PoisonError::into_inner) = Some(resets_at);
                }
                crate::limits::observe(&self.account, &v);
                self.emit(Event::Raw(v)).await
            }
            "control_request" => {
                let request_id = str_at(&v, "/request_id").unwrap_or_default().to_string();
                if str_at(&v, "/request/subtype") == Some("can_use_tool")
                    && let Some(tool) = str_at(&v, "/request/tool_name")
                {
                    let input = v.pointer("/request/input").cloned().unwrap_or(Value::Null);
                    let description = str_at(&v, "/request/description").map(str::to_string);
                    return self.permission(request_id, tool.to_string(), input, description).await;
                }
                // A control request we don't handle; refuse it so the agent doesn't wait forever.
                let subtype = str_at(&v, "/request/subtype").unwrap_or("?");
                let _ = self.stdin.send(unsupported_control_line(&request_id, subtype)).await;
                self.emit(Event::Raw(v)).await
            }
            _ => self.emit(Event::Raw(v)).await,
        }
    }
}

enum Handled {
    Yes,
    /// The typed model read the line but not in a way Pico can use; why.
    No(String),
}

/// End the agent and every process it started: SIGTERM to its process group, then SIGKILL
/// after a grace period.
async fn terminate(child: &mut Child) {
    #[cfg(unix)]
    if let Some(pgid) = child.id().and_then(|pid| i32::try_from(pid).ok()).and_then(rustix::process::Pid::from_raw) {
        let _ = rustix::process::kill_process_group(pgid, rustix::process::Signal::TERM);
        if tokio::time::timeout(STOP_GRACE, child.wait()).await.is_ok() {
            return;
        }
        let _ = rustix::process::kill_process_group(pgid, rustix::process::Signal::KILL);
    }
    let _ = child.start_kill();
}

#[async_trait]
impl Backend for ClaudeBackend {
    fn name(&self) -> &str {
        &self.name
    }

    async fn start(&self, opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError> {
        let mut cmd = tokio::process::Command::new(&self.program);
        cmd.args(self.args(&opts))
            .current_dir(&opts.cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        for var in PARENT_SESSION_VARS {
            cmd.env_remove(var);
        }
        if let Some(dir) = &self.config_dir {
            cmd.env("CLAUDE_CONFIG_DIR", dir);
        }
        cmd.envs(opts.env.iter().cloned());
        #[cfg(unix)]
        cmd.process_group(0); // its own group, so stopping ends the whole tree

        let spawn_error = |source| AgentError::Spawn { program: self.program.display().to_string(), source };
        let mut child = cmd.spawn().map_err(spawn_error)?;
        let (Some(mut stdin), Some(stdout), Some(mut stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(spawn_error(std::io::Error::other("stdio was not piped")));
        };

        // Writer: lines to the agent's stdin.
        let (stdin_tx, mut stdin_rx) = mpsc::channel::<String>(64);
        tokio::spawn(async move {
            while let Some(line) = stdin_rx.recv().await {
                let write = async {
                    stdin.write_all(line.as_bytes()).await?;
                    stdin.write_all(b"\n").await?;
                    stdin.flush().await
                };
                if write.await.is_err() {
                    break;
                }
            }
        });

        // stderr: keep the tail, decoded once at the end so characters aren't split.
        let stderr_task = tokio::spawn(async move {
            let mut tail = Vec::new();
            let mut buf = [0u8; 4096];
            while let Ok(n) = stderr.read(&mut buf).await {
                if n == 0 {
                    break;
                }
                tail.extend_from_slice(&buf[..n]);
                if tail.len() > 2 * STDERR_TAIL {
                    tail.drain(..tail.len() - STDERR_TAIL);
                }
            }
            String::from_utf8_lossy(&tail).into_owned()
        });

        // Reader: owns the child, so it can end it on `stop` or when the session is dropped.
        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let native_id = Arc::new(Mutex::new(opts.resume.clone()));
        let stop = Arc::new(Notify::new());
        let account = crate::limits::account_key(self.config_dir.as_deref());
        let reader = Reader::new(native_id.clone(), events_tx.clone(), stdin_tx.clone(), account);
        let stop_signal = stop.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            loop {
                tokio::select! {
                    line = lines.next_line() => match line {
                        Ok(Some(line)) if line.trim().is_empty() => {}
                        Ok(Some(line)) => {
                            if reader.handle_line(&line).await.is_err() {
                                // Nobody is listening any more.
                                terminate(&mut child).await;
                                break;
                            }
                        }
                        _ => break,
                    },
                    () = stop_signal.notified() => {
                        terminate(&mut child).await;
                        break;
                    }
                }
            }
            let code = child.wait().await.ok().and_then(|s| s.code());
            let stderr_tail = stderr_task.await.unwrap_or_default();
            let _ = events_tx.send(Event::Exited { code, stderr_tail }).await;
        });

        stdin_tx.send(user_line(&opts.prompt)).await.map_err(|_| AgentError::Closed)?;
        let session = ClaudeSession { stdin: stdin_tx, native_id, stop, next_request: AtomicU64::new(0) };
        Ok((Box::new(session), events_rx))
    }
}

struct ClaudeSession {
    stdin: mpsc::Sender<String>,
    native_id: Arc<Mutex<Option<String>>>,
    stop: Arc<Notify>,
    next_request: AtomicU64,
}

#[async_trait]
impl Session for ClaudeSession {
    async fn prompt(&self, text: &str) -> Result<(), AgentError> {
        self.stdin.send(user_line(text)).await.map_err(|_| AgentError::Closed)
    }

    async fn interrupt(&self) -> Result<(), AgentError> {
        let n = self.next_request.fetch_add(1, Ordering::Relaxed) + 1;
        let line = to_line(&ClaudeInput::interrupt(format!("pico-interrupt-{n}")));
        self.stdin.send(line).await.map_err(|_| AgentError::Closed)
    }

    async fn stop(&self) {
        self.stop.notify_one();
    }

    fn native_id(&self) -> Option<String> {
        self.native_id.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for ClaudeSession {
    fn drop(&mut self) {
        self.stop.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader() -> (Reader, mpsc::Receiver<Event>, mpsc::Receiver<String>) {
        let (events, events_rx) = mpsc::channel(1024);
        let (stdin, stdin_rx) = mpsc::channel(64);
        (Reader::new(Arc::new(Mutex::new(None)), events, stdin, "test".into()), events_rx, stdin_rx)
    }

    async fn events_of_lines(lines: &[&str]) -> Vec<Event> {
        let (r, mut rx, _stdin) = reader();
        for line in lines {
            r.handle_line(line).await.unwrap();
        }
        drop(r);
        let mut out = vec![];
        while let Some(e) = rx.recv().await {
            out.push(e);
        }
        out
    }

    async fn events_of(fixture: &str) -> Vec<Event> {
        let path = format!("{}/tests/fixtures/claude/{fixture}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("<< ")).collect();
        events_of_lines(&lines).await
    }

    fn drifts(events: &[Event]) -> Vec<&ProtocolDrift> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Drift(d) => Some(d),
                _ => None,
            })
            .collect()
    }

    fn turn_end(events: &[Event]) -> &TurnOutcome {
        events
            .iter()
            .find_map(|e| match e {
                Event::TurnEnded(o) => Some(o),
                _ => None,
            })
            .expect("a turn end")
    }

    #[tokio::test]
    async fn every_recorded_line_takes_the_typed_path() {
        for fixture in ["report.jsonl", "permission.jsonl", "two-turns.jsonl"] {
            let events = events_of(fixture).await;
            assert!(drifts(&events).is_empty(), "{fixture} fell back: {:?}", drifts(&events));
        }
    }

    #[tokio::test]
    async fn report_transcript_maps_to_started_then_structured_turn_end() {
        let events = events_of("report.jsonl").await;
        assert!(matches!(&events[0], Event::Started { native_id, agent_version: Some(v), .. }
            if !native_id.is_empty() && v == "2.1.334"));
        let outcome = turn_end(&events);
        assert_eq!(outcome.structured, Some(json!({"status": "done", "summary": "hello from probe"})));
        assert!(!outcome.is_error);
        assert!(outcome.cost_usd.is_some());
    }

    #[tokio::test]
    async fn permission_transcript_surfaces_the_request_with_its_command() {
        let events = events_of("permission.jsonl").await;
        let req = events
            .iter()
            .find_map(|e| match e {
                Event::Permission(r) => Some(r),
                _ => None,
            })
            .expect("a permission request");
        assert_eq!(req.tool, "Bash");
        assert_eq!(req.input["command"], "touch pico-probe.txt");
    }

    /// A newer CLI changed a field's type: the typed model rejects the line, the tolerant reader
    /// still gets the turn's report through, and the drift is reported once.
    #[tokio::test]
    async fn a_changed_message_falls_back_and_is_reported_once() {
        let changed = r#"{"type":"result","subtype":"success","is_error":false,"session_id":"s1","num_turns":"two","structured_output":{"status":"done","summary":"x"}}"#;
        let events = events_of_lines(&[changed, changed]).await;
        let ends: Vec<_> = events.iter().filter(|e| matches!(e, Event::TurnEnded(_))).collect();
        assert_eq!(ends.len(), 2, "both lines still end their turn");
        assert_eq!(turn_end(&events).structured, Some(json!({"status": "done", "summary": "x"})));
        let d = drifts(&events);
        assert_eq!(d.len(), 1, "reported once per kind of message");
        assert_eq!(d[0].message_type, "result");
        assert_eq!(d[0].tested_version, tested_version());
    }

    #[tokio::test]
    async fn an_unknown_message_type_is_raw_and_reported() {
        let events = events_of_lines(&[r#"{"type":"brand_new_thing","x":1}"#, "not json at all"]).await;
        assert!(events.iter().any(|e| matches!(e, Event::Raw(v) if v["type"] == "brand_new_thing")));
        assert!(events.iter().any(|e| matches!(e, Event::Raw(Value::String(_)))));
        let types: Vec<_> = drifts(&events).iter().map(|d| d.message_type.clone()).collect();
        assert_eq!(types, vec!["brand_new_thing", "(not json)"]);
    }

    #[tokio::test]
    async fn a_newer_cli_than_tested_is_reported_at_start() {
        let fixture =
            std::fs::read_to_string(format!("{}/tests/fixtures/claude/report.jsonl", env!("CARGO_MANIFEST_DIR")))
                .unwrap();
        let init = fixture.lines().find_map(|l| l.strip_prefix("<< ")).unwrap().replace("\"2.1.334\"", "\"9.0.0\"");
        let events = events_of_lines(&[&init]).await;
        assert!(matches!(&events[0], Event::Started { agent_version: Some(v), .. } if v == "9.0.0"));
        let d = drifts(&events);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].message_type, "version");
        assert_eq!(d[0].agent_version.as_deref(), Some("9.0.0"));
    }

    #[test]
    fn a_non_coding_agent_gets_its_own_prompt_no_tools_and_no_saved_session() {
        let mut opts = StartOptions::new("/", "hi");
        opts.system_prompt = Some("You dispatch work.".into());
        opts.tools = Some(vec![]);
        opts.ephemeral = true;
        let args = ClaudeBackend::default().args(&opts);
        let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].as_str());
        assert_eq!(after("--system-prompt"), Some("You dispatch work."));
        assert_eq!(after("--tools"), Some(""), "an empty list means no built-in tools");
        assert!(args.contains(&"--no-session-persistence".to_string()));
        opts.add_dirs = vec!["/Users/me".into(), "/opt/code".into()];
        let args = ClaudeBackend::default().args(&opts);
        let dirs: Vec<_> = args.windows(2).filter(|w| w[0] == "--add-dir").map(|w| w[1].as_str()).collect();
        assert_eq!(dirs, ["/Users/me", "/opt/code"]);

        opts.disallowed_tools = vec!["AskUserQuestion".into()];
        let args = ClaudeBackend::default().args(&opts);
        let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].as_str());
        assert_eq!(after("--disallowedTools"), Some("AskUserQuestion"));

        let defaults = ClaudeBackend::default().args(&StartOptions::new("/", "hi"));
        for flag in ["--system-prompt", "--tools", "--no-session-persistence", "--disallowedTools"] {
            assert!(!defaults.iter().any(|a| a == flag), "{flag} only when asked for");
        }
    }

    #[test]
    fn the_model_and_effort_go_on_the_command_line() {
        let mut opts = StartOptions::new("/", "hi");
        opts.model = Some("sonnet".into());
        opts.effort = Some("xhigh".into());
        let args = ClaudeBackend::default().args(&opts);
        let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].as_str());
        assert_eq!((after("--model"), after("--effort")), (Some("sonnet"), Some("xhigh")));
        let defaults = ClaudeBackend::default().args(&StartOptions::new("/", "hi"));
        assert!(!defaults.iter().any(|a| a == "--effort"), "its own default unless set");
    }

    #[test]
    fn versions_compare_numerically() {
        assert_eq!(version_fit("2.1.334", "2.1.334"), VersionFit::Tested);
        assert_eq!(version_fit("2.1.340", "2.1.334"), VersionFit::Newer);
        assert_eq!(version_fit("2.1.99", "2.1.334"), VersionFit::Older);
        assert_eq!(version_fit("2.1.334 (Claude Code)", "2.1.334"), VersionFit::Tested);
        assert_eq!(version_fit("nightly", "2.1.334"), VersionFit::Unknown);
    }

    #[tokio::test]
    async fn an_empty_session_id_is_not_kept() {
        let (r, _rx, _stdin) = reader();
        r.handle_line(r#"{"type":"system","subtype":"init","session_id":""}"#).await.unwrap();
        assert_eq!(*r.native_id.lock().unwrap(), None, "an empty id would later become --resume \"\"");
    }

    #[tokio::test]
    async fn unsupported_control_requests_are_refused_so_the_agent_never_hangs() {
        let (r, _rx, mut stdin) = reader();
        r.handle_line(
            r#"{"type":"control_request","request_id":"r9","request":{"subtype":"hook_callback","callback_id":"x"}}"#,
        )
        .await
        .unwrap();
        let reply: Value = serde_json::from_str(&stdin.recv().await.unwrap()).unwrap();
        assert_eq!(reply["type"], "control_response");
        assert_eq!(reply["response"]["subtype"], "error");
        assert_eq!(reply["response"]["request_id"], "r9");
    }

    #[tokio::test]
    async fn a_dropped_permission_request_is_answered_with_deny() {
        let (r, mut rx, mut stdin) = reader();
        let line = r#"{"type":"control_request","request_id":"r1","request":{"subtype":"can_use_tool","tool_name":"Bash","input":{"command":"ls"}}}"#;
        r.handle_line(line).await.unwrap();
        let Some(Event::Permission(req)) = rx.recv().await else { panic!("no permission event") };
        drop(req);
        let reply: Value = serde_json::from_str(&stdin.recv().await.unwrap()).unwrap();
        assert_eq!(reply["response"]["request_id"], "r1");
        assert_eq!(reply["response"]["response"]["behavior"], "deny");
    }

    #[test]
    fn permission_answers_use_the_wire_shape_the_cli_accepted() {
        // The shape our live probe sent and the CLI accepted.
        let allow: Value =
            serde_json::from_str(&permission_line("r1", json!({"command": "ls"}), PermissionDecision::Allow)).unwrap();
        assert_eq!(allow["type"], "control_response");
        assert_eq!(allow["response"]["subtype"], "success");
        assert_eq!(allow["response"]["request_id"], "r1");
        assert_eq!(allow["response"]["response"]["behavior"], "allow");
        assert_eq!(allow["response"]["response"]["updatedInput"]["command"], "ls");
        let deny: Value =
            serde_json::from_str(&permission_line("r2", json!({}), PermissionDecision::Deny { message: "no".into() }))
                .unwrap();
        assert_eq!(deny["response"]["response"]["behavior"], "deny");
        assert_eq!(deny["response"]["response"]["message"], "no");
        let user: Value = serde_json::from_str(&user_line("hi")).unwrap();
        assert_eq!(user["type"], "user");
        assert_eq!(user["message"]["role"], "user");
    }
}
