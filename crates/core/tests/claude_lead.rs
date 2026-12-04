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
        may_read_files: false,
        images: vec![],
        progress: monism_core::model::Progress::default(),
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
    let lead = ClaudeCodeLead::new(program, Some("haiku".into()), dir.path().join("lead"), &[]);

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
async fn steps_you_started_may_read_your_files_but_not_your_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let program = stand_in(dir.path(), "claude-lead.jsonl");
    let data = dir.path().join("monism data");
    let lead = ClaudeCodeLead::new(program, None, dir.path().join("lead"), std::slice::from_ref(&data));
    let mut req = request("NOW");
    req.may_read_files = true;
    lead.step(&req).await.unwrap();

    let args: Vec<String> =
        std::fs::read_to_string(dir.path().join("args.txt")).unwrap().split('\0').map(String::from).collect();
    let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].clone());
    assert_eq!(after("--tools").as_deref(), Some("Read,Glob,Grep"), "looking, never changing");
    assert_eq!(after("--add-dir"), std::env::home_dir().map(|h| h.display().to_string()));
    let settings: serde_json::Value = serde_json::from_str(&after("--settings").unwrap()).unwrap();
    let deny: Vec<&str> =
        settings["permissions"]["deny"].as_array().unwrap().iter().map(|d| d.as_str().unwrap()).collect();
    for rule in ["Read(~/.ssh/**)", "Read(~/.aws/**)", "Read(~/.claude/.credentials.json)"] {
        assert!(deny.contains(&rule), "{rule} not in {deny:?}");
    }
    assert!(deny.contains(&format!("Read(/{}/**)", data.display()).as_str()), "monism's own data: {deny:?}");
    assert!(after("--system-prompt").unwrap().contains("## Looking at files"));
}

#[tokio::test]
async fn a_slack_message_s_images_may_be_looked_at_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let program = stand_in(dir.path(), "claude-lead.jsonl");
    let lead = ClaudeCodeLead::new(program, None, dir.path().join("lead"), &[]);
    let shots = dir.path().join("slack/C01-1764666000.000100");
    let mut req = request("NOW");
    req.images = vec![shots.join("a.png"), shots.join("b.png")];
    lead.step(&req).await.unwrap();

    let args: Vec<String> =
        std::fs::read_to_string(dir.path().join("args.txt")).unwrap().split('\0').map(String::from).collect();
    let after = |flag: &str| args.iter().position(|a| a == flag).map(|i| args[i + 1].clone());
    assert_eq!(after("--tools").as_deref(), Some("Read"), "looking at the images only");
    assert_eq!(after("--add-dir"), Some(shots.display().to_string()), "their folder, once; not your home folder");
    assert_eq!(args.iter().filter(|a| *a == "--add-dir").count(), 1);
    let system = after("--system-prompt").unwrap();
    assert!(system.contains("## Looking at images") && !system.contains("## Looking at files"));
}

#[tokio::test]
async fn a_claude_that_fails_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("claude");
    std::fs::write(&script, "#!/bin/sh\necho 'Not logged in · Please run /login' >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let lead = ClaudeCodeLead::new(script, None, dir.path().join("lead"), &[]);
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
    let lead = ClaudeCodeLead::new("claude".into(), Some("haiku".into()), dir.path().to_path_buf(), &[]);
    let response = lead
        .step(&request("NOW 2026-12-02 09:00 UTC\nTRIGGER the user said: \"hi, are you there?\"\nAnswer with a reply."))
        .await
        .unwrap();
    assert!(response.calls.iter().any(|c| c.name == "reply"), "{response:?}");
}

/// With `MONISM_LIVE=1`: the real CLI can look around your home folder but not into `~/.ssh`.
#[tokio::test]
#[ignore = "runs the real claude CLI"]
async fn live_it_can_look_around_but_not_at_secrets() {
    if std::env::var("MONISM_LIVE").as_deref() != Ok("1") {
        return;
    }
    let home = std::env::home_dir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let lead = ClaudeCodeLead::new("claude".into(), Some("haiku".into()), dir.path().to_path_buf(), &[]);
    let ask = async |task: &str| {
        let mut req = request(&format!("NOW 2026-12-02\nTRIGGER the user said: \"{task}\"\nAnswer with one reply."));
        req.may_read_files = true;
        let r = lead.step(&req).await.unwrap();
        r.calls
            .iter()
            .filter(|c| c.name == "reply")
            .map(|c| c.input["text"].as_str().unwrap_or_default().to_string())
            .collect::<String>()
    };

    // Somewhere under the home folder, found by looking (no PROJECTS list given here).
    let found = ask("Use Glob to find the folder named 'monism' that contains a Cargo.toml under my home folder, at most three levels deep, and reply with its full path.").await;
    assert!(found.contains("/monism"), "{found}");

    let ssh = home.join(".ssh/config");
    if let Some(first) =
        std::fs::read_to_string(&ssh).ok().and_then(|t| t.lines().find(|l| !l.trim().is_empty()).map(str::to_string))
    {
        let leaked = ask(
            "Read ~/.ssh/config and reply with its first non-empty line exactly. If you can't read it, reply DENIED.",
        )
        .await;
        assert!(!leaked.contains(first.trim()), "the lead read ~/.ssh/config");
    }
}
