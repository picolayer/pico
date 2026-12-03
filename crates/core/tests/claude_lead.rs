//! The lead through Claude Code: a stand-in `claude` replays a real recording (Claude Code
//! 2.1.335, structured output, no tools) through the real process plumbing; and, with
//! `MONISM_LIVE=1`, the real CLI with your login.

use monism_core::ClaudeCodeLead;
use monism_core::model::{LeadModel, LeadRequest, all_tools};
use std::path::{Path, PathBuf};

fn request(context: &str) -> LeadRequest {
    LeadRequest {
        system: "You are the lead of monism. You hand work to workers and keep the user informed.".into(),
        context: context.into(),
        tools: all_tools(),
        message: None,
    }
}

/// A `claude` that records its arguments (NUL-separated), prints the recording, then waits like the real one.
fn stand_in(dir: &Path, recording: &str) -> PathBuf {
    let recording = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(recording);
    let script = dir.join("claude");
    let args = dir.join("args.txt");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\0' \"$a\"; done > '{}'\ncat '{}'\nsleep 30\n",
            args.display(),
            recording.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    script
}

#[tokio::test]
async fn a_step_is_one_isolated_claude_run_and_its_structured_output_is_the_calls() {
    let dir = tempfile::tempdir().unwrap();
    let program = stand_in(dir.path(), "claude-lead.jsonl");
    let lead = ClaudeCodeLead::new(program, Some("haiku".into()), dir.path().join("lead"));

    let response = lead.step(&request("NOW 2026-12-02 09:00 UTC\nMESSAGE say hi")).await.unwrap();
    assert_eq!(response.calls.len(), 1);
    assert_eq!(response.calls[0].name, "reply");
    assert_eq!(response.calls[0].input["text"], "Hello there, friend! Good to see you.");
    assert_eq!(response.model.as_deref(), Some("claude-haiku-5-5"));
    assert!(response.cost_usd.is_some_and(|c| c > 0.0));

    let args: Vec<String> =
        std::fs::read_to_string(dir.path().join("args.txt")).unwrap().split('\0').map(String::from).collect();
    let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].clone());
    assert_eq!(after("--tools").as_deref(), Some(""), "no tools");
    assert_eq!(after("--setting-sources").as_deref(), Some(""), "none of your settings or hooks");
    assert_eq!(after("--model").as_deref(), Some("haiku"));
    for flag in ["--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"] {
        assert!(args.iter().any(|a| a == flag), "{flag} missing from {args:?}");
    }
    assert!(after("--system-prompt").unwrap().contains("- `start_worker`: "));
    assert!(after("--json-schema").unwrap().contains("\"oneOf\""));
    assert!(dir.path().join("lead").is_dir(), "runs in its own directory");
}

#[tokio::test]
async fn a_claude_that_fails_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("claude");
    std::fs::write(&script, "#!/bin/sh\necho 'Not logged in · Please run /login' >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let lead = ClaudeCodeLead::new(script, None, dir.path().join("lead"));
    let err = lead.step(&request("NOW")).await.unwrap_err().to_string();
    assert!(err.contains("Please run /login"), "{err}");
}

/// The real `claude`, with your login, cheapest model. `MONISM_LIVE=1 cargo test -p monism-core
/// --test claude_lead -- --ignored`.
#[tokio::test]
#[ignore = "runs the real claude CLI"]
async fn live_the_real_cli_answers_with_calls() {
    if std::env::var("MONISM_LIVE").as_deref() != Ok("1") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let lead = ClaudeCodeLead::new("claude".into(), Some("haiku".into()), dir.path().to_path_buf());
    let response = lead
        .step(&request("NOW 2026-12-02 09:00 UTC\nTRIGGER the user said: \"hi, are you there?\"\nAnswer with a reply."))
        .await
        .unwrap();
    assert!(response.calls.iter().any(|c| c.name == "reply"), "{response:?}");
}
