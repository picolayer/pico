//! The scripted backend is what the lead's behavioral tests stand on, so it gets its own tests.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_agents::scripted::{Call, Script, ScriptedBackend, Turn};
use pico_agents::{Backend, Event, Events, PermissionDecision, StartOptions};
use serde_json::json;

/// Let spawned continuations (permission answers) run, then take everything that arrived.
async fn drain(events: &mut Events) -> Vec<Event> {
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    let mut out = vec![];
    while let Ok(e) = events.try_recv() {
        out.push(e);
    }
    out
}

fn names(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .map(|e| match e {
            Event::Started { .. } => "started".to_string(),
            Event::Text(t) => format!("text:{t}"),
            Event::ToolUse { name, .. } => format!("tool:{name}"),
            Event::Permission(p) => format!("permission:{}", p.tool),
            Event::TurnEnded(o) => {
                format!("end:{}", o.structured.as_ref().map(|s| s["status"].to_string()).unwrap_or_default())
            }
            Event::Exited { .. } => "exited".to_string(),
            other => format!("{other:?}"),
        })
        .collect()
}

fn take_permission(events: Vec<Event>) -> pico_agents::PermissionRequest {
    events
        .into_iter()
        .find_map(|e| match e {
            Event::Permission(p) => Some(p),
            _ => None,
        })
        .expect("a permission request")
}

#[tokio::test]
async fn events_pause_at_a_permission_and_resume_when_it_is_answered() {
    let backend = ScriptedBackend::new();
    backend.push(Script::new().id("s1").turn(|t| {
        t.text("looking")
            .permission("Bash", json!({"command": "cargo test"}))
            .text("tests pass")
            .end(json!({"status": "done", "summary": "ok"}))
    }));
    let (_session, mut events) = backend.start(StartOptions::new("/repo", "fix it")).await.unwrap();

    let first = drain(&mut events).await;
    assert_eq!(names(&first), vec!["started", "text:looking", "permission:Bash"]);
    take_permission(first).allow().unwrap();
    assert_eq!(names(&drain(&mut events).await), vec!["text:tests pass", "end:\"done\""]);
}

/// Regression: answering one permission while the next one is being raised used to deadlock.
#[tokio::test]
async fn two_permissions_in_a_row() {
    let backend = ScriptedBackend::new();
    backend.push(Script::new().turn(|t| {
        t.permission("Bash", json!({"command": "cargo build"}))
            .permission("Bash", json!({"command": "cargo test"}))
            .end(json!({"status": "done", "summary": "built and tested"}))
    }));
    let (_session, mut events) = backend.start(StartOptions::new("/repo", "go")).await.unwrap();
    take_permission(drain(&mut events).await).allow().unwrap();
    let second = drain(&mut events).await;
    assert_eq!(names(&second), vec!["permission:Bash"]);
    take_permission(second).allow().unwrap();
    assert_eq!(names(&drain(&mut events).await), vec!["end:\"done\""]);
}

#[tokio::test]
async fn a_denied_permission_takes_the_deny_branch() {
    let backend = ScriptedBackend::new();
    let denied = Turn::default().end(json!({"status": "blocked", "summary": "denied"}));
    backend.push(Script::new().turn(|t| {
        t.permission_or("Bash", json!({"command": "rm -rf /"}), denied)
            .end(json!({"status": "done", "summary": "did it"}))
    }));
    let (_session, mut events) = backend.start(StartOptions::new("/repo", "go")).await.unwrap();
    take_permission(drain(&mut events).await).deny("no").unwrap();
    assert_eq!(names(&drain(&mut events).await), vec!["end:\"blocked\""]);
    assert!(backend.calls().contains(&Call::Permission {
        native_id: "scripted-1".into(),
        tool: "Bash".into(),
        decision: PermissionDecision::Deny { message: "no".into() }
    }));
}

#[tokio::test]
async fn a_dropped_permission_request_counts_as_deny() {
    let backend = ScriptedBackend::new();
    let denied = Turn::default().end(json!({"status": "blocked", "summary": "nobody answered"}));
    backend.push(Script::new().turn(|t| t.permission_or("Bash", json!({}), denied).end(json!({"status": "done"}))));
    let (_session, mut events) = backend.start(StartOptions::new("/repo", "go")).await.unwrap();
    drop(take_permission(drain(&mut events).await));
    assert_eq!(names(&drain(&mut events).await), vec!["end:\"blocked\""]);
}

#[tokio::test]
async fn resuming_continues_the_remaining_turns() {
    let backend = ScriptedBackend::new();
    backend.push(
        Script::new()
            .id("keep")
            .turn(|t| t.end(json!({"status": "needs_decision", "summary": "a or b?"})))
            .turn(|t| t.end(json!({"status": "done", "summary": "did b"}))),
    );
    let (session, mut events) = backend.start(StartOptions::new("/repo", "start")).await.unwrap();
    assert_eq!(names(&drain(&mut events).await), vec!["started", "end:\"needs_decision\""]);
    drop(session); // the process went away (daemon restart)

    let mut opts = StartOptions::new("/repo", "Decision: b");
    opts.resume = Some("keep".into());
    let (_session, mut events) = backend.start(opts).await.unwrap();
    assert_eq!(names(&drain(&mut events).await), vec!["started", "end:\"done\""]);
    assert_eq!(backend.prompts_for("keep"), vec!["start", "Decision: b"]);
}

#[tokio::test]
async fn stop_emits_exited_and_further_prompts_fail() {
    let backend = ScriptedBackend::new();
    backend.push(Script::new().turn(|t| t.hang()).turn(|t| t.end(json!({"status": "done", "summary": "x"}))));
    let (session, mut events) = backend.start(StartOptions::new("/repo", "go")).await.unwrap();
    session.stop().await;
    assert_eq!(names(&drain(&mut events).await), vec!["started", "exited"]);
    assert!(session.prompt("more").await.is_err());
}

#[tokio::test]
async fn starting_without_a_script_is_an_error() {
    let backend = ScriptedBackend::new();
    assert!(backend.start(StartOptions::new("/repo", "go")).await.is_err());
}
