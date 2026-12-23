//! A stand-in for an agent's program (`claude`, `codex app-server`) that replays a transcript of
//! what it reads and writes, a JSON message a line. Used by this crate's tests (and useful for
//! yours) to exercise process handling without a model.
//!
//! Transcript format, one entry per line:
//!   `<< {json}`  write this line to stdout
//!   `>> {json}`  read one line from stdin; what this says of its [`SAME`] must match, otherwise
//!                exit with code 3
//!   `!! exit N`  exit with code N
//!
//! Environment:
//!   `FAKE_AGENT_TRANSCRIPT`  path of the transcript (required)
//!   `FAKE_AGENT_ARGS_OUT`    if set, the arguments received are written there as JSON
//!   `FAKE_AGENT_STDIN_OUT`   if set, every stdin line received is appended there
//!   `FAKE_AGENT_ENV_OUT`     if set, the names of all environment variables are written there
//!
//! When the transcript is exhausted it waits for stdin to close, like the real ones between turns.

#![allow(clippy::unwrap_used, reason = "a test double should fail loudly")]

use std::io::{BufRead, Write};

/// What says which message one is.
const SAME: [&str; 4] = ["/type", "/method", "/id", "/response/request_id"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(path) = std::env::var("FAKE_AGENT_ARGS_OUT") {
        std::fs::write(path, serde_json::to_string(&args).unwrap()).unwrap();
    }
    if let Ok(path) = std::env::var("FAKE_AGENT_ENV_OUT") {
        let names: Vec<String> = std::env::vars().map(|(k, _)| k).collect();
        std::fs::write(path, serde_json::to_string(&names).unwrap()).unwrap();
    }
    let path = std::env::var("FAKE_AGENT_TRANSCRIPT").expect("FAKE_AGENT_TRANSCRIPT is required");
    let transcript = std::fs::read_to_string(&path).expect("transcript readable");
    let stdin_log = std::env::var("FAKE_AGENT_STDIN_OUT").ok();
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
            if SAME.iter().any(|at| expect.pointer(at).is_some() && expect.pointer(at) != got.pointer(at)) {
                eprintln!("fake-agent: expected {expect}\n            got {got}");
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
