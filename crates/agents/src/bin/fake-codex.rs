//! A stand-in for the `codex` CLI that replays a recorded `codex exec --json` transcript. Used by
//! this crate's tests (and useful for yours) to exercise process handling without a model. Like
//! `codex exec`, each run is one turn: it prints its transcript and exits.
//!
//! Transcript format, one entry per line:
//!   `<< {json}`  write this line to stdout
//!   `!! exit N`  exit with code N
//!   `!! hang`    wait until killed (a turn that never ends)
//!
//! Environment:
//!   `FAKE_CODEX_TRANSCRIPT`         transcript for a new thread (required)
//!   `FAKE_CODEX_RESUME_TRANSCRIPT`  transcript when the arguments say `resume` (default: the above)
//!   `FAKE_CODEX_ARGS_OUT`    if set, each run appends its arguments there, one JSON array per line
//!   `FAKE_CODEX_PROMPT_OUT`  if set, each run appends its prompt there, one JSON string per line
//!   `FAKE_CODEX_ENV_OUT`     if set, the names of all environment variables are written there
//!
//! The prompt is the last argument; `-` means read it from stdin, as the real CLI does.

use std::io::{Read, Write};

fn append_line(path: &str, value: &serde_json::Value) {
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    writeln!(f, "{value}").unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(path) = std::env::var("FAKE_CODEX_ARGS_OUT") {
        append_line(&path, &serde_json::json!(args));
    }
    if let Ok(path) = std::env::var("FAKE_CODEX_ENV_OUT") {
        let names: Vec<String> = std::env::vars().map(|(k, _)| k).collect();
        std::fs::write(path, serde_json::to_string(&names).unwrap()).unwrap();
    }
    let prompt = match args.last().map(String::as_str) {
        Some("-") => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).unwrap();
            text
        }
        Some(arg) => arg.to_string(),
        None => String::new(),
    };
    if let Ok(path) = std::env::var("FAKE_CODEX_PROMPT_OUT") {
        append_line(&path, &serde_json::json!(prompt));
    }

    let first = std::env::var("FAKE_CODEX_TRANSCRIPT").expect("FAKE_CODEX_TRANSCRIPT is required");
    let path = match std::env::var("FAKE_CODEX_RESUME_TRANSCRIPT") {
        Ok(resume) if args.iter().any(|a| a == "resume") => resume,
        _ => first,
    };
    let transcript = std::fs::read_to_string(&path).expect("transcript readable");
    let mut out = std::io::stdout().lock();
    for entry in transcript.lines() {
        if let Some(json) = entry.strip_prefix("<< ") {
            writeln!(out, "{json}").unwrap();
            out.flush().unwrap();
        } else if let Some(code) = entry.strip_prefix("!! exit ") {
            std::process::exit(code.trim().parse().unwrap_or(1));
        } else if entry.trim() == "!! hang" {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        }
    }
}
