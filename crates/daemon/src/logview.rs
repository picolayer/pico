//! One readable line per log entry, for `monism log` and `monism trace`. The JSON (`--json`) has
//! everything; these lines are for scanning.

use chrono::Local;
use monism_protocol::api::LogEntry;
use monism_protocol::one_line;
use serde_json::Value;

/// `09:14:03  #1234  t3  tool Bash $ cargo test`
pub fn line(e: &LogEntry) -> String {
    let at = e.at.with_timezone(&Local).format("%H:%M:%S");
    let task = e.task_id.map(|t| t.to_string()).unwrap_or_default();
    format!("{at}  #{:<5} {task:<4} {}", e.seq, summary(e))
}

pub fn summary(e: &LogEntry) -> String {
    let b = &e.body;
    match e.kind.as_str() {
        "signal" => format!(
            "signal {} {} from {}: {}",
            s(b, "/id"),
            s(b, "/priority"),
            s(b, "/sender"),
            clip(&s(b, "/summary"), 140)
        ),
        "decision_created" => format!(
            "card d{} ({}): {}  [{}]",
            s(b, "/id"),
            s(b, "/kind/type"),
            clip(&s(b, "/question"), 120),
            list(b, "/options")
        ),
        "decision_asked_again" => {
            format!("card d{} asked again: {}  [{}]", s(b, "/id"), clip(&s(b, "/question"), 120), list(b, "/options"))
        }
        "card_resolved" => format!("resolved c{}: {} ({})", s(b, "/card"), clip(&s(b, "/title"), 100), s(b, "/why")),
        "decision_answered" => format!(
            "answered d{}: {} (by {}, {})",
            s(b, "/id"),
            clip(&s(b, "/answer"), 80),
            s(b, "/answered_by"),
            s(b, "/scope")
        ),
        "lead_message" => format!("lead says: {}", clip(&s(b, "/text"), 160)),
        "card_shown" => format!(
            "card c{} ({} {}, by {}): {}",
            s(b, "/id"),
            s(b, "/priority"),
            s(b, "/tone"),
            s(b, "/by"),
            clip(&s(b, "/title"), 120)
        ),
        "card_dismissed" => format!("dismissed c{}: {}", s(b, "/card"), clip(&s(b, "/title"), 120)),
        "lead_actions_failed" => format!(
            "lead step on sig{} attempt {}: {} (replies held back: {})",
            s(b, "/signal"),
            s(b, "/attempt"),
            list(b, "/failures"),
            b["dropped_replies"].as_array().map_or(0, Vec::len)
        ),
        "lead_step" => lead_step(b),
        "lead_error" => {
            format!("lead step on sig{} failed after {} ms: {}", s(b, "/signal"), s(b, "/ms"), s(b, "/error"))
        }
        "refused_tool" => {
            format!("refused {} (asked by a {} signal sig{})", s(b, "/call/name"), s(b, "/source"), s(b, "/signal"))
        }
        "worker_event" => worker_event(&b["event"]),
        "protocol_drift" => format!(
            "protocol drift in {} ({} vs tested {}): {}",
            s(b, "/event/message_type"),
            s(b, "/event/agent_version"),
            s(b, "/event/tested_version"),
            clip(&s(b, "/event/reason"), 120)
        ),
        "error" => format!("error on sig{}: {}", s(b, "/signal"), s(b, "/error")),
        "kill_switch" => format!("stop all: {}", list(b, "/stopped")),
        "api" => format!(
            "{} {} → {} ({} ms, {})",
            s(b, "/method"),
            s(b, "/path"),
            s(b, "/status"),
            s(b, "/ms"),
            s(b, "/client")
        ),
        "stream_opened" => format!("{} connected", s(b, "/client")),
        "stream_closed" => format!("{} disconnected after {} s", s(b, "/client"), s(b, "/seconds")),
        "ui" => format!("you ({}): {} {}", s(b, "/client"), s(b, "/event"), compact(&b["detail"], 120)),
        other => format!("{other} {}", compact(b, 160)),
    }
}

fn lead_step(b: &Value) -> String {
    let calls: Vec<String> = b["calls"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| match c["name"].as_str() {
            Some("reply") => format!("reply \"{}\"", clip(&s(c, "/input/text"), 60)),
            Some("start_worker") => format!("start_worker \"{}\"", clip(&s(c, "/input/title"), 60)),
            Some(name) => name.to_string(),
            None => "?".into(),
        })
        .collect();
    let calls = if calls.is_empty() { "no action".to_string() } else { calls.join(", ") };
    let mut out = format!("lead step on sig{} ({}): {calls} · {} ms", s(b, "/signal"), s(b, "/trigger"), s(b, "/ms"));
    if let (Some(i), Some(o)) = (b.pointer("/usage/input_tokens"), b.pointer("/usage/output_tokens")) {
        out.push_str(&format!(" · {i} in / {o} out"));
    }
    out
}

fn worker_event(ev: &Value) -> String {
    match ev["type"].as_str().unwrap_or_default() {
        "started" => {
            format!("worker started (session {}, {} {})", s(ev, "/native_id"), s(ev, "/agent_version"), s(ev, "/model"))
                .replace(" -)", ")")
        }
        "activity" => match ev["kind"].as_str().unwrap_or_default() {
            "text" => format!("worker: {}", clip(&s(ev, "/text"), 160)),
            "tool_use" => format!("tool {} {}", s(ev, "/name"), tool_input(&ev["input"])),
            "tool_result" => {
                let outcome = if ev["is_error"].as_bool() == Some(true) { "error" } else { "ok" };
                format!("  ⎿ {outcome}: {}", clip(&s(ev, "/content"), 140))
            }
            _ => format!("worker {}", s(ev, "/message_type")),
        },
        "permission" => format!("asks to use {}: {}", s(ev, "/tool"), tool_input(&ev["input"])),
        "turn_ended" => {
            let r = &ev["structured"];
            let mut out = match r["status"].as_str() {
                Some(status) => format!("turn ended: {status}: {}", clip(&s(r, "/summary"), 120)),
                None if ev["is_error"].as_bool() == Some(true) => {
                    format!("turn failed: {}", clip(&s(ev, "/result"), 120))
                }
                None => format!("turn ended without a report: {}", clip(&s(ev, "/result"), 100)),
            };
            if let Some(cost) = ev["cost_usd"].as_f64() {
                out.push_str(&format!(" (${cost:.2})"));
            }
            out
        }
        "exited" => {
            let how = if ev["expected"].as_bool() == Some(true) { "stopped" } else { "exited unexpectedly" };
            let tail = s(ev, "/stderr_tail");
            let tail =
                if tail == "-" || tail.trim().is_empty() { String::new() } else { format!(": {}", clip(&tail, 120)) };
            format!("worker {how} (code {}){tail}", s(ev, "/code"))
        }
        other => format!("worker {other} {}", compact(ev, 120)),
    }
}

/// A tool call's input in a few words: the command for Bash, the path for file tools.
fn tool_input(input: &Value) -> String {
    if let Some(cmd) = input["command"].as_str() {
        return format!("$ {}", clip(cmd, 120));
    }
    for key in ["file_path", "path", "notebook_path", "url", "pattern"] {
        if let Some(v) = input[key].as_str() {
            return clip(v, 120);
        }
    }
    compact(input, 120)
}

/// The value at `pointer` as text: strings bare, `-` when missing.
fn s(v: &Value, pointer: &str) -> String {
    match v.pointer(pointer) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => "-".into(),
        Some(other) => other.to_string(),
    }
}

fn list(v: &Value, pointer: &str) -> String {
    match v.pointer(pointer).and_then(Value::as_array) {
        Some(items) => items
            .iter()
            .map(|i| i.as_str().map_or_else(|| i.to_string(), str::to_string))
            .collect::<Vec<_>>()
            .join(" | "),
        None => "-".into(),
    }
}

fn compact(v: &Value, max: usize) -> String {
    if v.is_null() { String::new() } else { clip(&v.to_string(), max) }
}

fn clip(text: &str, max: usize) -> String {
    one_line(text, max)
}

#[cfg(test)]
mod tests {
    use super::summary;
    use monism_protocol::api::LogEntry;
    use serde_json::{Value, json};

    fn entry(kind: &str, body: Value) -> LogEntry {
        LogEntry { seq: 1, at: chrono::Utc::now(), kind: kind.into(), task_id: None, body }
    }

    fn worker(event: &Value) -> String {
        summary(&entry("worker_event", json!({"task": 3, "event": event})))
    }

    #[test]
    fn worker_events_read_like_a_transcript() {
        assert_eq!(
            worker(&json!({"type": "activity", "kind": "text", "text": "Reading\nthe test"})),
            "worker: Reading the test"
        );
        assert_eq!(
            worker(
                &json!({"type": "activity", "kind": "tool_use", "name": "Bash", "input": {"command": "cargo test"}})
            ),
            "tool Bash $ cargo test"
        );
        assert_eq!(
            worker(
                &json!({"type": "activity", "kind": "tool_use", "name": "Edit", "input": {"file_path": "/a/b.rs", "old_string": "x"}})
            ),
            "tool Edit /a/b.rs"
        );
        assert_eq!(
            worker(&json!({"type": "activity", "kind": "tool_result", "is_error": true, "content": "1 failed"})),
            "  ⎿ error: 1 failed"
        );
        assert_eq!(
            worker(
                &json!({"type": "turn_ended", "structured": {"status": "done", "summary": "Fixed"}, "cost_usd": 0.042})
            ),
            "turn ended: done: Fixed ($0.04)"
        );
        assert_eq!(
            worker(&json!({"type": "exited", "code": 1, "expected": false, "stderr_tail": "panic: boom"})),
            "worker exited unexpectedly (code 1): panic: boom"
        );
    }

    #[test]
    fn lead_steps_show_their_actions_time_and_tokens() {
        let step = json!({
            "signal": 12, "trigger": "message", "ms": 1234,
            "calls": [{"name": "reply", "input": {"text": "On it."}}, {"name": "start_worker", "input": {"title": "Fix test"}}],
            "usage": {"input_tokens": 3100, "output_tokens": 210}
        });
        assert_eq!(
            summary(&entry("lead_step", step)),
            "lead step on sig12 (message): reply \"On it.\", start_worker \"Fix test\" · 1234 ms · 3100 in / 210 out"
        );
    }

    #[test]
    fn cards_answers_and_what_you_did() {
        let card = json!({"id": 3, "kind": {"type": "permission"}, "question": "Allow Bash: rm -rf target?", "options": ["allow", "deny"]});
        assert_eq!(
            summary(&entry("decision_created", card)),
            "card d3 (permission): Allow Bash: rm -rf target?  [allow | deny]"
        );
        let answered = json!({"id": 3, "answer": "allow", "answered_by": "me", "scope": "once"});
        assert_eq!(summary(&entry("decision_answered", answered)), "answered d3: allow (by me, once)");
        let ui = json!({"client": "desktop", "event": "answered", "detail": {"decision": 3, "via": "key"}});
        assert_eq!(summary(&entry("ui", ui)), r#"you (desktop): answered {"decision":3,"via":"key"}"#);
    }

    #[test]
    fn unknown_kinds_still_print() {
        assert_eq!(summary(&entry("something_new", json!({"a": 1}))), r#"something_new {"a":1}"#);
    }
}
