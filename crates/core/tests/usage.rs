//! Running out of usage: work waits instead of failing, comes back on its own (the most
//! important first), and can move to another agent. Your messages wait while the lead is out.

use chrono::TimeDelta;
use pico_agents::scripted::{Call, Script};
use pico_core::testkit::*;
use pico_protocol::*;

/// Unix seconds, `hours` after the test world starts.
fn in_hours(hours: i64) -> u64 {
    u64::try_from((t0() + TimeDelta::hours(hours)).timestamp()).unwrap()
}

fn usage_card(b: &Brief) -> Option<&Card> {
    b.cards.iter().find(|c| c.title.ends_with("is out of usage"))
}

#[tokio::test]
async fn work_waits_for_usage_then_resumes_on_its_own_most_important_first() {
    let mut cfg = test_config();
    cfg.main_projects = vec!["/code/main".into()];
    let mut w = World::with_config(cfg).await;
    w.agents.push(
        Script::new()
            .turn(|t| t.out_of_usage(Some(in_hours(3))))
            .turn(|t| t.end(report(Report::done("Shipped the side feature", Some("cargo test: ok"))))),
    );
    // The main bug never got to start; when it does, it gets the next script.
    w.agents.push(Script::new().turn(|t| t.text("Fixing").end(report(Report::done("Fixed", Some("cargo test: ok"))))));
    w.model.will(vec![start_worker("Side feature", "/code/side", "Build it")]);
    w.say("build the side feature").await;
    w.model.will(vec![start_worker("Main bug", "/code/main", "Fix it")]);
    w.say("fix the main bug").await;

    let b = w.brief().await;
    let statuses: Vec<TaskStatus> = b.in_progress.iter().map(|t| t.status).collect();
    assert_eq!(statuses, [TaskStatus::Queued, TaskStatus::Queued], "waiting, not blocked or failed");
    assert!(b.blocked.is_empty());
    assert_eq!(b.usage.len(), 1);
    assert_eq!(b.usage[0].queued, [TaskId(2), TaskId(1)], "main work resumes first");
    let card = usage_card(&b).expect("a card says so");
    assert_eq!(card.facts[0].label, "1. t2");
    assert_eq!(card.actions.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(), ["Try now"]);
    assert_eq!(b.cards.len(), 1, "one card for the agent, not one per task");
    w.advance_minutes(3).await;
    assert!(w.notes.sent().iter().any(|n| n.title.starts_with("scripted is out of usage until")));

    w.advance_minutes(60).await;
    assert_eq!(w.task(1).await.status, TaskStatus::Queued, "not before the reset");

    w.advance_minutes(2 * 60).await;
    let b = w.brief().await;
    assert_eq!(b.done.len(), 2, "{}", w.brief_text().await);
    assert!(b.usage.is_empty() && usage_card(&b).is_none());
    // The main bug went first; the side feature followed once it was running.
    let starts: Vec<String> = w
        .agents
        .calls()
        .into_iter()
        .filter_map(|c| match c {
            Call::Start { prompt, resume, .. } => Some(resume.map_or(prompt, |r| format!("resume {r}"))),
            _ => None,
        })
        .collect();
    assert!(starts[1].starts_with("Task: Main bug"), "{starts:?}");
    assert!(starts[2].starts_with("resume "), "{starts:?}");
    assert!(w.prompts_to(1).await.last().unwrap().starts_with("Usage ran out in the middle of your turn"));
    assert!(w.messages().await.contains(&"scripted has usage again; resumed t1.".to_string()));
}

#[tokio::test]
async fn with_auto_resume_off_waiting_work_waits_for_you_when_usage_is_back() {
    let mut w = World::new().await;
    pico_core::usage::save_auto_resume(&w.store, false).await.unwrap();
    w.agents.push(
        Script::new()
            .turn(|t| t.out_of_usage(Some(in_hours(1))))
            .turn(|t| t.end(report(Report::done("Fixed", Some("cargo test: ok"))))),
    );
    w.model.will(vec![start_worker("Fix flaky test", "/code/app", "Fix it")]);
    w.say("fix the flaky test").await;
    let card = usage_card(&w.brief().await).expect("a card says so").clone();
    let body = card.body.as_deref().unwrap();
    assert!(body.starts_with("t1 wait; usage is back at ") && body.ends_with(", then you resume them."), "{body}");

    w.advance_minutes(2 * 60).await;
    let b = w.brief().await;
    assert_eq!(w.task(1).await.status, TaskStatus::Queued, "not resumed on its own");
    assert!(b.usage.is_empty(), "new work on it goes");
    let card = b.cards.iter().find(|c| c.title == "scripted has usage again").expect("a card offers to resume");
    assert_eq!(card.body.as_deref(), Some("t1 wait for you to resume them."));
    assert_eq!(card.actions.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(), ["Resume"]);
    let card = card.clone();
    w.advance_minutes(3).await;
    assert_eq!(w.task(1).await.status, TaskStatus::Queued, "still waiting");
    let said = |n: &Notification| format!("{}\n{}", n.title, n.body);
    assert!(w.notes.sent().iter().any(|n| said(n).contains("scripted has usage again")), "{:?}", w.notes.sent());

    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;
    assert_eq!(w.task(1).await.status, TaskStatus::Done);
    assert!(w.brief().await.cards.iter().all(|c| c.title != "scripted has usage again"));
}

#[tokio::test]
async fn your_messages_wait_while_the_lead_is_out_of_usage() {
    let mut w = World::new().await;
    w.model.will_run_out(Some(in_hours(2)));
    let first = w.say("fix the flaky test").await;
    let second = w.say("and bump serde").await;

    let b = w.brief().await;
    assert_eq!(b.pending, [first.signal_id, second.signal_id], "both wait");
    assert_eq!(b.usage[0].agent, "lead");
    assert_eq!(usage_card(&b).unwrap().title, "The lead is out of usage");
    assert_eq!(w.model.requests().len(), 1, "the second isn't tried while the lead is out");
    assert!(w.messages().await.is_empty(), "no error: it waits");

    w.model.will(vec![start_worker("Fix flaky test", "/code/app", "Fix it")]);
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed", Some("cargo test: ok"))))));
    w.advance_minutes(2 * 60 + 1).await;
    let b = w.brief().await;
    assert!(b.pending.is_empty() && b.usage.is_empty(), "{b:?}");
    assert_eq!(b.done.len(), 1);
    assert_eq!(w.model.requests().len(), 3, "the first again, then the second");
}

#[tokio::test]
async fn waiting_work_can_move_to_another_agent() {
    let mut w = World::with_config(with_spare_agent()).await;
    w.agents.push(Script::new().turn(|t| t.out_of_usage(Some(in_hours(5)))));
    w.spare.push(Script::new().turn(|t| t.end(report(Report::done("Fixed on the spare", Some("cargo test: ok"))))));
    w.model.will(vec![start_worker("Fix flaky test", "/code/app", "Fix it")]);
    w.say("fix the flaky test").await;

    let card = usage_card(&w.brief().await).unwrap().clone();
    let labels: Vec<&str> = card.actions.iter().map(|a| a.label.as_str()).collect();
    assert_eq!(labels, ["Continue on spare", "Try now"]);
    assert_eq!(card.actions[0].detail.as_deref(), Some("has usage now; picks up where it stopped, on spare"));
    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;

    let t = w.task(1).await;
    assert_eq!((t.backend.as_str(), t.status), ("spare", TaskStatus::Done));
    let first = &w.prompts_to(1).await[0];
    assert!(first.starts_with("Task: Fix flaky test"), "it gets the task itself");
    assert!(first.contains("Another agent (scripted) started this task and stopped: scripted ran out of usage"));
    assert!(w.messages().await.contains(&"Moved t1 to spare.".to_string()));
    assert!(usage_card(&w.brief().await).is_none(), "nothing waits on scripted any more");
}

#[tokio::test]
async fn a_stopped_task_can_continue_where_it_was_or_on_another_agent() {
    let mut w = World::with_config(with_spare_agent()).await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::blocked("Can't reach staging", "Staging DB is down"))))
            .turn(|t| t.end(report(Report::done("Migrated", Some("migrate status: ok"))))),
    );
    w.model.will(vec![start_worker("Migrate staging", "/code/api", "Run migrations")]);
    w.say("migrate staging").await;

    let card = w.brief().await.cards[0].clone();
    let steps: Vec<(&str, Option<&str>)> =
        card.actions.iter().map(|a| (a.label.as_str(), a.continue_on.as_deref())).collect();
    assert_eq!(steps, [("Continue", Some("")), ("Continue on spare", Some("spare"))]);
    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;
    assert_eq!(w.task(1).await.status, TaskStatus::Done);
    assert!(w.prompts_to(1).await.last().unwrap().starts_with("The user asked you to continue."));
}

#[tokio::test]
async fn new_work_for_an_agent_that_is_out_waits_without_starting() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.out_of_usage(Some(in_hours(1)))));
    w.model.will(vec![start_worker("First", "/code/app", "One")]);
    w.say("first thing").await;
    let starts = w.agents.calls().len();
    w.model.will(vec![start_worker("Second", "/code/app", "Two")]);
    w.say("second thing").await;
    assert_eq!(w.task(2).await.status, TaskStatus::Queued);
    assert_eq!(w.agents.calls().len(), starts, "nothing started on an agent that's out");
}

#[tokio::test]
async fn a_task_an_older_pico_blocked_for_usage_waits_for_it_after_a_restart() {
    let mut w = World::new().await;
    let limit = "ended two turns without a report (turn ended in an error: You've hit your 5-hour limit · resets \
                 2:10am (America/New_York))";
    w.agents.push(Script::new().turn(|t| t.end(report(Report::blocked("Out", limit)))));
    w.model.will(vec![start_worker("Run tests", "/code/app", "Run them")]);
    w.say("run the tests").await;
    assert_eq!(w.task(1).await.status, TaskStatus::Blocked);

    w.restart().await;
    assert_eq!(w.task(1).await.status, TaskStatus::Queued);
    let b = w.brief().await;
    assert_eq!((b.usage[0].agent.as_str(), b.usage[0].queued.as_slice()), ("scripted", &[TaskId(1)][..]));
    assert!(b.cards.iter().all(|c| !c.title.ends_with("blocked")), "no blocked card");
}

#[tokio::test]
async fn a_blocked_task_whose_work_was_done_since_is_not_resumed() {
    let mut w = World::new().await;
    let limit = "turn ended in an error: You've hit your 5-hour limit · resets 2:10am (America/New_York)";
    w.agents.push(Script::new().turn(|t| t.end(report(Report::blocked("Out", limit)))));
    w.model.will(vec![start_worker("Run the tests", "/code/app", "Run them")]);
    w.say("run the tests").await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("All pass", Some("cargo test: ok"))))));
    w.model.will(vec![start_worker("Run the tests", "/code/app", "Run them")]);
    w.say("run the tests again").await;

    w.restart().await;
    assert_eq!(w.task(1).await.status, TaskStatus::Stopped, "t2 did it since");
    assert!(w.brief().await.usage.is_empty());
}
