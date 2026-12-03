//! Silence and failure are signals too: a quiet worker, a worker that won't report, a crash.

use monism_agents::scripted::{Call, Script};
use monism_core::testkit::*;
use monism_protocol::*;

async fn world_with_quiet_worker() -> World {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("starting").hang()));
    w.model.will(vec![start_worker("Long job", "/code/app", "Do the long thing")]);
    w.say("do the long thing").await;
    w
}

#[tokio::test]
async fn a_quiet_worker_raises_one_card_after_the_timeout() {
    let mut w = world_with_quiet_worker().await;
    w.advance_minutes(19).await;
    assert!(w.open_decisions().await.is_empty());
    w.advance_minutes(1).await;
    let card = w.the_card().await;
    assert_eq!(card.kind, DecisionKind::SilentWorker);
    assert!(card.question.contains("quiet for 20 min"), "{}", card.question);
    // Not raised again while the card is open.
    w.advance_minutes(60).await;
    assert_eq!(w.open_decisions().await.len(), 1);
}

#[tokio::test]
async fn keep_waiting_restarts_the_timer_and_stop_stops() {
    let mut w = world_with_quiet_worker().await;
    w.advance_minutes(20).await;
    let card = w.the_card().await;
    w.answer(card.id, "keep waiting").await;
    assert_eq!(w.task(1).await.status, TaskStatus::Running);
    w.advance_minutes(19).await;
    assert!(w.open_decisions().await.is_empty());
    w.advance_minutes(1).await;
    let again = w.the_card().await;
    w.answer(again.id, "stop").await;
    assert_eq!(w.task(1).await.status, TaskStatus::Stopped);
    assert!(w.agents.calls().iter().any(|c| matches!(c, Call::Stop { .. })));
}

#[tokio::test]
async fn a_turn_without_a_report_is_nudged_once_then_flagged() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end_text("All done!")).turn(|t| t.end_text("Really, done.")));
    w.model.will(vec![start_worker("Chatty", "/code/app", "Do it")]);
    w.say("do it").await;

    let prompts = w.prompts_to(1).await;
    assert_eq!(prompts.len(), 2);
    assert!(prompts[1].contains("without the required report"));
    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Blocked);
    assert!(task.blocker.unwrap().contains("ended two turns without a report"));
}

#[tokio::test]
async fn a_nudge_that_works_clears_the_flag() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new().turn(|t| t.end_text("done")).turn(|t| t.end(report(Report::done("Did it", Some("tests ok"))))),
    );
    w.model.will(vec![start_worker("Chatty", "/code/app", "Do it")]);
    w.say("do it").await;
    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Done);
    assert!(!task.nudged);
}

#[tokio::test]
async fn a_crashed_worker_shows_as_failed_with_its_exit_code() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("working").exit(Some(137))));
    w.model.will(vec![start_worker("Big build", "/code/app", "Build it")]);
    w.say("build it").await;

    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Failed);
    assert!(task.blocker.unwrap().contains("code 137"));
    assert_eq!(w.brief().await.blocked.len(), 1);
}

#[tokio::test]
async fn a_worker_we_stopped_is_not_reported_as_crashed() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Done", Some("ok"))))));
    w.model.will(vec![start_worker("Quick", "/code/app", "Do it")]);
    w.say("do it").await;
    // Done stops the worker; its exit must not turn into a failure.
    assert_eq!(w.task(1).await.status, TaskStatus::Done);
    assert!(w.store.unprocessed_signals().await.unwrap().is_empty());
    let kinds: Vec<_> = w.store.signals_for_task(TaskId(1)).await.unwrap().into_iter().map(|s| s.kind.name()).collect();
    assert!(!kinds.contains(&"worker_exited"), "{kinds:?}");
}

/// Protocol drift doesn't disturb the task; it lands in the raw log for whoever maintains monism.
#[tokio::test]
async fn protocol_drift_is_logged_not_shown() {
    use monism_core::pool::WorkerEvent;
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.hang()));
    w.model.will(vec![start_worker("Job", "/code/app", "Do it")]);
    w.say("do it").await;
    let drift = WorkerEvent::Drift {
        message_type: "result".into(),
        reason: "invalid type: string \"two\", expected u32".into(),
        agent_version: Some("2.1.400".into()),
        tested_version: "2.1.334".into(),
    };
    w.core.ingest(vec![(TaskId(1), drift)]).await.unwrap();
    w.settle().await;
    let entry = w.store.log_since(0).await.unwrap().into_iter().find(|e| e.kind == "protocol_drift").expect("logged");
    assert_eq!(entry.body["event"]["agent_version"], "2.1.400");
    assert_eq!(w.task(1).await.status, TaskStatus::Running, "the task carries on");
    assert!(w.notes.sent().is_empty() && w.open_decisions().await.is_empty(), "nothing for you to do");
}
