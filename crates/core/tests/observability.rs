//! The log is the record for debugging: everything a worker did, every step the lead took with
//! what it saw, every failure. These check it's complete and findable by task.

use monism_agents::scripted::Script;
use monism_core::testkit::*;
use monism_protocol::api::LogEntry;
use monism_protocol::*;
use monism_store::LogQuery;
use serde_json::json;

async fn task_log(w: &World, task: i64) -> Vec<LogEntry> {
    w.store.log(&LogQuery { task: Some(TaskId(task)), ..Default::default() }).await.unwrap()
}

/// The `event.type` (and `event.kind` for activity) of a task's worker events, in order.
fn worker_events(log: &[LogEntry]) -> Vec<String> {
    log.iter()
        .filter(|e| e.kind == "worker_event")
        .map(|e| {
            let ev = &e.body["event"];
            match ev["kind"].as_str() {
                Some(kind) => format!("{}:{kind}", ev["type"].as_str().unwrap()),
                None => ev["type"].as_str().unwrap().to_string(),
            }
        })
        .collect()
}

#[tokio::test]
async fn everything_a_worker_does_is_in_its_tasks_log() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| {
        t.text("Reading the test first.")
            .tool("Bash", json!({"command": "cargo test -p ingest"}))
            .permission("Bash", json!({"command": "rm -rf target"}))
            .end(report(Report::done("Fixed", Some("cargo test: ok"))))
    }));
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;
    w.answer(w.the_card().await.id, "allow").await;

    let log = task_log(&w, 1).await;
    assert_eq!(
        worker_events(&log),
        ["started", "activity:text", "activity:tool_use", "permission", "turn_ended", "exited"],
        "{log:#?}"
    );
    let text = log.iter().find(|e| e.body["event"]["kind"] == "text").unwrap();
    assert_eq!(text.body["event"]["text"], "Reading the test first.");
    let tool = log.iter().find(|e| e.body["event"]["kind"] == "tool_use").unwrap();
    assert_eq!(tool.body["event"]["input"]["command"], "cargo test -p ingest");
    // The card and your answer are in the task's log too, not just the worker's side.
    let kinds: Vec<_> = log.iter().map(|e| e.kind.as_str()).collect();
    assert!(kinds.contains(&"decision_created") && kinds.contains(&"decision_answered"), "{kinds:?}");
}

#[tokio::test]
async fn long_worker_output_is_clipped_in_the_log() {
    let mut w = World::new().await;
    let long = "x".repeat(10_000);
    w.agents.push(Script::new().turn(|t| t.text(&long).end(report(Report::done("ok", Some("t"))))));
    w.model.will(vec![start_worker("Job", "/code", "Do it")]);
    w.say("do it").await;
    let log = task_log(&w, 1).await;
    let text = log.iter().find(|e| e.body["event"]["kind"] == "text").unwrap();
    let logged = text.body["event"]["text"].as_str().unwrap();
    assert!(logged.len() < 2100 && logged.ends_with("[10000 chars]"), "{}", &logged[logged.len() - 30..]);
}

#[tokio::test]
async fn each_lead_step_is_logged_with_what_the_model_saw_and_did() {
    let mut w = World::new().await;
    // Developer mode keeps what the model saw (often tens of KB); off, only what it did.
    w.core.developer().set(true);
    w.agents.push(Script::new().turn(|t| t.text("on it").hang()));
    w.model.will(vec![reply("Starting."), start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;

    let steps = w.store.log(&LogQuery { kinds: vec!["lead_step".into()], ..Default::default() }).await.unwrap();
    let step = &steps[0].body;
    assert_eq!(step["trigger"], "message");
    assert_eq!(step["message"], "fix the flaky test");
    assert_eq!(step["context"].as_str().unwrap(), w.model.last_request().unwrap().context);
    let calls: Vec<_> = step["calls"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(calls, ["reply", "start_worker"]);
    assert!(step["ms"].is_u64());
}

#[tokio::test]
async fn without_developer_mode_a_step_s_log_keeps_what_it_did_not_its_whole_context() {
    let mut w = World::new().await;
    w.model.will(vec![reply("Hi.")]);
    w.say("hello").await;
    let steps = w.store.log(&LogQuery { kinds: vec!["lead_step".into()], ..Default::default() }).await.unwrap();
    let step = &steps[0].body;
    assert!(step["context"].is_null() && step["message"].is_null(), "{step}");
    assert!(step["context_chars"].as_u64().unwrap() > 100);
    assert_eq!(step["calls"][0]["name"], "reply");
}

#[tokio::test]
async fn a_failed_model_call_is_logged() {
    let mut w = World::new().await;
    w.model.will_fail("overloaded");
    w.say("fix the flaky test").await;
    let errors = w.store.log(&LogQuery { kinds: vec!["lead_error".into()], ..Default::default() }).await.unwrap();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].body["error"].as_str().unwrap().contains("overloaded"), "{:?}", errors[0].body);
    assert_eq!(errors[0].body["trigger"], "message");
}

#[tokio::test]
async fn old_log_entries_are_pruned_after_the_retention_period() {
    let mut cfg = test_config();
    cfg.log_retention_days = 30;
    let mut w = World::with_config(cfg).await;
    w.model.will(vec![reply("Hi.")]);
    w.say("hello").await;
    let before = w.store.log_since(0).await.unwrap().len();
    assert!(before > 0);

    w.advance_minutes(29 * 24 * 60).await;
    assert_eq!(w.store.log_since(0).await.unwrap().len(), before, "kept within the period");
    w.advance_minutes(2 * 24 * 60).await;
    let after = w.store.log_since(0).await.unwrap();
    assert!(after.iter().all(|e| e.at > t0()), "older entries are gone: {after:?}");
}
