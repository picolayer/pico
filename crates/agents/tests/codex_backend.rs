//! The Codex backend end to end, against `fake-codex` replaying `codex exec --json` transcripts
//! written from the CLI's event model (codex-rs/exec/src/exec_events.rs). Covers one process per
//! turn, resuming the thread on the next prompt, arguments, environment, failures and stopping.

use monism_agents::codex::CodexBackend;
use monism_agents::{AgentError, Backend, Event, Events, StartOptions, TurnOutcome};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

struct Fake {
    dir: tempfile::TempDir,
    backend: CodexBackend,
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/codex").join(name)
}

impl Fake {
    fn new() -> Fake {
        let backend = CodexBackend { program: PathBuf::from(env!("CARGO_BIN_EXE_fake-codex")), ..Default::default() };
        Fake { dir: tempfile::tempdir().unwrap(), backend }
    }

    /// Options pointing the fake at `first` (a new thread) and `resume` (later turns), and at
    /// this test's own log files, through the environment the backend passes to every turn.
    fn opts(&self, first: &str, resume: &str, prompt: &str) -> StartOptions {
        let mut o = StartOptions::new(self.dir.path(), prompt);
        o.output_schema = Some(monism_protocol::Report::json_schema());
        o.env = vec![
            ("FAKE_CODEX_TRANSCRIPT".into(), fixture(first).display().to_string()),
            ("FAKE_CODEX_RESUME_TRANSCRIPT".into(), fixture(resume).display().to_string()),
            ("FAKE_CODEX_ARGS_OUT".into(), self.path("args.jsonl")),
            ("FAKE_CODEX_PROMPT_OUT".into(), self.path("prompts.jsonl")),
            ("FAKE_CODEX_ENV_OUT".into(), self.path("env.json")),
        ];
        o
    }

    fn path(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }

    /// One JSON value per line, one line per turn.
    fn runs(&self, name: &str) -> Vec<Value> {
        std::fs::read_to_string(self.path(name))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn args(&self) -> Vec<Vec<String>> {
        self.runs("args.jsonl").into_iter().map(|v| serde_json::from_value(v).unwrap()).collect()
    }

    fn prompts(&self) -> Vec<String> {
        self.runs("prompts.jsonl").into_iter().map(|v| v.as_str().unwrap().to_string()).collect()
    }
}

/// The thread id in a transcript's `thread.started` line.
fn recorded_thread_id(name: &str) -> String {
    let text = std::fs::read_to_string(fixture(name)).unwrap();
    let started: Value = serde_json::from_str(text.lines().find_map(|l| l.strip_prefix("<< ")).unwrap()).unwrap();
    started["thread_id"].as_str().unwrap().to_string()
}

async fn next(events: &mut Events) -> Event {
    tokio::time::timeout(Duration::from_secs(10), events.recv()).await.expect("event within 10s").expect("channel open")
}

/// Read events until the turn ends; everything before it, in order.
async fn until_turn_end(events: &mut Events) -> (Vec<Event>, TurnOutcome) {
    let mut seen = Vec::new();
    loop {
        match next(events).await {
            Event::TurnEnded(o) => return (seen, o),
            Event::Exited { code, stderr_tail } => panic!("exited early ({code:?}): {stderr_tail}"),
            other => seen.push(other),
        }
    }
}

async fn until_exited(events: &mut Events) -> Option<i32> {
    loop {
        if let Event::Exited { code, .. } = next(events).await {
            return code;
        }
    }
}

/// No event arrives for a while (the session is idle between turns, not ended).
async fn quiet(events: &mut Events) {
    if let Ok(event) = tokio::time::timeout(Duration::from_millis(300), events.recv()).await {
        panic!("expected quiet, got {event:?}");
    }
}

#[tokio::test]
async fn a_turn_ends_with_the_structured_report() {
    let fake = Fake::new();
    let opts = fake.opts("report.jsonl", "resume.jsonl", "Fix the flaky test");
    let (session, mut events) = fake.backend.start(opts).await.unwrap();
    let (seen, outcome) = until_turn_end(&mut events).await;
    let thread = recorded_thread_id("report.jsonl");
    assert!(matches!(&seen[0], Event::Started { native_id, .. } if *native_id == thread));
    assert!(!outcome.is_error);
    // Strict mode made every field nullable; the nulls are gone again.
    assert_eq!(
        outcome.structured,
        Some(json!({"status": "done", "summary": "Fixed the flaky test", "proof": "cargo test -p demo: 12 passed"}))
    );
    let report: monism_protocol::Report = serde_json::from_value(outcome.structured.unwrap()).unwrap();
    assert_eq!(report.status, monism_protocol::ReportStatus::Done);
    assert!(outcome.result.unwrap().starts_with("{\"status\":\"done\""));
    assert_eq!(outcome.native_id.as_deref(), Some(thread.as_str()));
    assert_eq!(session.native_id(), Some(thread));
    assert_eq!(outcome.usage_limit, None);
    // OpenAI counts cached input inside input_tokens; it's split out here.
    let used = &outcome.usage.as_ref().expect("usage").models[0];
    assert_eq!((used.input, used.output, used.cache_read, used.reasoning, used.cost_usd), (315, 122, 24448, 64, None));

    // The schema the CLI got is the strict form, in a file that lives as long as the session.
    let args = &fake.args()[0];
    let schema_path = &args[args.iter().position(|a| a == "--output-schema").unwrap() + 1];
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(schema_path).unwrap()).unwrap();
    assert_eq!(schema["additionalProperties"], json!(false));
    assert!(schema["required"].as_array().unwrap().contains(&json!("proof")));

    // The turn's process exiting doesn't end the session.
    quiet(&mut events).await;
    session.stop().await;
    assert_eq!(until_exited(&mut events).await, None, "no turn was running");
    for _ in 0..50 {
        if !std::path::Path::new(schema_path).exists() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the schema file outlived the session");
}

#[tokio::test]
async fn commands_become_bash_tool_uses_with_their_results() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("report.jsonl", "resume.jsonl", "go")).await.unwrap();
    let (seen, _) = until_turn_end(&mut events).await;
    let tools: Vec<String> = seen
        .iter()
        .filter_map(|e| match e {
            Event::ToolUse { id, name, input } => Some(format!("use {id} {name} {}", input["command"])),
            Event::ToolResult { id, is_error, content } => Some(format!("result {id} error={is_error} {content:?}")),
            _ => None,
        })
        .collect();
    assert_eq!(
        tools,
        [
            r#"use item_1 Bash "bash -lc 'cargo test -p demo'""#,
            r#"result item_1 error=false "running 12 tests\ntest result: ok. 12 passed; 0 failed; 0 ignored\n""#,
            r#"use item_2 Bash "bash -lc 'cargo clippy -p demo -- -D warnings'""#,
            r#"result item_2 error=true "error: unused variable: `retries`\n""#,
        ]
    );
    assert!(seen.iter().any(|e| matches!(e, Event::Raw(v) if v["type"] == "reasoning")));
    assert!(seen.iter().any(|e| matches!(e, Event::Text(t) if t.starts_with('{'))));
    assert!(!seen.iter().any(|e| matches!(e, Event::Drift(_))), "every line is known: {seen:?}");
    session.stop().await;
}

#[tokio::test]
async fn a_second_prompt_resumes_the_thread_on_the_same_events() {
    let fake = Fake::new();
    let mut opts = fake.opts("needs-decision.jsonl", "resume.jsonl", "Add the indent module");
    opts.append_system_prompt = Some("You are a worker. End every turn with a report.".into());
    let (session, mut events) = fake.backend.start(opts).await.unwrap();
    let (_, first) = until_turn_end(&mut events).await;
    let first = first.structured.unwrap();
    assert_eq!(first["status"], "needs_decision");
    assert_eq!(first["options"], json!(["tabs", "spaces"]));

    session.prompt("Decision: spaces").await.unwrap();
    let (seen, second) = until_turn_end(&mut events).await;
    assert_eq!(second.structured.unwrap()["status"], "done");
    assert!(!seen.iter().any(|e| matches!(e, Event::Started { .. })), "the same thread isn't announced again");
    assert!(seen.iter().any(|e| matches!(e, Event::ToolUse { name, .. } if name == "Edit")));

    let thread = recorded_thread_id("needs-decision.jsonl");
    let args = fake.args();
    assert_eq!(args.len(), 2, "one process per turn");
    assert!(!args[0].contains(&"resume".to_string()));
    assert_eq!(args[1][args[1].len() - 3..], ["resume".to_string(), thread, "-".into()]);
    let prompts = fake.prompts();
    assert_eq!(
        prompts[0],
        "<instructions>\nYou are a worker. End every turn with a report.\n</instructions>\n\nAdd the indent module"
    );
    assert_eq!(prompts[1], "Decision: spaces", "a resumed thread already has its instructions");
    session.stop().await;
    until_exited(&mut events).await;
}

#[tokio::test]
async fn a_turn_refused_for_usage_says_so_and_the_session_lives_on() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("usage-limit.jsonl", "resume.jsonl", "go")).await.unwrap();
    let (_, outcome) = until_turn_end(&mut events).await;
    assert!(outcome.is_error);
    let limit = outcome.usage_limit.expect("out of usage");
    assert!(limit.message.starts_with("You’ve hit your usage limit."), "{}", limit.message);
    assert_eq!(outcome.structured, None);
    // The process exited 1, but the turn ended: the thread can be resumed once usage is back.
    quiet(&mut events).await;
    session.prompt("Try again").await.unwrap();
    let (_, retry) = until_turn_end(&mut events).await;
    assert!(!retry.is_error);
    session.stop().await;
}

#[tokio::test]
async fn a_turn_that_dies_ends_with_its_error_then_the_session_exits() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("crash.jsonl", "resume.jsonl", "go")).await.unwrap();
    let (_, outcome) = until_turn_end(&mut events).await;
    assert!(outcome.is_error);
    assert!(outcome.result.unwrap().starts_with("stream disconnected"));
    assert_eq!(outcome.usage_limit, None);
    assert_eq!(until_exited(&mut events).await, Some(1));
    assert!(matches!(session.prompt("again").await, Err(AgentError::Closed)));
}

#[tokio::test]
async fn an_account_runs_with_its_own_codex_home() {
    let mut fake = Fake::new();
    fake.backend.name = "codex-work".into();
    fake.backend.codex_home = Some(PathBuf::from("/Users/me/.codex-work"));
    assert_eq!(fake.backend.name(), "codex-work");
    let (session, mut events) = fake.backend.start(fake.opts("report.jsonl", "resume.jsonl", "go")).await.unwrap();
    let _ = until_turn_end(&mut events).await;
    let env: Vec<String> = serde_json::from_str(&std::fs::read_to_string(fake.path("env.json")).unwrap()).unwrap();
    assert!(env.contains(&"CODEX_HOME".to_string()));
    session.stop().await;

    let plain = Fake::new();
    let (session, mut events) = plain.backend.start(plain.opts("report.jsonl", "resume.jsonl", "go")).await.unwrap();
    let _ = until_turn_end(&mut events).await;
    let env: Vec<String> = serde_json::from_str(&std::fs::read_to_string(plain.path("env.json")).unwrap()).unwrap();
    assert_eq!(
        env.contains(&"CODEX_HOME".to_string()),
        std::env::var_os("CODEX_HOME").is_some(),
        "only set when configured"
    );
    session.stop().await;
}

#[tokio::test]
async fn stop_kills_a_hanging_turn_and_exited_follows() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("hang.jsonl", "resume.jsonl", "go")).await.unwrap();
    loop {
        if let Event::ToolUse { name, .. } = next(&mut events).await {
            assert_eq!(name, "Bash");
            break;
        }
    }
    let busy = session.prompt("and another thing").await;
    assert!(matches!(busy, Err(AgentError::Unavailable(_))), "no second turn while one runs: {busy:?}");
    session.stop().await;
    let code = until_exited(&mut events).await;
    assert_eq!(code, None, "killed by a signal");
    assert!(matches!(session.prompt("hello?").await, Err(AgentError::Closed)));
    assert_eq!(fake.args().len(), 1);
}

#[tokio::test]
async fn interrupt_ends_the_turn_and_the_next_prompt_resumes() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("hang.jsonl", "resume.jsonl", "go")).await.unwrap();
    loop {
        if let Event::ToolUse { .. } = next(&mut events).await {
            break;
        }
    }
    session.interrupt().await.unwrap();
    let (_, outcome) = until_turn_end(&mut events).await;
    assert!(outcome.is_error);
    assert_eq!(outcome.result.as_deref(), Some("interrupted"));
    quiet(&mut events).await;

    session.prompt("Carry on").await.unwrap();
    let (_, outcome) = until_turn_end(&mut events).await;
    assert_eq!(outcome.structured.unwrap()["status"], "done");
    assert!(fake.args()[1].contains(&"resume".to_string()));
    session.stop().await;
}

#[tokio::test]
async fn dropping_the_session_ends_the_agent() {
    let fake = Fake::new();
    let (session, mut events) = fake.backend.start(fake.opts("hang.jsonl", "resume.jsonl", "go")).await.unwrap();
    let _ = next(&mut events).await;
    drop(session);
    until_exited(&mut events).await;
}

#[test]
fn arguments_put_directory_and_sandbox_before_resume() {
    let backend = CodexBackend {
        extra_args: vec!["-c".into(), "sandbox_workspace_write.network_access=true".into()],
        ..Default::default()
    };
    let mut opts = StartOptions::new("/code/app", "hi");
    opts.model = Some("gpt-5-codex".into());
    opts.ephemeral = true;
    opts.add_dirs = vec!["/opt/shared".into()];
    opts.allowed_tools = vec!["Bash(git:*)".into()];
    opts.tools = Some(vec![]);
    let schema = PathBuf::from("/tmp/schema.json");
    let args = backend.args(&opts, Some("thread-1"), Some(&schema));
    assert_eq!(
        args,
        [
            "exec",
            "--json",
            "--skip-git-repo-check",
            "-C",
            "/code/app",
            "--sandbox",
            "workspace-write",
            "-m",
            "gpt-5-codex",
            "--output-schema",
            "/tmp/schema.json",
            "--ephemeral",
            "--add-dir",
            "/opt/shared",
            "-c",
            "sandbox_workspace_write.network_access=true",
            "resume",
            "thread-1",
            "-",
        ],
        "tools and allowed_tools have no codex exec equivalent"
    );

    let first = CodexBackend::default().args(&StartOptions::new("/", "hi"), None, None);
    assert_eq!(first, ["exec", "--json", "--skip-git-repo-check", "-C", "/", "--sandbox", "workspace-write", "-"]);
}

#[tokio::test]
async fn a_missing_executable_is_a_spawn_error_with_its_cause() {
    let backend = CodexBackend { program: PathBuf::from("/nonexistent/codex"), ..Default::default() };
    let Err(err) = backend.start(StartOptions::new("/", "hi")).await else { panic!("started a missing program") };
    assert!(matches!(&err, AgentError::Spawn { program, .. } if program == "/nonexistent/codex"));
    let source = std::error::Error::source(&err).expect("the io error is kept as the source");
    assert!(source.to_string().contains("No such file"), "{source}");
}
