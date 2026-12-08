//! Codex, driven headless through `codex exec --json`, one process per turn:
//!
//! `codex exec --json --skip-git-repo-check -C <cwd> --sandbox <mode> [-m …] [--output-schema <file>]
//!            [--ephemeral] [--add-dir …] [extra args] [resume <thread id>] -`
//!
//! The prompt goes in on stdin (the `-`), so it never shows in `ps` or hits argv limits. Events
//! come out as JSON lines: `thread.started` (its `thread_id` is what `resume` takes),
//! `turn.started`, `item.started|updated|completed` for each thing the agent does, then
//! `turn.completed` or `turn.failed`, and the process exits. The next prompt runs
//! `codex exec … resume <thread id> -`, and its events arrive on the same [`Events`] channel, so a
//! session reads like one conversation, as with Claude. [`Event::Exited`] only ends the session:
//! after [`Session::stop`], or when a turn's process dies without ending its turn.
//!
//! Items become Pico's events: agent messages [`Event::Text`], commands `Bash` tool uses and
//! results, file changes `Edit`, MCP calls `mcp__<server>__<tool>`, web searches `WebSearch`.
//! Reasoning, to-do lists and other items pass through as [`Event::Raw`] (the item's JSON), and so
//! does `turn.completed`, which carries the turn's token usage. Lines are read as plain JSON,
//! picking out fields by name, so extra or missing fields never break a session; an event or item
//! type this module doesn't know is reported once as [`Event::Drift`].
//!
//! # Structured output
//!
//! `--output-schema` hands the schema to OpenAI's structured outputs, which accept only strict
//! schemas, so [`strict_schema`] converts it first: every property required, the optional ones
//! nullable. The turn's last agent message is then that JSON; it's parsed into
//! [`TurnOutcome::structured`] with null fields dropped, so optional fields read as absent again.
//!
//! # Not supported
//!
//! - Permission requests: `codex exec` has no approvals. The agent runs within its sandbox
//!   ([`CodexBackend::sandbox`], `workspace-write` by default) and never asks, so
//!   [`Event::Permission`] never comes and [`TurnOutcome::denied_tools`] is always empty.
//! - System prompts: `exec` has no flag for one. [`StartOptions::system_prompt`] and
//!   [`StartOptions::append_system_prompt`] go ahead of the first prompt of a new session, inside
//!   `<instructions>` tags; a resumed thread already has them.
//! - [`StartOptions::tools`] and [`StartOptions::allowed_tools`] are ignored: Codex's tools come
//!   from its sandbox and config, not from the session.
//! - [`StartOptions::ephemeral`] sessions last one turn: `--ephemeral` keeps nothing to resume,
//!   so a later prompt fails.
//! - Cost: Codex reports tokens, not dollars, so [`TurnOutcome::cost_usd`] is `None`.
//! - Item ids restart with every turn's process (`item_0`, …), so they're unique within a turn.

use crate::{
    AgentError, Backend, Event, Events, ModelTokens, ProtocolDrift, Session, StartOptions, TurnOutcome, TurnUsage,
    UsageLimit,
};
use async_trait::async_trait;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tempfile::TempPath;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStderr, ChildStdout};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

/// The Codex release whose `exec --json` protocol this module models (read from its source,
/// `codex-rs/exec/src/exec_events.rs`). Reported in [`ProtocolDrift::tested_version`].
pub const TESTED_VERSION: &str = "0.173.0";

/// Events buffered before the reader stops reading the agent's output (backpressure).
const EVENT_BUFFER: usize = 256;
/// How long a stopped turn gets to exit before it's killed, and an ended one to finish exiting.
const STOP_GRACE: Duration = Duration::from_secs(3);
/// How much of a turn's stderr to keep for error reports.
const STDERR_TAIL: usize = 4096;

/// Set by Codex for the commands it runs in its sandbox. A Codex started from inside one (a
/// daemon launched by a Codex session) must not inherit them, or it thinks it's sandboxed too.
const PARENT_SANDBOX_VARS: &[&str] = &["CODEX_SANDBOX", "CODEX_SANDBOX_NETWORK_DISABLED"];

/// Item types `codex exec` sends; those not modelled pass through as [`Event::Raw`] without drift.
const KNOWN_ITEMS: &[&str] = &[
    "agent_message",
    "reasoning",
    "command_execution",
    "file_change",
    "mcp_tool_call",
    "collab_tool_call",
    "web_search",
    "todo_list",
    "error",
];

#[derive(Debug, Clone)]
pub struct CodexBackend {
    /// What Pico calls it: `codex`, or the account's own name (`codex-work`).
    pub name: String,
    /// The `codex` executable (or a stand-in for tests).
    pub program: PathBuf,
    /// The account's Codex folder (`CODEX_HOME`): its login, config and sessions. Unset: your
    /// usual one (`~/.codex`).
    pub codex_home: Option<PathBuf>,
    /// `--sandbox` mode. `exec` can't ask for approval, so this is all the agent may do.
    pub sandbox: String,
    /// Any other arguments (`-c sandbox_workspace_write.network_access=true`), after Pico's own
    /// options and before `resume`, so exec-level flags work on every turn.
    pub extra_args: Vec<String>,
}

impl Default for CodexBackend {
    fn default() -> Self {
        CodexBackend {
            name: "codex".into(),
            program: PathBuf::from("codex"),
            codex_home: None,
            sandbox: "workspace-write".into(),
            extra_args: vec![],
        }
    }
}

impl CodexBackend {
    /// The arguments of one turn's process, in order: options first (`-C`, `--sandbox` and
    /// `--add-dir` aren't accepted after `resume`), then `resume <thread>` when continuing, then
    /// `-` for the prompt on stdin. `output_schema` is the file holding the strict schema, which
    /// `start` writes.
    pub fn args(&self, opts: &StartOptions, resume: Option<&str>, output_schema: Option<&Path>) -> Vec<String> {
        let mut a: Vec<String> = ["exec", "--json", "--skip-git-repo-check"].map(String::from).to_vec();
        a.extend(["-C".into(), opts.cwd.display().to_string()]);
        a.extend(["--sandbox".into(), self.sandbox.clone()]);
        if let Some(model) = &opts.model {
            a.extend(["-m".into(), model.clone()]);
        }
        if let Some(effort) = opts.effort.as_deref() {
            // Codex goes up to `xhigh`.
            let effort = if effort == "max" { "xhigh" } else { effort };
            a.extend(["-c".into(), format!("model_reasoning_effort=\"{effort}\"")]);
        }
        if let Some(path) = output_schema {
            a.extend(["--output-schema".into(), path.display().to_string()]);
        }
        if opts.ephemeral {
            a.push("--ephemeral".into());
        }
        for dir in &opts.add_dirs {
            a.extend(["--add-dir".into(), dir.display().to_string()]);
        }
        a.extend(self.extra_args.iter().cloned());
        if let Some(thread) = resume {
            a.extend(["resume".into(), thread.to_string()]);
        }
        a.push("-".into());
        a
    }
}

/// `schema` in the strict form OpenAI's structured outputs require: every object closed
/// (`additionalProperties: false`) with all its properties required, the ones that weren't made
/// nullable instead. `oneOf` becomes `anyOf`, a lone `allOf` is inlined, and keywords strict mode
/// rejects (`format`, `default`, …) are dropped; that only loosens the schema. Map-like objects
/// (`additionalProperties: {schema}`) can't be expressed and come out closed and empty.
pub fn strict_schema(schema: &Value) -> Value {
    let mut strict = schema.clone();
    make_strict(&mut strict);
    strict
}

/// Keywords strict structured outputs reject.
const UNSUPPORTED_KEYWORDS: &[&str] = &[
    "$schema",
    "default",
    "examples",
    "format",
    "uniqueItems",
    "contains",
    "minContains",
    "maxContains",
    "unevaluatedItems",
    "patternProperties",
    "propertyNames",
    "minProperties",
    "maxProperties",
    "unevaluatedProperties",
    "dependentRequired",
    "dependentSchemas",
    "if",
    "then",
    "else",
    "not",
];

fn make_strict(schema: &mut Value) {
    let Value::Object(obj) = schema else { return };
    // A lone `allOf` (how some generators attach a description to a `$ref`) is just its schema.
    while matches!(obj.get("allOf"), Some(Value::Array(all)) if all.len() == 1)
        && let Some(Value::Array(mut all)) = obj.remove("allOf")
        && let Some(Value::Object(inner)) = all.pop()
    {
        for (key, value) in inner {
            obj.entry(key).or_insert(value);
        }
    }
    for keyword in UNSUPPORTED_KEYWORDS {
        obj.remove(*keyword);
    }
    if let Some(Value::Array(one_of)) = obj.remove("oneOf") {
        match obj.get_mut("anyOf") {
            Some(Value::Array(any_of)) => any_of.extend(one_of),
            _ => {
                obj.insert("anyOf".into(), Value::Array(one_of));
            }
        }
    }
    for key in ["anyOf", "allOf", "prefixItems"] {
        if let Some(Value::Array(subs)) = obj.get_mut(key) {
            subs.iter_mut().for_each(make_strict);
        }
    }
    match obj.get_mut("items") {
        Some(Value::Array(subs)) => subs.iter_mut().for_each(make_strict),
        Some(sub) => make_strict(sub),
        None => {}
    }
    for key in ["$defs", "definitions"] {
        if let Some(Value::Object(defs)) = obj.get_mut(key) {
            defs.values_mut().for_each(make_strict);
        }
    }
    if is_object_schema(obj) {
        let required: HashSet<String> = obj
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let mut names = Vec::new();
        if let Value::Object(props) = obj.entry("properties").or_insert_with(|| json!({})) {
            for (name, prop) in props.iter_mut() {
                make_strict(prop);
                if !required.contains(name) {
                    make_nullable(prop);
                }
                names.push(Value::String(name.clone()));
            }
        }
        obj.insert("required".into(), Value::Array(names));
        obj.insert("additionalProperties".into(), Value::Bool(false));
    }
}

fn is_object_schema(obj: &Map<String, Value>) -> bool {
    match obj.get("type") {
        Some(Value::String(t)) => t == "object",
        Some(Value::Array(types)) => types.iter().any(|t| t == "object"),
        _ => obj.contains_key("properties"),
    }
}

/// Whether `schema` already lets a value be null.
fn accepts_null(schema: &Value) -> bool {
    let null_type = match schema.get("type") {
        Some(Value::String(t)) => t == "null",
        Some(Value::Array(types)) => types.iter().any(|t| t == "null"),
        _ => false,
    };
    let enum_allows = schema.get("enum").and_then(Value::as_array).is_none_or(|values| values.contains(&Value::Null));
    (null_type && enum_allows)
        || schema.get("anyOf").and_then(Value::as_array).is_some_and(|subs| subs.iter().any(accepts_null))
}

/// Let `schema` also be null: `"type": [t, "null"]` (and `null` in its `enum`), a null branch in
/// its `anyOf`, or else wrapped as `anyOf: [schema, {type: null}]`.
fn make_nullable(schema: &mut Value) {
    if accepts_null(schema) {
        return;
    }
    let Value::Object(obj) = schema else { return };
    if let Some(Value::Array(any_of)) = obj.get_mut("anyOf") {
        any_of.push(json!({"type": "null"}));
        return;
    }
    let plain = !obj.contains_key("const") && !obj.contains_key("$ref");
    match obj.get_mut("type") {
        Some(Value::Array(types)) if plain => {
            if !types.iter().any(|t| t == "null") {
                types.push(json!("null"));
            }
        }
        Some(t @ Value::String(_)) if plain => *t = json!([t.take(), "null"]),
        _ => {
            *schema = json!({"anyOf": [schema.take(), {"type": "null"}]});
            return;
        }
    }
    if let Some(Value::Array(values)) = obj.get_mut("enum")
        && !values.contains(&Value::Null)
    {
        values.push(Value::Null);
    }
}

/// Remove null-valued fields from every object, so what strict mode made nullable reads as
/// absent again (`#[serde(default)]` fields deserialize as before).
fn drop_nulls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|_, v| !v.is_null());
            map.values_mut().for_each(drop_nulls);
        }
        Value::Array(items) => items.iter_mut().for_each(drop_nulls),
        _ => {}
    }
}

/// The turn's final message as structured output, when it is JSON.
fn structured_output(text: &str) -> Option<Value> {
    let mut value = serde_json::from_str::<Value>(text.trim()).ok()?;
    drop_nulls(&mut value);
    Some(value)
}

/// The first prompt of a new session, with the system prompt ahead of it: `codex exec` has no
/// flag for one.
fn with_instructions(opts: &StartOptions, prompt: &str) -> String {
    let parts: Vec<&str> = [opts.system_prompt.as_deref(), opts.append_system_prompt.as_deref()]
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect();
    if parts.is_empty() {
        return prompt.to_string();
    }
    format!("<instructions>\n{}\n</instructions>\n\n{prompt}", parts.join("\n\n"))
}

fn write_schema(schema: &Value) -> Result<TempPath, AgentError> {
    let failed = |e: std::io::Error| AgentError::Unavailable(format!("could not write the output schema: {e}"));
    let mut file = tempfile::Builder::new().prefix("pico-codex-schema-").suffix(".json").tempfile().map_err(failed)?;
    file.write_all(strict_schema(schema).to_string().as_bytes()).map_err(failed)?;
    Ok(file.into_temp_path())
}

fn str_at<'v>(v: &'v Value, pointer: &str) -> Option<&'v str> {
    v.pointer(pointer).and_then(Value::as_str)
}

/// The text of MCP content blocks (`[{"type": "text", "text": …}]`).
fn text_of(blocks: &Value) -> String {
    blocks
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Started,
    Updated,
    Completed,
}

/// What the reader knows about the turn in flight.
#[derive(Default)]
struct TurnState {
    /// The last `agent_message`: the turn's result.
    last_message: Option<String>,
    /// The last `error` event, in case the process dies without ending the turn.
    error: Option<String>,
    /// `turn.completed` or `turn.failed` came: the process is only exiting now.
    ended: bool,
    /// Items already announced as [`Event::ToolUse`].
    tool_uses: HashSet<String>,
    /// What the turn used (from `turn.completed`).
    usage: Option<TurnUsage>,
}

/// Turns stdout lines into events. Lives as long as the session; [`TurnState`] is per turn.
struct Reader {
    events: mpsc::Sender<Event>,
    native_id: Arc<Mutex<Option<String>>>,
    model: Option<String>,
    /// An output schema was set, so the final message is JSON.
    structured: bool,
    /// The thread id [`Event::Started`] was sent for.
    announced: Option<String>,
    /// Kinds of message already reported as drift this session.
    drifted: HashSet<String>,
    turn: TurnState,
}

impl Reader {
    fn new(
        events: mpsc::Sender<Event>,
        native_id: Arc<Mutex<Option<String>>>,
        model: Option<String>,
        structured: bool,
    ) -> Reader {
        Reader {
            events,
            native_id,
            model,
            structured,
            announced: None,
            drifted: HashSet::new(),
            turn: TurnState::default(),
        }
    }

    fn native_id(&self) -> Option<String> {
        self.native_id.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    async fn emit(&self, event: Event) -> Result<(), AgentError> {
        self.events.send(event).await.map_err(|_| AgentError::Closed)
    }

    /// Report a kind of message this module doesn't know, once per kind per session.
    async fn drift(&mut self, message_type: String, reason: String) -> Result<(), AgentError> {
        if !self.drifted.insert(message_type.clone()) {
            return Ok(());
        }
        self.emit(Event::Drift(ProtocolDrift {
            message_type,
            reason,
            agent_version: None,
            tested_version: TESTED_VERSION.to_string(),
        }))
        .await
    }

    /// One stdout line. `Err` when nobody reads the events any more.
    async fn handle_line(&mut self, line: &str) -> Result<(), AgentError> {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            self.drift("(not json)".into(), "a stdout line wasn't JSON".into()).await?;
            return self.emit(Event::Raw(Value::String(line.to_string()))).await;
        };
        let kind = str_at(&v, "/type").unwrap_or("(no type)").to_string();
        match kind.as_str() {
            "thread.started" => {
                let Some(id) = str_at(&v, "/thread_id").filter(|id| !id.is_empty()) else {
                    return self.emit(Event::Raw(v)).await;
                };
                *self.native_id.lock().unwrap_or_else(PoisonError::into_inner) = Some(id.to_string());
                // Every turn's process starts the thread again; announce it once.
                if self.announced.as_deref() != Some(id) {
                    self.announced = Some(id.to_string());
                    let started =
                        Event::Started { native_id: id.to_string(), model: self.model.clone(), agent_version: None };
                    self.emit(started).await?;
                }
                Ok(())
            }
            "turn.started" => Ok(()),
            "turn.completed" => {
                let result = self.turn.last_message.clone();
                let structured = result.as_deref().filter(|_| self.structured).and_then(structured_output);
                self.turn.usage = v.get("usage").map(|u| self.usage(u));
                self.emit(Event::Raw(v)).await?;
                self.end_turn(false, result, structured).await
            }
            "turn.failed" => {
                let message = str_at(&v, "/error/message")
                    .map(str::to_string)
                    .or_else(|| self.turn.error.clone())
                    .unwrap_or_else(|| "the turn failed".into());
                self.end_turn(true, Some(message), None).await
            }
            "error" => {
                self.turn.error = str_at(&v, "/message").map(str::to_string);
                self.emit(Event::Raw(v)).await
            }
            "item.started" | "item.updated" | "item.completed" => {
                let phase = match kind.as_str() {
                    "item.started" => Phase::Started,
                    "item.updated" => Phase::Updated,
                    _ => Phase::Completed,
                };
                let item = v.get("item").cloned().unwrap_or(Value::Null);
                self.item(phase, item).await
            }
            _ => {
                let reason = format!("{kind:?} isn't one of the events codex exec {TESTED_VERSION} sends");
                self.drift(kind, reason).await?;
                self.emit(Event::Raw(v)).await
            }
        }
    }

    async fn item(&mut self, phase: Phase, item: Value) -> Result<(), AgentError> {
        let id = str_at(&item, "/id").unwrap_or_default().to_string();
        let done = phase == Phase::Completed;
        let status = str_at(&item, "/status").unwrap_or_default();
        match str_at(&item, "/type").unwrap_or("(no type)") {
            "agent_message" => {
                if !done {
                    return Ok(());
                }
                let text = str_at(&item, "/text").unwrap_or_default().to_string();
                self.turn.last_message = Some(text.clone());
                self.emit(Event::Text(text)).await
            }
            "command_execution" => {
                let command = str_at(&item, "/command").unwrap_or_default();
                self.tool_use(&id, "Bash", json!({ "command": command })).await?;
                if !done {
                    return Ok(());
                }
                let exit_code = item.get("exit_code").and_then(Value::as_i64);
                let is_error = matches!(status, "failed" | "declined") || exit_code.is_some_and(|c| c != 0);
                let mut content = str_at(&item, "/aggregated_output").unwrap_or_default().to_string();
                if content.is_empty() && status == "declined" {
                    content = "declined".into();
                }
                self.emit(Event::ToolResult { id, is_error, content }).await
            }
            "file_change" => {
                let changes = item.get("changes").cloned().unwrap_or_else(|| json!([]));
                let summary = changes
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|c| format!("{} {}", str_at(c, "/kind").unwrap_or("?"), str_at(c, "/path").unwrap_or("?")))
                    .collect::<Vec<_>>()
                    .join("\n");
                self.tool_use(&id, "Edit", json!({ "changes": changes })).await?;
                if !done {
                    return Ok(());
                }
                self.emit(Event::ToolResult { id, is_error: status == "failed", content: summary }).await
            }
            "mcp_tool_call" => {
                let server = str_at(&item, "/server").unwrap_or("?");
                let tool = str_at(&item, "/tool").unwrap_or("?");
                let input = item.get("arguments").cloned().unwrap_or(Value::Null);
                self.tool_use(&id, &format!("mcp__{server}__{tool}"), input).await?;
                if !done {
                    return Ok(());
                }
                let error = str_at(&item, "/error/message");
                let content = match error {
                    Some(message) => message.to_string(),
                    None => text_of(item.pointer("/result/content").unwrap_or(&Value::Null)),
                };
                self.emit(Event::ToolResult { id, is_error: status == "failed" || error.is_some(), content }).await
            }
            "web_search" => {
                // The query may only be known once the search is done.
                let query = str_at(&item, "/query").unwrap_or_default();
                if !query.is_empty() || done {
                    self.tool_use(&id, "WebSearch", json!({ "query": query })).await?;
                }
                if !done {
                    return Ok(());
                }
                self.emit(Event::ToolResult { id, is_error: false, content: String::new() }).await
            }
            other => {
                if !KNOWN_ITEMS.contains(&other) {
                    let reason = format!("{other:?} isn't one of the items codex exec {TESTED_VERSION} sends");
                    self.drift(format!("item.{other}"), reason).await?;
                }
                self.emit(Event::Raw(item)).await
            }
        }
    }

    /// Announce a tool use the first time its item shows up (started, or completed only).
    async fn tool_use(&mut self, id: &str, name: &str, input: Value) -> Result<(), AgentError> {
        if !self.turn.tool_uses.insert(id.to_string()) {
            return Ok(());
        }
        self.emit(Event::ToolUse { id: id.to_string(), name: name.to_string(), input }).await
    }

    async fn end_turn(
        &mut self,
        is_error: bool,
        result: Option<String>,
        structured: Option<Value>,
    ) -> Result<(), AgentError> {
        self.turn.ended = true;
        let usage_limit = result.as_deref().filter(|_| is_error).and_then(UsageLimit::from_message);
        let usage = self.turn.usage.take();
        self.emit(Event::TurnEnded(TurnOutcome {
            native_id: self.native_id(),
            is_error,
            result,
            structured,
            cost_usd: None,
            denied_tools: vec![],
            usage_limit,
            usage,
        }))
        .await
    }

    /// A turn's `usage`: OpenAI counts cached input in `input_tokens` and reasoning in
    /// `output_tokens`. Codex doesn't price it.
    fn usage(&self, u: &Value) -> TurnUsage {
        let n = |k: &str| u.get(k).and_then(Value::as_u64).unwrap_or(0);
        let cached = n("cached_input_tokens");
        TurnUsage {
            models: vec![ModelTokens {
                model: self.model.clone().unwrap_or_else(|| "codex".into()),
                input: n("input_tokens").saturating_sub(cached),
                output: n("output_tokens"),
                cache_read: cached,
                cache_write: n("cache_write_input_tokens"),
                reasoning: n("reasoning_output_tokens"),
                cost_usd: None,
            }],
            duration_ms: None,
            api_ms: None,
        }
    }
}

/// End a process and every process it started: SIGTERM to its process group, then SIGKILL after
/// a grace period. (As `claude::terminate`.)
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

/// Keep the tail of a process's stderr, decoded once at the end so characters aren't split.
async fn stderr_tail(mut stderr: ChildStderr) -> String {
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
}

/// One turn's process.
struct Turn {
    child: Child,
    lines: Lines<BufReader<ChildStdout>>,
    stderr: JoinHandle<String>,
}

/// The next non-empty stdout line of the running turn; `None` once its stdout closes. Never
/// resolves when no turn runs.
async fn next_line(turn: &mut Option<Turn>) -> Option<String> {
    let Some(turn) = turn else { return std::future::pending().await };
    loop {
        match turn.lines.next_line().await {
            Ok(Some(line)) if line.trim().is_empty() => {}
            Ok(Some(line)) => return Some(line),
            _ => return None,
        }
    }
}

/// Read what's left of a turn's output, until its stdout closes.
async fn drain(turn: &mut Option<Turn>, reader: &mut Reader) -> Result<(), AgentError> {
    while let Some(line) = next_line(turn).await {
        reader.handle_line(&line).await?;
    }
    Ok(())
}

enum Control {
    Prompt(String, oneshot::Sender<Result<(), AgentError>>),
    Interrupt,
    Stop,
}

/// Owns the session: spawns each turn's process, reads it, and obeys the session handle.
struct Driver {
    backend: CodexBackend,
    opts: StartOptions,
    /// The strict output schema; deleted when the session ends.
    schema_file: Option<TempPath>,
    reader: Reader,
    turn: Option<Turn>,
}

impl Driver {
    /// Start a turn's process: a new thread, or `resume` of the session's thread once there is one.
    fn spawn_turn(&mut self, text: &str) -> Result<(), AgentError> {
        let resume = self.reader.native_id();
        let prompt = if resume.is_none() { with_instructions(&self.opts, text) } else { text.to_string() };
        let mut cmd = tokio::process::Command::new(&self.backend.program);
        cmd.args(self.backend.args(&self.opts, resume.as_deref(), self.schema_file.as_deref()))
            .current_dir(&self.opts.cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        for var in PARENT_SANDBOX_VARS {
            cmd.env_remove(var);
        }
        if let Some(home) = &self.backend.codex_home {
            cmd.env("CODEX_HOME", home);
        }
        cmd.envs(self.opts.env.iter().cloned());
        #[cfg(unix)]
        cmd.process_group(0); // its own group, so stopping ends the whole tree

        let spawn_error = |source| AgentError::Spawn { program: self.backend.program.display().to_string(), source };
        let mut child = cmd.spawn().map_err(spawn_error)?;
        let (Some(mut stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(spawn_error(std::io::Error::other("stdio was not piped")));
        };
        // The prompt, then end of input: `-` reads stdin to the end.
        tokio::spawn(async move {
            let _ = stdin.write_all(prompt.as_bytes()).await;
            let _ = stdin.shutdown().await;
        });
        self.reader.turn = TurnState::default();
        self.turn =
            Some(Turn { child, lines: BufReader::new(stdout).lines(), stderr: tokio::spawn(stderr_tail(stderr)) });
        Ok(())
    }

    /// Wait for the turn's process (already exiting, or killed) and collect how it ended.
    async fn reap(&mut self) -> (Option<i32>, String) {
        let Some(mut turn) = self.turn.take() else { return (None, String::new()) };
        let code = turn.child.wait().await.ok().and_then(|s| s.code());
        // A grandchild holding stderr open mustn't hold up the session.
        let stderr_tail = tokio::time::timeout(STOP_GRACE, turn.stderr).await.ok().and_then(Result::ok);
        (code, stderr_tail.unwrap_or_default())
    }

    async fn prompt(&mut self, text: &str) -> Result<(), AgentError> {
        if self.turn.is_some() {
            if !self.reader.turn.ended {
                return Err(AgentError::Unavailable("a Codex turn is still running; wait for it to end".into()));
            }
            // The last turn ended and its process is exiting; let it finish before resuming.
            match tokio::time::timeout(STOP_GRACE, drain(&mut self.turn, &mut self.reader)).await {
                Ok(read) => read?,
                Err(_) => {
                    if let Some(turn) = &mut self.turn {
                        terminate(&mut turn.child).await;
                    }
                }
            }
            self.reap().await;
        }
        if self.opts.ephemeral && self.reader.native_id().is_some() {
            return Err(AgentError::Unavailable("an ephemeral Codex session keeps nothing to resume".into()));
        }
        self.spawn_turn(text)
    }

    async fn interrupt(&mut self) -> Result<(), AgentError> {
        let Some(turn) = &mut self.turn else { return Ok(()) };
        if self.reader.turn.ended {
            return Ok(()); // nothing left to interrupt
        }
        terminate(&mut turn.child).await;
        self.reap().await;
        self.reader.end_turn(true, Some("interrupted".into()), None).await
    }

    async fn stop(&mut self) {
        if let Some(turn) = &mut self.turn {
            terminate(&mut turn.child).await;
        }
        let (code, stderr_tail) = self.reap().await;
        let _ = self.reader.emit(Event::Exited { code, stderr_tail }).await;
    }

    async fn run(mut self, mut control: mpsc::UnboundedReceiver<Control>) {
        loop {
            tokio::select! {
                request = control.recv() => match request {
                    Some(Control::Prompt(text, reply)) => {
                        let result = self.prompt(&text).await;
                        let closed = matches!(result, Err(AgentError::Closed));
                        let _ = reply.send(result);
                        if closed {
                            break; // nobody reads the events any more
                        }
                    }
                    Some(Control::Interrupt) => {
                        if self.interrupt().await.is_err() {
                            break;
                        }
                    }
                    Some(Control::Stop) | None => break,
                },
                line = next_line(&mut self.turn) => match line {
                    Some(line) => {
                        if self.reader.handle_line(&line).await.is_err() {
                            break;
                        }
                    }
                    None => {
                        let (code, stderr_tail) = self.reap().await;
                        if self.reader.turn.ended {
                            continue; // a finished turn; the session waits for the next prompt
                        }
                        // The process died mid-turn: end the turn with its last error, if it
                        // said one, then the session.
                        if let Some(message) = self.reader.turn.error.clone() {
                            let _ = self.reader.end_turn(true, Some(message), None).await;
                        }
                        let _ = self.reader.emit(Event::Exited { code, stderr_tail }).await;
                        return;
                    }
                },
            }
        }
        self.stop().await;
    }
}

#[async_trait]
impl Backend for CodexBackend {
    fn name(&self) -> &str {
        &self.name
    }

    async fn start(&self, mut opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError> {
        let schema_file = opts.output_schema.as_ref().map(write_schema).transpose()?;
        let (events_tx, events_rx) = mpsc::channel(EVENT_BUFFER);
        let native_id = Arc::new(Mutex::new(opts.resume.clone().filter(|id| !id.is_empty())));
        let reader = Reader::new(events_tx, native_id.clone(), opts.model.clone(), opts.output_schema.is_some());
        let prompt = std::mem::take(&mut opts.prompt);
        let mut driver = Driver { backend: self.clone(), opts, schema_file, reader, turn: None };
        driver.spawn_turn(&prompt)?;
        let (control, control_rx) = mpsc::unbounded_channel();
        tokio::spawn(driver.run(control_rx));
        Ok((Box::new(CodexSession { control, native_id }), events_rx))
    }
}

struct CodexSession {
    control: mpsc::UnboundedSender<Control>,
    native_id: Arc<Mutex<Option<String>>>,
}

#[async_trait]
impl Session for CodexSession {
    /// Runs the next turn as `codex exec resume <thread>`. Fails while a turn is still running.
    async fn prompt(&self, text: &str) -> Result<(), AgentError> {
        let (reply, answer) = oneshot::channel();
        self.control.send(Control::Prompt(text.to_string(), reply)).map_err(|_| AgentError::Closed)?;
        answer.await.map_err(|_| AgentError::Closed)?
    }

    /// Kills the running turn's process; the turn ends with an "interrupted" error, and the next
    /// prompt resumes the thread.
    async fn interrupt(&self) -> Result<(), AgentError> {
        self.control.send(Control::Interrupt).map_err(|_| AgentError::Closed)
    }

    async fn stop(&self) {
        let _ = self.control.send(Control::Stop);
    }

    fn native_id(&self) -> Option<String> {
        self.native_id.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for CodexSession {
    fn drop(&mut self) {
        let _ = self.control.send(Control::Stop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn events_of_lines(lines: &[&str], structured: bool) -> Vec<Event> {
        let (events, mut rx) = mpsc::channel(1024);
        let mut r = Reader::new(events, Arc::new(Mutex::new(None)), Some("gpt-5-codex".into()), structured);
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

    fn drifts(events: &[Event]) -> Vec<String> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Drift(d) => Some(d.message_type.clone()),
                _ => None,
            })
            .collect()
    }

    /// Every object in `schema` is closed and requires all its properties.
    fn assert_strict(schema: &Value, at: &str) {
        match schema {
            Value::Object(obj) => {
                if is_object_schema(obj) {
                    assert_eq!(obj.get("additionalProperties"), Some(&json!(false)), "open object at {at}");
                    let props: Vec<&String> = obj["properties"].as_object().unwrap().keys().collect();
                    let required: Vec<&str> =
                        obj["required"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect();
                    assert_eq!(props, required, "not all required at {at}");
                }
                for keyword in UNSUPPORTED_KEYWORDS {
                    assert!(!obj.contains_key(*keyword), "{keyword} left at {at}");
                }
                for (k, v) in obj {
                    assert_strict(v, &format!("{at}/{k}"));
                }
            }
            Value::Array(items) => items.iter().enumerate().for_each(|(i, v)| assert_strict(v, &format!("{at}/{i}"))),
            _ => {}
        }
    }

    #[test]
    fn effort_is_the_reasoning_effort_up_to_xhigh() {
        let mut opts = StartOptions::new("/", "hi");
        opts.effort = Some("max".into());
        let args = CodexBackend::default().args(&opts, None, None);
        let at = args.iter().position(|a| a == "-c").expect("a -c override");
        assert_eq!(args[at + 1], "model_reasoning_effort=\"xhigh\"");
        opts.effort = Some("low".into());
        assert!(CodexBackend::default().args(&opts, None, None).contains(&"model_reasoning_effort=\"low\"".into()));
    }

    #[test]
    fn optional_properties_become_required_and_nullable() {
        let schema = json!({
            "type": "object",
            "properties": {
                "status": {"type": "string", "enum": ["done", "blocked"]},
                "note": {"type": "string", "format": "uri", "default": null},
                "tone": {"type": "string", "enum": ["ok", "bad"]},
                "count": {"type": ["integer", "null"]},
                "tags": {"type": "array", "items": {"type": "string"}},
            },
            "required": ["status"],
        });
        let strict = strict_schema(&schema);
        assert_eq!(strict["required"], json!(["count", "note", "status", "tags", "tone"]));
        assert_eq!(strict["additionalProperties"], json!(false));
        assert_eq!(strict["properties"]["status"], json!({"type": "string", "enum": ["done", "blocked"]}));
        assert_eq!(strict["properties"]["note"], json!({"type": ["string", "null"]}), "format and default dropped");
        assert_eq!(strict["properties"]["tone"], json!({"type": ["string", "null"], "enum": ["ok", "bad", null]}));
        assert_eq!(strict["properties"]["count"], json!({"type": ["integer", "null"]}), "already nullable");
        assert_eq!(strict["properties"]["tags"]["type"], json!(["array", "null"]));
    }

    #[test]
    fn nested_objects_refs_and_unions_are_made_strict_too() {
        let schema = json!({
            "type": "object",
            "properties": {
                "checks": {"type": "array", "items": {
                    "type": "object",
                    "properties": {"name": {"type": "string"}, "url": {"type": "string"}},
                    "required": ["name"],
                }},
                "visual": {"oneOf": [
                    {"type": "object", "properties": {"kind": {"const": "tree"}}, "required": ["kind"]},
                    {"type": "object", "properties": {"kind": {"const": "facts"}}, "required": ["kind"]},
                ]},
                "owner": {"$ref": "#/$defs/Person"},
                "described": {"allOf": [{"$ref": "#/$defs/Person"}], "description": "who"},
            },
            "required": ["checks", "visual"],
            "$defs": {"Person": {"type": "object", "properties": {"name": {"type": "string"}}}},
        });
        let strict = strict_schema(&schema);
        assert_strict(&strict, "");
        let check = &strict["properties"]["checks"]["items"];
        assert_eq!(check["properties"]["url"]["type"], json!(["string", "null"]));
        assert_eq!(check["properties"]["name"]["type"], json!("string"));
        let visual = &strict["properties"]["visual"];
        assert!(visual.get("oneOf").is_none());
        assert_eq!(visual["anyOf"].as_array().unwrap().len(), 2, "required, so not nullable");
        assert_eq!(strict["properties"]["owner"], json!({"anyOf": [{"$ref": "#/$defs/Person"}, {"type": "null"}]}));
        assert_eq!(
            strict["properties"]["described"],
            json!({"anyOf": [{"$ref": "#/$defs/Person", "description": "who"}, {"type": "null"}]}),
            "a lone allOf is inlined"
        );
        assert_eq!(strict["$defs"]["Person"]["required"], json!(["name"]));
        assert_eq!(strict["$defs"]["Person"]["properties"]["name"]["type"], json!(["string", "null"]));
    }

    /// Pico's own report schema, as workers get it: strict, and what comes back (nulls for
    /// everything not said) still reads as a report.
    #[test]
    fn the_report_schema_goes_strict_and_its_answers_still_parse() {
        let strict = strict_schema(&pico_protocol::Report::json_schema());
        assert_strict(&strict, "");
        let required: Vec<&str> = strict["required"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert!(required.contains(&"status") && required.contains(&"proof") && required.contains(&"facts"));

        let answer = r#"{"status":"done","summary":"Fixed the flaky test","blocker":null,"question":null,
            "options":null,"recommendation":null,"proof":"cargo test: 12 passed",
            "checks":[{"name":"cargo test","status":"pass","summary":null,"detail":null,"url":null}],
            "facts":null,"next":null}"#;
        let structured = structured_output(answer).unwrap();
        assert_eq!(structured["checks"][0], json!({"name": "cargo test", "status": "pass"}));
        let report: pico_protocol::Report = serde_json::from_value(structured).unwrap();
        assert_eq!(report.status, pico_protocol::ReportStatus::Done);
        assert_eq!(report.proof.as_deref(), Some("cargo test: 12 passed"));
        assert!(report.options.is_empty() && report.blocker.is_none());
    }

    #[test]
    fn instructions_go_ahead_of_the_first_prompt_only_when_set() {
        let mut opts = StartOptions::new("/", "hi");
        assert_eq!(with_instructions(&opts, "hi"), "hi");
        opts.system_prompt = Some("You dispatch work.".into());
        opts.append_system_prompt = Some("Answer tersely.".into());
        assert_eq!(
            with_instructions(&opts, "hi"),
            "<instructions>\nYou dispatch work.\n\nAnswer tersely.\n</instructions>\n\nhi"
        );
    }

    #[tokio::test]
    async fn file_changes_mcp_calls_and_searches_become_tool_uses() {
        let events = events_of_lines(
            &[
                r#"{"type":"item.completed","item":{"id":"item_1","type":"file_change","changes":[{"path":"src/lib.rs","kind":"update"},{"path":"src/new.rs","kind":"add"}],"status":"completed"}}"#,
                r#"{"type":"item.started","item":{"id":"item_2","type":"mcp_tool_call","server":"github","tool":"get_issue","arguments":{"number":7},"result":null,"error":null,"status":"in_progress"}}"#,
                r#"{"type":"item.completed","item":{"id":"item_2","type":"mcp_tool_call","server":"github","tool":"get_issue","arguments":{"number":7},"result":{"content":[{"type":"text","text":"Flaky test"}],"structured_content":null},"error":null,"status":"completed"}}"#,
                r#"{"type":"item.started","item":{"id":"item_3","type":"web_search","query":""}}"#,
                r#"{"type":"item.completed","item":{"id":"item_3","type":"web_search","query":"tokio select cancel safety","action":{"type":"search"}}}"#,
            ],
            false,
        )
        .await;
        let uses: Vec<(String, String, Value)> = events
            .iter()
            .filter_map(|e| match e {
                Event::ToolUse { id, name, input } => Some((id.clone(), name.clone(), input.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(uses.len(), 3, "one use per item, however many phases: {uses:?}");
        assert_eq!(uses[0].1, "Edit");
        assert_eq!(uses[0].2["changes"][1]["path"], "src/new.rs");
        assert_eq!(uses[1], ("item_2".into(), "mcp__github__get_issue".into(), json!({"number": 7})));
        assert_eq!(uses[2].2, json!({"query": "tokio select cancel safety"}));
        let results: Vec<(String, bool, String)> = events
            .iter()
            .filter_map(|e| match e {
                Event::ToolResult { id, is_error, content } => Some((id.clone(), *is_error, content.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(results[0], ("item_1".into(), false, "update src/lib.rs\nadd src/new.rs".into()));
        assert_eq!(results[1], ("item_2".into(), false, "Flaky test".into()));
        assert_eq!(results.len(), 3);
        assert!(drifts(&events).is_empty());
    }

    #[tokio::test]
    async fn a_failed_mcp_call_is_an_error_result() {
        let events = events_of_lines(
            &[
                r#"{"type":"item.completed","item":{"id":"item_0","type":"mcp_tool_call","server":"s","tool":"t","arguments":{},"result":null,"error":{"message":"server crashed"},"status":"failed"}}"#,
            ],
            false,
        )
        .await;
        assert!(events.iter().any(|e| matches!(e, Event::ToolResult { is_error: true, content, .. }
            if content == "server crashed")));
    }

    #[tokio::test]
    async fn reasoning_and_todo_lists_pass_through_raw() {
        let events = events_of_lines(
            &[
                r#"{"type":"item.completed","item":{"id":"item_0","type":"reasoning","text":"**Planning the fix**"}}"#,
                r#"{"type":"item.updated","item":{"id":"item_1","type":"todo_list","items":[{"text":"Reproduce","completed":true}]}}"#,
            ],
            false,
        )
        .await;
        let raw_types: Vec<&str> = events
            .iter()
            .filter_map(|e| match e {
                Event::Raw(v) => v["type"].as_str(),
                _ => None,
            })
            .collect();
        assert_eq!(raw_types, ["reasoning", "todo_list"]);
        assert!(drifts(&events).is_empty(), "known items aren't drift");
    }

    #[tokio::test]
    async fn unknown_events_and_items_are_raw_and_reported_once() {
        let events = events_of_lines(
            &[
                r#"{"type":"thread.renamed","name":"x"}"#,
                r#"{"type":"thread.renamed","name":"y"}"#,
                r#"{"type":"item.completed","item":{"id":"item_0","type":"hologram","extra":1}}"#,
                "not json at all",
            ],
            false,
        )
        .await;
        assert_eq!(drifts(&events), ["thread.renamed", "item.hologram", "(not json)"]);
        let raws = events.iter().filter(|e| matches!(e, Event::Raw(_))).count();
        assert_eq!(raws, 4, "every line still comes through");
        let Some(Event::Drift(d)) = events.iter().find(|e| matches!(e, Event::Drift(_))) else { unreachable!() };
        assert_eq!(d.tested_version, TESTED_VERSION);
    }

    #[tokio::test]
    async fn the_thread_is_announced_once_however_many_turns_start_it() {
        let started = r#"{"type":"thread.started","thread_id":"0199a213-81c0-7800-8aa1-bbab2a035a53"}"#;
        let events = events_of_lines(&[started, started, r#"{"type":"thread.started","thread_id":""}"#], false).await;
        let ids: Vec<&str> = events
            .iter()
            .filter_map(|e| match e {
                Event::Started { native_id, model, .. } => {
                    assert_eq!(model.as_deref(), Some("gpt-5-codex"));
                    Some(native_id.as_str())
                }
                _ => None,
            })
            .collect();
        assert_eq!(ids, ["0199a213-81c0-7800-8aa1-bbab2a035a53"]);
    }

    #[tokio::test]
    async fn without_a_schema_the_final_message_is_only_the_result() {
        let events = events_of_lines(
            &[
                r#"{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"{\"a\":1}"}}"#,
                r#"{"type":"turn.completed","usage":{"input_tokens":1,"cached_input_tokens":0,"output_tokens":1,"reasoning_output_tokens":0}}"#,
            ],
            false,
        )
        .await;
        let Some(Event::TurnEnded(outcome)) = events.last() else { panic!("no turn end") };
        assert_eq!(outcome.result.as_deref(), Some("{\"a\":1}"));
        assert_eq!(outcome.structured, None);
    }
}
