//! Runs the real `claude` CLI with a report's schema. Costs a little money and needs a
//! logged-in Claude Code, so it is ignored by default:
//!
//!     PICO_LIVE=1 cargo test -p pico-agents --test claude_live -- --ignored
//!
//! Uses the cheapest model and no tools.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_agents::claude::ClaudeBackend;
use pico_agents::{Backend, Event, StartOptions};
use std::time::Duration;

#[tokio::test]
#[ignore = "calls the real Claude CLI; run with PICO_LIVE=1 and --ignored"]
async fn the_real_cli_returns_a_structured_report() {
    if std::env::var("PICO_LIVE").is_err() {
        eprintln!("PICO_LIVE not set; skipping");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let backend = ClaudeBackend {
        setting_sources: Some("project".into()),
        extra_args: vec!["--tools".into(), String::new(), "--strict-mcp-config".into()],
        ..Default::default()
    };
    let mut opts = StartOptions::new(dir.path(), "End this turn with status done and summary 'live ok'.");
    opts.model = Some("haiku".into());
    opts.output_schema = Some(serde_json::json!({
        "type": "object",
        "properties": {"status": {"enum": ["done", "blocked"]}, "summary": {"type": "string"}},
        "required": ["status", "summary"]
    }));
    let (session, mut events) = backend.start(opts).await.expect("claude starts");
    let mut drift = vec![];
    let outcome = loop {
        match tokio::time::timeout(Duration::from_secs(120), events.recv()).await.unwrap().unwrap() {
            Event::TurnEnded(o) => break o,
            Event::Drift(d) => drift.push(d),
            Event::Exited { code, stderr_tail, .. } => panic!("exited {code:?}: {stderr_tail}"),
            _ => {}
        }
    };
    // The canary for a new Claude Code release: everything it said should parse with the typed
    // model. If not, follow docs/claude-protocol.md.
    assert!(drift.is_empty(), "the installed claude has drifted from the protocol model: {drift:#?}");
    session.stop().await;
    let report = outcome.structured.expect("structured output");
    assert_eq!(report["status"], "done");
}
