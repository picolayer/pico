//! The Claude backend end to end, against `fake-claude` replaying transcripts recorded from the
//! real CLI (2.1.334). Covers process spawning, stdin/stdout plumbing, permission answers,
//! multi-turn prompts, arguments, environment and stopping.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_agents::claude::ClaudeBackend;
use pico_agents::{AgentError, Backend, Event, Events, StartOptions, TurnOutcome};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

struct Fake {
    dir: tempfile::TempDir,
    backend: ClaudeBackend,
}

impl Fake {
    fn new() -> Fake {
        let backend = ClaudeBackend { program: PathBuf::from(env!("CARGO_BIN_EXE_fake-claude")), ..Default::default() };
        Fake { dir: tempfile::tempdir().unwrap(), backend }
    }

    /// Options pointing the fake at `fixture` and at this test's own log files, through the
    /// environment the backend passes to the process.
    fn opts(&self, fixture: &str, prompt: &str) -> StartOptions {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/claude").join(fixture);
        let mut o = StartOptions::new(self.dir.path(), prompt);
        o.output_schema = Some(json!({"type": "object"}));
        o.env = vec![
            ("FAKE_CLAUDE_TRANSCRIPT".into(), fixture.display().to_string()),
            ("FAKE_CLAUDE_ARGS_OUT".into(), self.path("args.json")),
            ("FAKE_CLAUDE_STDIN_OUT".into(), self.path("stdin.jsonl")),
            ("FAKE_CLAUDE_ENV_OUT".into(), self.path("env.json")),
        ];
        o
    }

    fn path(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }

    fn json_file(&self, name: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.path(name)).unwrap()).unwrap()
    }

    fn stdin_lines(&self) -> Vec<Value> {
        std::fs::read_to_string(self.path("stdin.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
}

/// The session id in a recording's init line (so re-recording doesn't break tests).
fn recorded_session_id(fixture: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/claude").join(fixture);
    let text = std::fs::read_to_string(path).unwrap();
    let init: Value = serde_json::from_str(text.lines().find_map(|l| l.strip_prefix("<< ")).unwrap()).unwrap();
    init["session_id"].as_str().unwrap().to_string()
}

async fn next(events: &mut Events) -> Event {
    tokio::time::timeout(Duration::from_secs(10), events.recv()).await.expect("event within 10s").expect("channel open")
}

/// Read events until the turn ends, answering permission requests.
async fn until_turn_end(events: &mut Events, allow: bool) -> (Vec<String>, TurnOutcome) {
    let mut seen = Vec::new();
    loop {
        match next(events).await {
            Event::TurnEnded(o) => return (seen, o),
            Event::Permission(req) => {
                seen.push(format!("permission:{}", req.tool));
                if allow { req.allow().unwrap() } else { req.deny("not now").unwrap() }
            }
            Event::Exited { code, stderr_tail } => panic!("exited early ({code:?}): {stderr_tail}"),
            Event::Started { .. } => seen.push("started".into()),
            _ => {}
        }
    }
}

async fn until_exited(events: &mut Events) {
    loop {
        if let Event::Exited { .. } = next(events).await {
            return;
        }
    }
}

#[tokio::test]
async fn a_turn_ends_with_the_structured_report() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("report.jsonl", "Report done")).await.unwrap();
    let (seen, outcome) = until_turn_end(&mut events, true).await;
    assert_eq!(seen, vec!["started"]);
    assert_eq!(outcome.structured, Some(json!({"status": "done", "summary": "hello from probe"})));
    assert_eq!(session.native_id(), Some(recorded_session_id("report.jsonl")));
    session.stop().await;
    until_exited(&mut events).await;
}

/// Each turn's tokens per model: (input, output, cache read, cache write), and its cost.
fn spent(o: &TurnOutcome) -> Vec<(String, u64, u64, u64, u64, f64)> {
    o.usage
        .as_ref()
        .expect("usage reported")
        .models
        .iter()
        .map(|m| {
            (m.model.clone(), m.input, m.output, m.cache_read, m.cache_write, (m.cost_usd.unwrap() * 1e8).round() / 1e8)
        })
        .collect()
}

#[tokio::test]
async fn a_turn_says_what_it_used_per_model() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("report.jsonl", "Report done")).await.unwrap();
    let (_, outcome) = until_turn_end(&mut events, true).await;
    assert_eq!(spent(&outcome), [("claude-haiku-5-5".into(), 2, 77, 0, 4460, 0.0009307)]);
    let usage = outcome.usage.unwrap();
    assert_eq!((usage.duration_ms, usage.api_ms), (Some(910), Some(646)));
    session.stop().await;
}

#[tokio::test]
async fn each_turn_counts_only_itself_with_an_older_claude_too() {
    for fixture in ["two-turns.jsonl", "two-turns-older-cli.jsonl"] {
        let fake = Fake::new();
        let (session, mut events) = fake.backend.start(fake.opts(fixture, "ask me")).await.unwrap();
        let (_, first) = until_turn_end(&mut events, true).await;
        session.prompt("Decision: spaces").await.unwrap();
        let (_, second) = until_turn_end(&mut events, true).await;
        assert_eq!(spent(&first), [("claude-haiku-5-5".into(), 2, 143, 0, 4507, 0.0009731)], "{fixture}");
        // Not the process's running total (4 in, 220 out, ...).
        assert_eq!(spent(&second), [("claude-haiku-5-5".into(), 2, 77, 4507, 211, 0.00012597)], "{fixture}");
        session.stop().await;
    }
}

#[tokio::test]
async fn a_turn_refused_for_usage_says_when_usage_comes_back() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("out-of-usage.jsonl", "Report done")).await.unwrap();
    let (_, outcome) = until_turn_end(&mut events, true).await;
    assert!(outcome.is_error);
    let limit = outcome.usage_limit.expect("out of usage");
    assert_eq!(limit.resets_at, Some(1_796_364_600), "from the rate_limit_event");
    assert_eq!(limit.message, "You've hit your 5-hour limit · resets 2:10am (America/New_York)");
    session.stop().await;
}

#[tokio::test]
async fn an_account_runs_with_its_own_claude_folder() {
    let mut fake = Fake::new();
    fake.backend.name = "claude-work".into();
    fake.backend.config_dir = Some(PathBuf::from("/Users/me/.claude-work"));
    assert_eq!(fake.backend.name(), "claude-work");
    let (session, mut events) = fake.backend.start(fake.opts("report.jsonl", "Report done")).await.unwrap();
    let _ = until_turn_end(&mut events, true).await;
    let env: Vec<String> = serde_json::from_value(fake.json_file("env.json")).unwrap();
    assert!(env.contains(&"CLAUDE_CONFIG_DIR".to_string()));
    session.stop().await;
}

#[test]
fn usage_limit_messages_are_recognised() {
    use pico_agents::UsageLimit;
    let old = UsageLimit::from_message("Claude AI usage limit reached|1767225600").unwrap();
    assert_eq!(old.resets_at, Some(1_767_225_600));
    assert_eq!(old.message, "Claude AI usage limit reached");
    assert!(UsageLimit::from_message("You've hit your weekly limit · resets Dec 7, 5pm").is_some());
    assert!(UsageLimit::from_message("You've hit your usage limit. Try again in 2 hours.").is_some());
    assert!(UsageLimit::from_message("Not logged in · Please run /login").is_none());
    assert!(UsageLimit::from_message("the test hit a timeout").is_none());
}

#[tokio::test]
async fn permission_requests_are_answered_on_the_same_connection() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("permission.jsonl", "touch a file")).await.unwrap();
    let (seen, outcome) = until_turn_end(&mut events, true).await;
    assert_eq!(seen, vec!["started", "permission:Bash"]);
    assert_eq!(outcome.structured.unwrap()["status"], "done");

    // The fake checked the request id; check what we actually wrote.
    let lines = fake.stdin_lines();
    let answer = lines.iter().find(|l| l["type"] == "control_response").expect("a control response");
    assert_eq!(answer["response"]["response"]["behavior"], "allow");
    assert_eq!(answer["response"]["response"]["updatedInput"]["command"], "touch pico-probe.txt");
    session.stop().await;
}

#[tokio::test]
async fn a_denied_permission_is_sent_as_deny() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("permission.jsonl", "touch a file")).await.unwrap();
    let _ = until_turn_end(&mut events, false).await;
    let lines = fake.stdin_lines();
    let answer = lines.iter().find(|l| l["type"] == "control_response").unwrap();
    assert_eq!(answer["response"]["response"]["behavior"], "deny");
    assert_eq!(answer["response"]["response"]["message"], "not now");
    session.stop().await;
}

#[tokio::test]
async fn a_second_prompt_continues_the_same_session() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("two-turns.jsonl", "ask me")).await.unwrap();
    let (_, first) = until_turn_end(&mut events, true).await;
    let first = first.structured.unwrap();
    assert_eq!(first["status"], "needs_decision");
    assert_eq!(first["options"], json!(["tabs", "spaces"]));

    session.prompt("Decision: spaces").await.unwrap();
    let (_, second) = until_turn_end(&mut events, true).await;
    assert_eq!(second.structured.unwrap()["status"], "done");
    let users: Vec<_> = fake.stdin_lines().into_iter().filter(|l| l["type"] == "user").collect();
    assert_eq!(users.len(), 2);
    assert_eq!(users[1]["message"]["content"][0]["text"], "Decision: spaces");
    session.stop().await;
}

#[tokio::test]
async fn dropping_the_session_ends_the_agent() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("report.jsonl", "Report done")).await.unwrap();
    let _ = until_turn_end(&mut events, true).await;
    // The fake now waits for another prompt, like the real CLI between turns.
    drop(session);
    until_exited(&mut events).await;
}

#[tokio::test]
async fn arguments_and_environment_are_what_the_cli_needs() {
    let fake = Fake::new();
    let mut opts = fake.opts("report.jsonl", "go");
    opts.resume = Some("prev-session".into());
    opts.model = Some("haiku".into());
    opts.append_system_prompt = Some("You are a worker.".into());
    let (session, mut events) = fake.backend.start(opts).await.unwrap();
    let _ = until_turn_end(&mut events, true).await;

    let args: Vec<String> = serde_json::from_value(fake.json_file("args.json")).unwrap();
    let joined = args.join(" ");
    for needle in [
        "-p",
        "--input-format stream-json",
        "--output-format stream-json",
        "--permission-prompt-tool stdio",
        "--resume prev-session",
        "--model haiku",
        "--append-system-prompt You are a worker.",
        "--json-schema",
    ] {
        assert!(joined.contains(needle), "missing {needle:?} in {joined}");
    }

    // A worker must not believe it's nested inside the Claude Code session that started the daemon.
    let env: Vec<String> = serde_json::from_value(fake.json_file("env.json")).unwrap();
    for var in ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "CLAUDE_CODE_ENTRYPOINT"] {
        assert!(!env.contains(&var.to_string()), "{var} leaked into the worker");
    }
    session.stop().await;
}

#[tokio::test]
async fn a_missing_executable_is_a_spawn_error_with_its_cause() {
    let backend = ClaudeBackend { program: PathBuf::from("/nonexistent/claude"), ..Default::default() };
    let Err(err) = backend.start(StartOptions::new("/", "hi")).await else { panic!("started a missing program") };
    assert!(matches!(&err, AgentError::Spawn { program, .. } if program == "/nonexistent/claude"));
    let source = std::error::Error::source(&err).expect("the io error is kept as the source");
    assert!(source.to_string().contains("No such file"), "{source}");
}
