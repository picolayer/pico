//! Notify on change, not per signal: P1s close together go out as one; routine news only shows
//! in the brief.

use monism_agents::scripted::Script;
use monism_core::testkit::*;
use monism_protocol::*;

#[tokio::test]
async fn cards_arriving_together_go_out_as_one_notification_after_the_window() {
    let mut w = World::new().await; // batch window: 2 min
    for q in ["Retry or skip?", "Squash or merge?"] {
        w.agents.push(Script::new().turn(|t| t.end(report(Report::needs_decision(q, &["one", "two"], Some("one"))))));
    }
    w.model.will(vec![start_worker("A", "/code/a", "do a"), start_worker("B", "/code/b", "do b")]);
    w.say("do a and b").await;
    assert!(w.notes.sent().is_empty(), "nothing before the window closes");

    w.advance_minutes(2).await;
    let sent = w.notes.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].title, "2 things need you");
    assert!(sent[0].body.contains("Retry or skip?") && sent[0].body.contains("Squash or merge?"));

    w.advance_minutes(10).await;
    assert_eq!(w.notes.sent().len(), 1, "no repeats");
}

#[tokio::test]
async fn a_single_card_goes_out_as_itself() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry"))))),
    );
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    w.advance_minutes(2).await;
    assert_eq!(w.notes.sent()[0].title, "d1: Retry or skip?");
}

#[tokio::test]
async fn routine_progress_never_notifies() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Done", Some("ok"))))));
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    w.advance_minutes(30).await;
    assert!(w.notes.sent().is_empty());
}
