//! An agent's stand-in for a test: `fake-agent` replaying a transcript, and what it was given.

#![allow(clippy::unwrap_used, reason = "tests should fail loudly")]
#![allow(dead_code, reason = "each test file uses its part")]

use pico_agents::{Event, Events, StartOptions, TurnOutcome};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

pub struct Fake {
    pub dir: tempfile::TempDir,
    /// Where its transcripts are, in `tests/fixtures`.
    fixtures: &'static str,
}

impl Fake {
    pub fn new(fixtures: &'static str) -> Fake {
        Fake { dir: tempfile::tempdir().unwrap(), fixtures }
    }

    pub fn program() -> PathBuf {
        PathBuf::from(env!("CARGO_BIN_EXE_fake-agent"))
    }

    /// Options pointing the fake at `fixture` and at this test's own log files, through the
    /// environment the backend passes to the process.
    pub fn opts(&self, fixture: &str, prompt: &str) -> StartOptions {
        let mut o = StartOptions::new(self.dir.path(), prompt);
        o.output_schema = Some(json!({"type": "object"}));
        o.env = self.env(fixture);
        o
    }

    pub fn env(&self, fixture: &str) -> Vec<(String, String)> {
        vec![
            ("FAKE_AGENT_TRANSCRIPT".into(), self.fixture(fixture).display().to_string()),
            ("FAKE_AGENT_ARGS_OUT".into(), self.path("args.json")),
            ("FAKE_AGENT_STDIN_OUT".into(), self.path("stdin.jsonl")),
            ("FAKE_AGENT_ENV_OUT".into(), self.path("env.json")),
        ]
    }

    pub fn fixture(&self, name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(self.fixtures).join(name)
    }

    /// A transcript of this test's own, to replay: where it is.
    pub fn write(&self, name: &str, transcript: &str) -> String {
        let path = self.path(name);
        std::fs::write(&path, transcript).unwrap();
        path
    }

    fn path(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }

    pub fn args(&self) -> Vec<String> {
        self.strings("args.json")
    }

    /// The names of the environment variables it had.
    pub fn variables(&self) -> Vec<String> {
        self.strings("env.json")
    }

    fn strings(&self, name: &str) -> Vec<String> {
        serde_json::from_str(&std::fs::read_to_string(self.path(name)).unwrap()).unwrap()
    }

    pub fn stdin_lines(&self) -> Vec<Value> {
        std::fs::read_to_string(self.path("stdin.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

pub async fn next(events: &mut Events) -> Event {
    tokio::time::timeout(Duration::from_secs(10), events.recv()).await.expect("event within 10s").expect("channel open")
}

/// Read events until the turn ends, answering permission requests.
pub async fn until_turn_end(events: &mut Events, allow: bool) -> (Vec<String>, TurnOutcome) {
    let mut seen = Vec::new();
    loop {
        match next(events).await {
            Event::TurnEnded(o) => return (seen, o),
            Event::Permission(req) => {
                seen.push(format!("permission:{}", req.tool));
                if allow { req.allow().unwrap() } else { req.deny("not now").unwrap() }
            }
            Event::Exited { code, stderr_tail, .. } => panic!("exited early ({code:?}): {stderr_tail}"),
            Event::Started { .. } => seen.push("started".into()),
            _ => {}
        }
    }
}

pub async fn until_exited(events: &mut Events) {
    while !matches!(next(events).await, Event::Exited { .. }) {}
}
