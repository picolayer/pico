//! The lead hands work off; workers report in a fixed format; the brief shows the result.

use pico_agents::scripted::{Call, Script};
use pico_core::testkit::*;
use pico_protocol::*;

#[tokio::test]
async fn a_message_becomes_a_worker_with_the_instructions() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("on it").hang()));
    w.model.will(vec![start_worker(
        "Fix flaky test",
        "/code/ingest",
        "Make test_ingest_retries pass 20 times in a row.",
    )]);

    let ack = w.say("the ingest retry test is flaky again, fix it").await;
    assert_eq!(ack.text, "Got it.");

    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Running);
    assert_eq!(task.repo, "/code/ingest");
    let Some(Call::Start { prompt, cwd, system, resume, .. }) = w.agents.calls().into_iter().next() else { panic!() };
    assert_eq!(cwd, "/code/ingest");
    assert!(prompt.contains("Fix flaky test") && prompt.contains("20 times in a row"), "{prompt}");
    assert!(system.unwrap().contains("End every turn with the structured report"));
    assert_eq!(resume, None);

    let brief = w.brief().await;
    assert_eq!(brief.in_progress.len(), 1);
    assert!(brief.needs_you.is_empty());
}

#[tokio::test]
async fn a_message_waiting_behind_another_says_so_immediately() {
    let mut w = World::new().await;
    // Two messages arrive before the lead gets to either.
    let first = w.core.say("deploy the docs site").await.unwrap();
    let second = w.core.say("what's the status of ingest?").await.unwrap();
    assert_eq!(first.text, "Got it.");
    assert_eq!(second.text, "Handling \"deploy the docs site\" first; your message is queued.");
}

#[tokio::test]
async fn done_with_proof_lands_in_done_and_the_worker_is_released() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| {
        t.end(report(Report::done(
            "Waits for the port before connecting",
            Some("https://github.com/acme/ingest/pull/42"),
        )))
    }));
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;

    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Done);
    assert!(!task.unverified);
    let brief = w.brief().await;
    assert_eq!(brief.done.len(), 1);
    assert_eq!(brief.done[0].proof.as_deref(), Some("https://github.com/acme/ingest/pull/42"));
    assert!(brief.in_progress.is_empty());
    assert!(w.agents.calls().iter().any(|c| matches!(c, Call::Stop { .. })), "the worker is stopped once done");
    assert_eq!(w.store.situation(SituationId(1)).await.unwrap().status, SituationStatus::Resolved);
}

#[tokio::test]
async fn done_without_proof_is_flagged() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed it", None)))));
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;

    assert!(w.task(1).await.unverified);
    assert!(w.brief_text().await.contains("(no proof)"));
}

#[tokio::test]
async fn blocked_shows_what_blocks_it_and_who_can_fix_it() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| {
        t.end(report(Report::blocked("Can't reach staging", "Staging DB is down; needs the infra on-call")))
    }));
    w.model.will(vec![start_worker("Migrate schema", "/code/api", "Run the migration on staging")]);
    w.say("migrate staging").await;

    let brief = w.brief().await;
    assert_eq!(brief.blocked.len(), 1);
    assert_eq!(brief.blocked[0].blocker.as_deref(), Some("Staging DB is down; needs the infra on-call"));
}

#[tokio::test]
async fn the_lead_replies_in_a_line_and_keeps_situations_current() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.hang()));
    w.model.will(vec![
        start_worker("Fix flaky test", "/code/ingest", "Fix it"),
        reply("Started a worker on the flaky test."),
    ]);
    w.say("fix the flaky test").await;
    w.model.will(vec![update_situation(1, "Flaky since the port change on Monday; worker is investigating.")]);
    w.say("fyi it started after Monday's port change").await;

    assert_eq!(w.messages().await, vec!["Started a worker on the flaky test."]);
    assert!(w.store.situation(SituationId(1)).await.unwrap().understanding.contains("port change"));
}

#[tokio::test]
async fn a_model_failure_is_reported_and_nothing_else_happens() {
    let mut w = World::new().await;
    w.model.will_fail("connection refused");
    w.say("fix the flaky test").await;

    let messages = w.messages().await;
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains("couldn't reach the model") && messages[0].contains("saved"), "{messages:?}");
    assert!(w.store.tasks().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_worker_that_cannot_start_shows_as_failed() {
    let mut w = World::new().await;
    // No script queued: the agent can't start.
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;

    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Failed);
    assert!(task.blocker.unwrap().contains("couldn't reach the worker"));
    assert_eq!(w.brief().await.blocked.len(), 1);
}

#[tokio::test]
async fn the_brief_never_calls_the_model() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.hang()));
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;
    let calls = w.model.requests().len();
    for _ in 0..3 {
        w.brief().await;
    }
    assert_eq!(w.model.requests().len(), calls);
}

#[tokio::test]
async fn the_same_work_asked_for_twice_isnt_started_twice() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("on it").hang()));
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Make it pass.")]);
    w.say("fix the flaky ingest test").await;
    assert_eq!(w.task(1).await.status, TaskStatus::Running);

    // Asked again while it runs: the lead tries to start it, and is told it's already going.
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Make it pass.")]);
    w.say("fix the flaky ingest test").await;
    assert_eq!(w.store.tasks().await.unwrap().len(), 1, "no second worker for the same work");
    let told = w.model.requests().into_iter().map(|r| r.context).collect::<Vec<_>>().join("\n");
    assert!(told.contains("is already doing this"), "the lead hears why, to tell you it's on it");
}
