//! What Claude Code writes, as events.

use crate::link::{Link, str_at};
use crate::process::Reads;
use crate::{AgentError, Event, ModelTokens, PermissionDecision, Trouble, TurnOutcome, TurnUsage, UsageLimit, Window};
use claude_codes::io::{AssistantErrorKind, AssistantMessage, ContentBlock, ToolResultContent};
use claude_codes::{ClaudeInput, ClaudeOutput, ControlRequestPayload, ControlResponse, PermissionResult};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The Claude Code version the typed protocol model (`claude-codes`) was tested against. Kept in
/// step with `claude-codes` by `tests/claude_contract.rs`; bump both together.
pub const TESTED_VERSION: &str = "2.1.334";

/// The JSON line that sends `text` as the next user turn.
pub(super) fn user_line(text: &str) -> String {
    to_line(&ClaudeInput::user_message_without_session(text))
}

pub(super) fn to_line(input: &ClaudeInput) -> String {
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

fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

pub(super) struct Reader {
    link: Link,
    /// The turn's request was refused for usage, with when it resets (`rate_limit_event`).
    rejected: Option<Option<u64>>,
    /// The turn's request was refused for who's signed in.
    signed_out: bool,
    /// The process's running totals per model (`modelUsage`), to tell one turn's use from them
    /// when Claude Code doesn't say it on its own.
    totals: BTreeMap<String, ModelTokens>,
    /// What each of the turn's messages used, by its id: a message comes in several lines, each
    /// with all it used so far.
    messages: BTreeMap<String, ModelTokens>,
}

impl Reads for Reader {
    async fn line(&mut self, line: &str) -> Result<(), AgentError> {
        self.handle_line(line).await
    }

    fn unfinished(&mut self) -> Option<TurnUsage> {
        let mut models: BTreeMap<String, ModelTokens> = BTreeMap::new();
        for m in std::mem::take(&mut self.messages).into_values() {
            models.entry(m.model.clone()).or_insert_with(|| ModelTokens::of(&m.model)).add(&m);
        }
        (!models.is_empty()).then(|| TurnUsage { models: models.into_values().collect(), ..TurnUsage::default() })
    }
}

impl Reader {
    pub fn new(link: Link) -> Reader {
        Reader { link, rejected: None, signed_out: false, totals: BTreeMap::new(), messages: BTreeMap::new() }
    }

    /// Turn one stdout line into events: through the typed model when it can read the line,
    /// otherwise through the tolerant reader (and report the drift). `Err` when nobody reads the
    /// events any more.
    async fn handle_line(&mut self, line: &str) -> Result<(), AgentError> {
        let typed_error = match serde_json::from_str::<ClaudeOutput>(line) {
            Ok(output) => match self.typed(output).await? {
                Handled::Yes => return Ok(()),
                Handled::No(reason) => reason,
            },
            Err(e) => e.to_string(),
        };
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            self.link.drift("(not json)", typed_error).await?;
            return self.link.emit(Event::Raw(Value::String(line.to_string()))).await;
        };
        let message_type = v.get("type").and_then(Value::as_str).unwrap_or("(no type)").to_string();
        self.link.drift(&message_type, typed_error).await?;
        self.untyped(v).await
    }

    /// The typed path. `Handled::No` sends the line to the tolerant reader instead.
    async fn typed(&mut self, output: ClaudeOutput) -> Result<Handled, AgentError> {
        match output {
            ClaudeOutput::System(sys) if sys.is_init() => {
                let Some(init) = sys.as_init() else {
                    return Ok(Handled::No("system init didn't match the typed InitMessage".into()));
                };
                let text = |key: &str| sys.data.get(key).and_then(Value::as_str).map(str::to_string);
                let version = text("claude_code_version");
                self.link.set_native_id(&init.session_id);
                self.link
                    .emit(Event::Started {
                        native_id: init.session_id,
                        model: init.model,
                        effort: text("effort"),
                        agent_version: version.clone(),
                    })
                    .await?;
                self.link.set_version(version).await?;
            }
            ClaudeOutput::Assistant(msg) => {
                self.said(&msg);
                for block in msg.message.content {
                    match block {
                        ContentBlock::Text(t) => self.link.emit(Event::Text(t.text)).await?,
                        ContentBlock::ToolUse(u) => {
                            self.link.emit(Event::ToolUse { id: u.id, name: u.name, input: u.input }).await?;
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
                        self.link.emit(Event::ToolResult { id: r.tool_use_id, is_error, content }).await?;
                    }
                }
            }
            ClaudeOutput::Result(r) => {
                let usage = serde_json::to_value(&r).ok().and_then(|v| self.turn_usage(&v));
                let native_id = non_empty(r.session_id);
                if let Some(id) = &native_id {
                    self.link.set_native_id(id);
                }
                let trouble = self.trouble(r.is_error, r.result.as_deref());
                self.link
                    .emit(Event::TurnEnded(TurnOutcome {
                        native_id,
                        is_error: r.is_error,
                        result: r.result,
                        structured: r.structured_output.filter(|s| !s.is_null()),
                        denied_tools: r.permission_denials.into_iter().map(|d| d.tool_name).collect(),
                        trouble,
                        usage,
                    }))
                    .await?;
            }
            ClaudeOutput::RateLimitEvent(e) => {
                self.limits(&serde_json::to_value(&e.rate_limit_info).unwrap_or(Value::Null)).await?;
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
                    let _ = self.link.stdin.send(unsupported_control_line(&req.request_id, &subtype)).await;
                }
            },
            // Typed, but nothing Pico acts on (rate limits, stream events, progress, ...).
            other => {
                let raw = serde_json::to_value(&other).unwrap_or(Value::Null);
                self.link.emit(Event::Raw(raw)).await?;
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
        let (id, asked) = (request_id.clone(), input.clone());
        let answer = move |decision| permission_line(&id, asked, decision);
        self.link.ask(&request_id, tool, input, description, answer).await
    }

    /// What one of the turn's messages says beside its text.
    fn said(&mut self, message: &AssistantMessage) {
        self.signed_out |= message.error == Some(AssistantErrorKind::AuthenticationFailed);
        if let Some(u) = &message.message.usage {
            let used = ModelTokens {
                input: u.input_tokens.into(),
                output: u.output_tokens.into(),
                cache_read: u.cache_read_input_tokens.into(),
                cache_write: u.cache_creation_input_tokens.into(),
                ..ModelTokens::of(&message.message.model)
            };
            self.messages.insert(message.message.id.clone(), used);
        }
    }

    /// Where the account's plan stands (`rate_limit_info`), and whether it refused the turn.
    async fn limits(&mut self, info: &Value) -> Result<(), AgentError> {
        if str_at(info, "/status") == Some("rejected") {
            self.rejected = Some(info.get("resetsAt").and_then(Value::as_u64));
        }
        let windows = windows(info);
        if windows.is_empty() { Ok(()) } else { self.link.emit(Event::Windows(windows)).await }
    }

    /// What the turn that just ended used: Claude Code's per-model usage since its last result
    /// (2.1.309+), else the change in the process's running totals (`modelUsage`).
    fn turn_usage(&mut self, result: &Value) -> Option<TurnUsage> {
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
        self.messages.clear();
        let since_last = result.get("model_usage_since_last_result").and_then(read);
        let running = result.get("modelUsage").and_then(read);
        let models = match (since_last, &running) {
            (Some(turn), _) => turn,
            (None, Some(now)) => now
                .iter()
                .map(|m| m.since(self.totals.get(&m.model).unwrap_or(&ModelTokens::default())))
                .filter(|m| !m.is_empty())
                .collect(),
            (None, None) => return None,
        };
        if let Some(now) = running {
            self.totals = now.into_iter().map(|m| (m.model.clone(), m)).collect();
        }
        Some(TurnUsage {
            models,
            duration_ms: result.get("duration_ms").and_then(Value::as_u64),
            api_ms: result.get("duration_api_ms").and_then(Value::as_u64),
        })
    }

    /// What about the account stopped a turn that just failed: Claude refused the request (a
    /// `rate_limit_event`, an `authentication_failed`), or its result says so.
    fn trouble(&mut self, is_error: bool, result: Option<&str>) -> Option<Trouble> {
        let (rejected, signed_out) = (self.rejected.take(), std::mem::take(&mut self.signed_out));
        if !is_error {
            return None;
        }
        let said = result.and_then(UsageLimit::from_message);
        if rejected.is_none() && said.is_none() {
            return (signed_out || result.is_some_and(says_signed_out)).then_some(Trouble::SignedOut);
        }
        let message = said.as_ref().map(|s| s.message.clone()).or_else(|| result.map(str::to_string));
        Some(Trouble::OutOfUsage(UsageLimit {
            resets_at: rejected.flatten().or(said.and_then(|s| s.resets_at)),
            message: message.unwrap_or_else(|| "out of usage".into()),
        }))
    }

    /// The tolerant reader, for lines the typed model can't read: picks out only the fields
    /// Pico needs, by name, and passes everything else on as [`Event::Raw`].
    async fn untyped(&mut self, v: Value) -> Result<(), AgentError> {
        match v.get("type").and_then(Value::as_str).unwrap_or("") {
            "system" if str_at(&v, "/subtype") == Some("init") => {
                let id = str_at(&v, "/session_id").unwrap_or_default();
                self.link.set_native_id(id);
                let text = |pointer: &str| str_at(&v, pointer).map(str::to_string);
                let agent_version = text("/claude_code_version");
                self.link
                    .emit(Event::Started {
                        native_id: id.to_string(),
                        model: text("/model"),
                        effort: text("/effort"),
                        agent_version: agent_version.clone(),
                    })
                    .await?;
                self.link.set_version(agent_version).await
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
                    self.link.emit(event).await?;
                }
                Ok(())
            }
            "user" => {
                for block in v.pointer("/message/content").and_then(Value::as_array).into_iter().flatten() {
                    if block.get("type").and_then(Value::as_str) == Some("tool_result") {
                        self.link
                            .emit(Event::ToolResult {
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
                    self.link.set_native_id(id);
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
                let (trouble, usage) = (self.trouble(is_error, result.as_deref()), self.turn_usage(&v));
                self.link
                    .emit(Event::TurnEnded(TurnOutcome {
                        native_id: id,
                        is_error,
                        trouble,
                        usage,
                        result,
                        structured: v.get("structured_output").filter(|s| !s.is_null()).cloned(),
                        denied_tools,
                    }))
                    .await
            }
            "rate_limit_event" => {
                let info = v.get("rate_limit_info").cloned().unwrap_or(Value::Null);
                self.limits(&info).await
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
                let _ = self.link.stdin.send(unsupported_control_line(&request_id, subtype)).await;
                self.link.emit(Event::Raw(v)).await
            }
            _ => self.link.emit(Event::Raw(v)).await,
        }
    }
}

/// The account's windows in a `rate_limit_info`: each with its own numbers, or, from an older
/// Claude Code, the one that limits.
fn windows(info: &Value) -> Vec<Window> {
    let window = |name: &str, w: &Value| {
        let minutes = match name {
            "five_hour" => 5 * 60,
            "seven_day" => 7 * 24 * 60,
            _ => return None,
        };
        let used = match str_at(w, "/status") {
            Some("rejected") => 1.0,
            _ => w.get("utilization").and_then(Value::as_f64)?,
        };
        Some(Window::new(minutes, used * 100.0, w.get("resetsAt").and_then(Value::as_u64)))
    };
    let mut all: Vec<Window> = match info.get("unifiedWindows").and_then(Value::as_object) {
        Some(windows) => windows.iter().filter_map(|(name, w)| window(name, w)).collect(),
        None => str_at(info, "/rateLimitType").and_then(|name| window(name, info)).into_iter().collect(),
    };
    all.sort_by_key(|w| w.minutes);
    all
}

/// Claude Code's own words for nobody being signed in: "Not logged in · Please run /login".
fn says_signed_out(result: &str) -> bool {
    let said = result.to_lowercase();
    said.contains("/login") || said.contains("not logged in")
}

enum Handled {
    Yes,
    /// The typed model read the line but not in a way Pico can use; why.
    No(String),
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;
    use crate::{ProtocolDrift, link::NativeId};
    use tokio::sync::mpsc;

    fn reader() -> (Reader, mpsc::Receiver<Event>, mpsc::Receiver<String>) {
        let (events, events_rx) = mpsc::channel(1024);
        let (stdin, stdin_rx) = mpsc::channel(64);
        (Reader::new(Link::new(NativeId::default(), events, stdin, TESTED_VERSION)), events_rx, stdin_rx)
    }

    async fn events_of_lines(lines: &[&str]) -> Vec<Event> {
        let (mut r, mut rx, _stdin) = reader();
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
        assert!(outcome.usage.as_ref().and_then(TurnUsage::cost_usd).is_some());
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
        assert_eq!(d[0].tested_version, TESTED_VERSION);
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

    #[tokio::test]
    async fn an_empty_session_id_is_not_kept() {
        let (mut r, _rx, _stdin) = reader();
        r.handle_line(r#"{"type":"system","subtype":"init","session_id":""}"#).await.unwrap();
        assert_eq!(r.link.native_id(), None, "an empty id would later become --resume \"\"");
    }

    #[tokio::test]
    async fn unsupported_control_requests_are_refused_so_the_agent_never_hangs() {
        let (mut r, _rx, mut stdin) = reader();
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
        let (mut r, mut rx, mut stdin) = reader();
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
