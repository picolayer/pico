//! What `codex app-server` says, as events, and the answers to what it asks.
//!
//! Messages are read as plain JSON, a field at a time by name, so a newer Codex's extra fields
//! never break a session. A kind of item this doesn't know is reported once as
//! [`Event::Drift`](crate::Event::Drift).

use super::{Turns, access, initialized, request, schema};
use crate::link::{Link, str_at};
use crate::process::Reads;
use crate::{
    Access, AgentError, Event, ModelTokens, PermissionDecision, Trouble, TurnOutcome, TurnUsage, UsageLimit, Window,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Items that say nothing Pico acts on: passed on as they are.
const PLAIN_ITEMS: &[&str] = &[
    "userMessage",
    "hookPrompt",
    "functionCallOutput",
    "plan",
    "reasoning",
    "dynamicToolCall",
    "collabAgentToolCall",
    "subAgentActivity",
    "imageView",
    "imageGeneration",
    "sleep",
    "enteredReviewMode",
    "exitedReviewMode",
    "contextCompaction",
];

/// What starts the session once Codex is ready.
pub(super) struct Opening {
    /// The parameters of `thread/start` (or `thread/resume`, when they name a thread).
    pub thread: Value,
    pub prompt: String,
}

pub(super) struct Reader {
    link: Link,
    turns: Arc<Turns>,
    opening: Option<Opening>,
    cwd: PathBuf,
    access: Access,
    version: Option<String>,
    model: String,
    usage: Usage,
    plan: Plan,
    /// The files each change under way is to, for when Codex asks about one: it names only the item.
    changes: HashMap<String, Vec<String>>,
    turn: Turn,
}

/// The turn under way.
#[derive(Default)]
struct Turn {
    /// The last thing said: the turn's result.
    last: Option<String>,
    /// Items already told of as a [`Event::ToolUse`].
    told: HashSet<String>,
    denied: Vec<String>,
}

impl Reads for Reader {
    async fn line(&mut self, line: &str) -> Result<(), AgentError> {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            self.link.drift("(not json)", "a line wasn't JSON".into()).await?;
            return self.link.emit(Event::Raw(Value::String(line.to_string()))).await;
        };
        if let Some(method) = answered(&message) {
            return self.answer(&method, &message).await;
        }
        let method = str_at(&message, "/method").unwrap_or_default().to_string();
        let params = message.get("params").unwrap_or(&Value::Null);
        match message.get("id") {
            Some(id) => self.asked(id, &method, params).await,
            None => self.told(&method, params, &message).await,
        }
    }

    fn unfinished(&mut self) -> Option<TurnUsage> {
        self.usage.take(&self.model)
    }
}

/// The method of the request `message` answers, if it is an answer.
pub(super) fn answered(message: &Value) -> Option<String> {
    if message.get("result").is_none() && message.get("error").is_none() {
        return None;
    }
    let id = message.get("id")?.as_str()?;
    Some(id.split_once('#').map_or(id, |(method, _)| method).to_string())
}

/// Whether what `account/read` says is that somebody is signed in, or nobody has to be (a model
/// of the person's own).
pub(super) fn signed_in(account: &Value) -> bool {
    account.get("account").is_some_and(|a| !a.is_null()) || account.get("requiresOpenaiAuth") == Some(&json!(false))
}

impl Reader {
    pub fn new(link: Link, turns: Arc<Turns>, opening: Opening, cwd: PathBuf, access: Access) -> Reader {
        Reader {
            link,
            turns,
            opening: Some(opening),
            cwd,
            access,
            version: None,
            model: "codex".into(),
            usage: Usage::default(),
            plan: Plan::default(),
            changes: HashMap::new(),
            turn: Turn::default(),
        }
    }

    async fn send(&self, line: String) -> Result<(), AgentError> {
        self.link.stdin.send(line).await.map_err(|_| AgentError::Closed)
    }

    /// The answer to a request of ours.
    async fn answer(&mut self, method: &str, message: &Value) -> Result<(), AgentError> {
        if let Some(error) = message.get("error") {
            return match method {
                // Without a plan (an API key), there's nothing to say of one.
                "account/rateLimits/read" | "turn/interrupt" => Ok(()),
                _ => self.failed(error).await,
            };
        }
        let result = message.get("result").unwrap_or(&Value::Null);
        match method {
            "initialize" => {
                // `pico/0.180.0 (Mac OS …)`: its own version, after the name it was given.
                let version = str_at(result, "/userAgent").and_then(|a| a.split_once('/')?.1.split(' ').next());
                self.version = version.map(str::to_string);
                self.send(initialized()).await?;
                self.send(request("account/read", self.turns.number(), &json!({}))).await
            }
            "account/read" if signed_in(result) => self.open().await,
            "account/read" => {
                self.end(true, Some("Nobody is signed in to Codex".into()), Some(Trouble::SignedOut)).await
            }
            "thread/start" | "thread/resume" => self.opened(result).await,
            "turn/start" => {
                self.turns.set_now(str_at(result, "/turn/id"));
                Ok(())
            }
            "account/rateLimits/read" => {
                let limits = result.get("rateLimits").unwrap_or(&Value::Null);
                self.plan.id = str_at(limits, "/limitId").map(str::to_string);
                self.windows(limits).await
            }
            _ => Ok(()),
        }
    }

    async fn open(&mut self) -> Result<(), AgentError> {
        let Some(opening) = &mut self.opening else { return Ok(()) };
        let params = opening.thread.take();
        let method = if params.get("threadId").is_some() { "thread/resume" } else { "thread/start" };
        self.send(request("account/rateLimits/read", self.turns.number(), &json!({}))).await?;
        self.send(request(method, self.turns.number(), &params)).await
    }

    /// The thread is there: its first turn starts, if it's held to what Pico allows.
    async fn opened(&mut self, started: &Value) -> Result<(), AgentError> {
        let Some(opening) = self.opening.take() else { return Ok(()) };
        let Some(thread) = str_at(started, "/thread/id").filter(|_| access::took(started)) else {
            let why = "This Codex doesn't keep to what Pico lets it do: update Codex";
            return self.end(true, Some(why.into()), None).await;
        };
        let text = |pointer: &str| str_at(started, pointer).map(str::to_string);
        self.link.set_native_id(thread);
        if let Some(model) = text("/model") {
            self.model = model;
        }
        self.link
            .emit(Event::Started {
                native_id: thread.to_string(),
                model: text("/model"),
                effort: self.turns.effort.clone().or_else(|| text("/reasoningEffort")),
                agent_version: self.version.clone(),
            })
            .await?;
        self.link.set_version(self.version.clone()).await?;
        self.send(self.turns.start(thread, &opening.prompt)).await
    }

    /// Something Codex wants an answer to. Whatever isn't known here is refused, so it never waits
    /// for an answer nobody gives.
    async fn asked(&mut self, id: &Value, method: &str, params: &Value) -> Result<(), AgentError> {
        let text = |key: &str| params.get(key).and_then(Value::as_str).map(str::to_string);
        let reply = {
            let id = id.clone();
            move |result: Value| json!({"id": id, "result": result}).to_string()
        };
        let known = match method {
            // Not what's typed into a command already running (`writeStdin`).
            "item/commandExecution/requestApproval" if text("kind").is_none_or(|k| k == "command") => {
                let (tool, input) = self.command(params);
                Some((tool, input, text("reason"), decision as fn(bool) -> Value))
            }
            "item/fileChange/requestApproval" if self.access == Access::Work => {
                let item = text("itemId").unwrap_or_default();
                let mut paths = self.changes.get(&item).cloned().unwrap_or_default();
                paths.extend(text("grantRoot"));
                return self.ask_files(&item, paths, text("reason"), reply).await;
            }
            "mcpServer/elicitation/request" => {
                server_tool(params).map(|(tool, input, why)| (tool, input, why, action as fn(bool) -> Value))
            }
            _ => None,
        };
        match known {
            Some((tool, input, why, answer)) if self.access == Access::Work => {
                let asked = id.to_string();
                let answer = move |said| reply(answer(said == PermissionDecision::Allow));
                self.link.ask(&asked, tool, input, why, answer).await
            }
            Some((_, _, _, answer)) => self.send(reply(answer(false))).await,
            None => self.send(reply_no(method, reply, id)).await,
        }
    }

    /// The command Codex wants to run outside its sandbox, as a tool's use: with the folder, when
    /// it isn't the session's own.
    fn command(&self, params: &Value) -> (String, Value) {
        if let Some(host) = str_at(params, "/networkApprovalContext/host") {
            return ("Network".into(), json!({"url": host}));
        }
        let mut command = plain(str_at(params, "/command").unwrap_or_default());
        if let Some(cwd) = str_at(params, "/cwd").filter(|cwd| Path::new(cwd) != self.cwd) {
            command = format!("cd {} && {command}", shlex::try_quote(cwd).unwrap_or(cwd.into()));
        }
        ("Bash".into(), json!({"command": command, "description": str_at(params, "/reason")}))
    }

    /// Ask about each file of a change: all of them are allowed, or none is changed.
    async fn ask_files(
        &self,
        item: &str,
        paths: Vec<String>,
        why: Option<String>,
        reply: impl FnOnce(Value) -> String + Send + 'static,
    ) -> Result<(), AgentError> {
        let mut answers = vec![];
        for (n, path) in paths.into_iter().enumerate() {
            let input = json!({"file_path": path});
            answers.push(self.link.question(&format!("{item}/{n}"), "Edit".into(), input, why.clone()).await?);
        }
        let stdin = self.link.stdin.clone();
        tokio::spawn(async move {
            let mut all = !answers.is_empty();
            for answer in answers {
                all &= answer.await == PermissionDecision::Allow;
            }
            let _ = stdin.send(reply(decision(all))).await;
        });
        Ok(())
    }

    /// Something Codex tells.
    async fn told(&mut self, method: &str, params: &Value, message: &Value) -> Result<(), AgentError> {
        let ours = str_at(params, "/threadId") == self.link.native_id().as_deref();
        match method {
            "turn/started" if ours => {
                self.turns.set_now(str_at(params, "/turn/id"));
                Ok(())
            }
            "item/started" | "item/completed" => {
                let item = params.get("item").unwrap_or(&Value::Null);
                self.item(item, method == "item/completed", ours).await
            }
            "thread/tokenUsage/updated" => {
                let thread = str_at(params, "/threadId").unwrap_or_default();
                self.usage.update(thread, params.get("tokenUsage").unwrap_or(&Value::Null), self.turns.running());
                Ok(())
            }
            "account/rateLimits/updated" => self.windows(params.get("rateLimits").unwrap_or(&Value::Null)).await,
            "turn/completed" if ours => {
                let error = params.pointer("/turn/error").filter(|e| !e.is_null());
                match (str_at(params, "/turn/status"), error) {
                    (_, Some(error)) => self.failed(error).await,
                    (Some("completed"), None) => {
                        let last = self.turn.last.take();
                        self.end(false, last, None).await
                    }
                    (status, None) => {
                        let why = if status == Some("interrupted") { "interrupted" } else { "the turn failed" };
                        self.end(true, Some(why.into()), None).await
                    }
                }
            }
            _ => self.link.emit(Event::Raw(message.clone())).await,
        }
    }

    async fn item(&mut self, item: &Value, done: bool, ours: bool) -> Result<(), AgentError> {
        let id = str_at(item, "/id").unwrap_or_default();
        let text = |pointer: &str| str_at(item, pointer).unwrap_or_default().to_string();
        let status = str_at(item, "/status").unwrap_or_default();
        let kind = str_at(item, "/type").unwrap_or("(no type)");
        let (tool, input, result) = match kind {
            "agentMessage" => {
                if !done || !ours {
                    return Ok(());
                }
                self.turn.last = Some(text("/text"));
                return self.link.emit(Event::Text(text("/text"))).await;
            }
            "commandExecution" => {
                let output = text("/aggregatedOutput");
                let output = if output.is_empty() && status == "declined" { "declined".into() } else { output };
                ("Bash".to_string(), json!({"command": plain(&text("/command"))}), output)
            }
            "fileChange" => return self.files(id, item, status, done).await,
            "mcpToolCall" => {
                let said = str_at(item, "/error/message").map(str::to_string);
                let output = said.unwrap_or_else(|| blocks(item.pointer("/result/content")));
                let input = item.get("arguments").cloned().unwrap_or(Value::Null);
                (format!("mcp__{}__{}", text("/server"), text("/tool")), input, output)
            }
            "webSearch" => ("WebSearch".to_string(), json!({"query": text("/query")}), String::new()),
            _ => {
                if !PLAIN_ITEMS.contains(&kind) {
                    let reason = format!("{kind:?} isn't one of the items of codex app-server");
                    self.link.drift(&format!("item.{kind}"), reason).await?;
                }
                return if done { self.link.emit(Event::Raw(item.clone())).await } else { Ok(()) };
            }
        };
        // A search says what for only once it's done.
        if !done && kind == "webSearch" {
            return Ok(());
        }
        self.tool_use(id, &tool, input).await?;
        if !done {
            return Ok(());
        }
        let failed = matches!(status, "failed" | "declined")
            || item.get("exitCode").and_then(Value::as_i64).is_some_and(|code| code != 0);
        if status == "declined" {
            self.turn.denied.push(tool);
        }
        self.link.emit(Event::ToolResult { id: id.to_string(), is_error: failed, content: result }).await
    }

    /// A change of files: an edit of each.
    async fn files(&mut self, id: &str, item: &Value, status: &str, done: bool) -> Result<(), AgentError> {
        let changes = item.get("changes").and_then(Value::as_array).into_iter().flatten();
        let paths: Vec<String> = changes
            .flat_map(|c| [str_at(c, "/path"), str_at(c, "/kind/move_path")])
            .flatten()
            .map(|p| self.cwd.join(p).display().to_string())
            .collect();
        for (n, path) in paths.iter().enumerate() {
            let id = format!("{id}/{n}");
            self.tool_use(&id, "Edit", json!({"file_path": path})).await?;
            if done {
                let failed = matches!(status, "failed" | "declined");
                self.link.emit(Event::ToolResult { id, is_error: failed, content: status.into() }).await?;
            }
        }
        if !done {
            self.changes.insert(id.to_string(), paths);
            return Ok(());
        }
        self.changes.remove(id);
        if status == "declined" {
            self.turn.denied.push("Edit".into());
        }
        Ok(())
    }

    /// Tell of a tool's use the first time its item shows up.
    async fn tool_use(&mut self, id: &str, name: &str, input: Value) -> Result<(), AgentError> {
        if !self.turn.told.insert(id.to_string()) {
            return Ok(());
        }
        self.link.emit(Event::ToolUse { id: id.to_string(), name: name.to_string(), input }).await
    }

    async fn windows(&mut self, limits: &Value) -> Result<(), AgentError> {
        if !self.plan.update(limits) {
            return Ok(());
        }
        self.link.emit(Event::Windows(self.plan.windows())).await
    }

    /// A turn that failed with `error`, or never started for it.
    async fn failed(&mut self, error: &Value) -> Result<(), AgentError> {
        let message = str_at(error, "/message").unwrap_or("Codex failed").to_string();
        let info = error.get("codexErrorInfo").or_else(|| error.pointer("/data/codexErrorInfo"));
        let trouble = match info.and_then(Value::as_str) {
            Some("unauthorized") => Some(Trouble::SignedOut),
            Some(
                "usageLimitExceeded"
                | "apiKeySpendLimitExceeded"
                | "projectSpendLimitExceeded"
                | "organizationSpendLimitExceeded",
            ) => Some(Trouble::OutOfUsage(UsageLimit { resets_at: self.plan.back(), message: message.clone() })),
            _ => None,
        };
        self.end(true, Some(message), trouble).await
    }

    async fn end(
        &mut self,
        is_error: bool,
        result: Option<String>,
        trouble: Option<Trouble>,
    ) -> Result<(), AgentError> {
        self.turns.set_now(None);
        let turn = std::mem::take(&mut self.turn);
        let formed = self.turns.form.is_some() && !is_error;
        self.link
            .emit(Event::TurnEnded(TurnOutcome {
                native_id: self.link.native_id(),
                is_error,
                structured: result.as_deref().filter(|_| formed).and_then(schema::read),
                result,
                denied_tools: turn.denied,
                trouble,
                usage: self.usage.take(&self.model),
            }))
            .await
    }
}

/// What an approval of a command or a change is answered with.
fn decision(allowed: bool) -> Value {
    json!({"decision": if allowed { "accept" } else { "decline" }})
}

/// What a server's question is answered with.
fn action(allowed: bool) -> Value {
    json!({"action": if allowed { "accept" } else { "decline" }})
}

/// No, to a request this can't put to anyone.
fn reply_no(method: &str, reply: impl FnOnce(Value) -> String, id: &Value) -> String {
    match method {
        "item/commandExecution/requestApproval" | "item/fileChange/requestApproval" => reply(decision(false)),
        "mcpServer/elicitation/request" => reply(action(false)),
        "item/permissions/requestApproval" => reply(json!({"permissions": {}, "scope": "turn"})),
        _ => {
            json!({"id": id, "error": {"code": -32601, "message": format!("Pico doesn't answer {method}")}}).to_string()
        }
    }
}

/// The tool of the person's own servers (or connected apps) that Codex asks to use, its input and
/// what it's for. `None` for any other question from a server.
fn server_tool(params: &Value) -> Option<(String, Value, Option<String>)> {
    let meta = params.get("_meta")?;
    if str_at(meta, "/codex_approval_kind") != Some("mcp_tool_call") {
        return None;
    }
    let name = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);
    let server = name(meta, "connector_name").or_else(|| name(params, "serverName"))?;
    let tool = format!("mcp__{server}__{}", name(meta, "tool_name")?);
    let input = meta.get("tool_params").cloned().unwrap_or_else(|| json!({}));
    Some((tool, input, name(params, "message")))
}

/// A command as it was meant: Codex runs each through a shell (`/bin/zsh -lc 'cargo test'`).
/// Anything not exactly that is left whole.
fn plain(command: &str) -> String {
    let words = shlex::split(command).unwrap_or_default();
    match words.as_slice() {
        [shell, flag, script]
            if ["zsh", "bash", "sh"].iter().any(|s| Path::new(shell).file_name().is_some_and(|name| name == *s))
                && ["-lc", "-c"].contains(&flag.as_str()) =>
        {
            script.clone()
        }
        _ => command.to_string(),
    }
}

/// The text of what a server's tool gave (`[{"type": "text", "text": …}]`).
fn blocks(content: Option<&Value>) -> String {
    let items = content.and_then(Value::as_array).into_iter().flatten();
    items.filter_map(|b| str_at(b, "/text")).collect::<Vec<_>>().join("\n")
}

/// Tokens used, told as each thread's running total: the session's own, and any agent's it starts.
#[derive(Default)]
struct Usage {
    threads: BTreeMap<String, Thread>,
}

struct Thread {
    now: ModelTokens,
    /// What was used when the turn began.
    before: ModelTokens,
}

impl Usage {
    fn update(&mut self, thread: &str, usage: &Value, running: bool) {
        let tokens = |key: &str| usage.get(key).map(breakdown).unwrap_or_default();
        let now = tokens("total");
        let known = self.threads.entry(thread.to_string()).or_insert_with(|| Thread {
            // A thread carried on has used tokens before this session: its first total holds them.
            before: if running { now.since(&tokens("last")) } else { now.clone() },
            now: ModelTokens::default(),
        });
        known.now = now;
    }

    /// What's been used since the last time this was asked, as `model`'s.
    fn take(&mut self, model: &str) -> Option<TurnUsage> {
        let mut used = ModelTokens::of(model);
        for thread in self.threads.values_mut() {
            used.add(&thread.now.since(&thread.before));
            thread.before = thread.now.clone();
        }
        (!used.is_empty()).then(|| TurnUsage { models: vec![used], ..TurnUsage::default() })
    }
}

/// A `TokenUsageBreakdown`: OpenAI counts what was cached in the input, and reasoning in the
/// output. Codex says nothing of what it costs.
fn breakdown(usage: &Value) -> ModelTokens {
    let n = |key: &str| usage.get(key).and_then(Value::as_u64).unwrap_or(0);
    let (read, write) = (n("cachedInputTokens"), n("cacheWriteInputTokens"));
    ModelTokens {
        input: n("inputTokens").saturating_sub(read + write),
        output: n("outputTokens"),
        cache_read: read,
        cache_write: write,
        reasoning: n("reasoningOutputTokens"),
        ..ModelTokens::default()
    }
}

/// Where the account's plan stands. An update says only what changed.
#[derive(Default)]
struct Plan {
    /// Which limit is the plan's own: others are for one model or another.
    id: Option<String>,
    primary: Option<Window>,
    secondary: Option<Window>,
}

impl Plan {
    /// Take in a `RateLimitSnapshot`: whether it said anything of the plan's windows.
    fn update(&mut self, limits: &Value) -> bool {
        let of = str_at(limits, "/limitId");
        if self.id.is_some() && of.is_some() && of != self.id.as_deref() {
            return false;
        }
        let read = |key: &str| limits.get(key).and_then(window);
        let (primary, secondary) = (read("primary"), read("secondary"));
        let said = primary.is_some() || secondary.is_some();
        self.primary = primary.or(self.primary);
        self.secondary = secondary.or(self.secondary);
        said
    }

    fn windows(&self) -> Vec<Window> {
        let mut all: Vec<Window> = self.primary.into_iter().chain(self.secondary).collect();
        all.sort_by_key(|w| w.minutes);
        all
    }

    /// When there's usage again: once the last of the windows that are all used starts over.
    fn back(&self) -> Option<u64> {
        self.windows().iter().filter(|w| w.used >= 100).filter_map(|w| w.resets_at).max()
    }
}

/// The windows of a `RateLimitSnapshot`.
pub(super) fn windows(limits: &Value) -> Vec<Window> {
    let mut plan = Plan::default();
    plan.update(limits);
    plan.windows()
}

fn window(w: &Value) -> Option<Window> {
    let minutes = w.get("windowDurationMins")?.as_u64().and_then(|m| u32::try_from(m).ok())?;
    Some(Window::new(minutes, w.get("usedPercent")?.as_f64()?, w.get("resetsAt").and_then(Value::as_u64)))
}
