//! A stand-in for the `claude` CLI that replays a recorded stream-json transcript. Used by this
//! crate's tests (and useful for yours) to exercise process handling without a model.
//!
//! Transcript format, one entry per line:
//!   `<< {json}`  write this line to stdout
//!   `>> {json}`  read one line from stdin; its `type` must match (and `request_id`, for
//!                control responses), otherwise exit with code 3
//!   `!! exit N`  exit with code N
//!
//! Environment:
//!   `FAKE_CLAUDE_TRANSCRIPT`  path of the transcript (required)
//!   `FAKE_CLAUDE_ARGS_OUT`    if set, the arguments received are written there as JSON
//!   `FAKE_CLAUDE_STDIN_OUT`   if set, every stdin line received is appended there
//!   `FAKE_CLAUDE_ENV_OUT`     if set, the names of all environment variables are written there
//!
//! When the transcript is exhausted it waits for stdin to close, like the real CLI between turns.

#![allow(clippy::unwrap_used, reason = "a test double should fail loudly")]

use std::io::{BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(path) = std::env::var("FAKE_CLAUDE_ARGS_OUT") {
        std::fs::write(path, serde_json::to_string(&args).unwrap()).unwrap();
    }
    if let Ok(path) = std::env::var("FAKE_CLAUDE_ENV_OUT") {
        let names: Vec<String> = std::env::vars().map(|(k, _)| k).collect();
        std::fs::write(path, serde_json::to_string(&names).unwrap()).unwrap();
    }
    let path = std::env::var("FAKE_CLAUDE_TRANSCRIPT").expect("FAKE_CLAUDE_TRANSCRIPT is required");
    let transcript = std::fs::read_to_string(&path).expect("transcript readable");
    let stdin_log = std::env::var("FAKE_CLAUDE_STDIN_OUT").ok();
    let stdin = std::io::stdin();
    let mut input = stdin.lock().lines();
    let mut out = std::io::stdout().lock();

    let mut read_line = |expect: Option<&serde_json::Value>| -> Option<String> {
        let line = input.next()?.ok()?;
        if let Some(p) = &stdin_log {
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
            writeln!(f, "{line}").unwrap();
        }
        if let Some(expect) = expect {
            let got: serde_json::Value = serde_json::from_str(&line).unwrap_or(serde_json::Value::Null);
            let same_type = got.get("type") == expect.get("type");
            let same_request = match expect.get("type").and_then(|t| t.as_str()) {
                Some("control_response") => {
                    got.pointer("/response/request_id") == expect.pointer("/response/request_id")
                }
                _ => true,
            };
            if !same_type || !same_request {
                eprintln!("fake-claude: expected {expect}\n             got {got}");
                std::process::exit(3);
            }
        }
        Some(line)
    };

    for entry in transcript.lines() {
        if let Some(json) = entry.strip_prefix("<< ") {
            writeln!(out, "{json}").unwrap();
            out.flush().unwrap();
        } else if let Some(json) = entry.strip_prefix(">> ") {
            let expect: serde_json::Value = serde_json::from_str(json).expect("transcript >> lines are JSON");
            if read_line(Some(&expect)).is_none() {
                return; // stdin closed early: the session was stopped
            }
        } else if let Some(code) = entry.strip_prefix("!! exit ") {
            std::process::exit(code.trim().parse().unwrap_or(1));
        }
    }
    while read_line(None).is_some() {}
}
