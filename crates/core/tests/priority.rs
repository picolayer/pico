//! The queue: priority by what a signal is about, aging so nothing starves, and a kill switch
//! that doesn't wait in line.

use monism_agents::scripted::{Call, Script};
use monism_core::Clock;
use monism_core::testkit::*;
use monism_protocol::*;
use serde_json::json;

fn signal(kind: SignalKind, priority: Priority, summary: &str) -> NewSignal {
    NewSignal {
        source: Source::Me,
        sender: "me".into(),
        kind,
        priority,
        task_id: None,
        situation_id: None,
        summary: summary.into(),
    }
}

fn msg(text: &str) -> SignalKind {
    SignalKind::UserMessage { text: text.into() }
}

#[tokio::test]
async fn more_urgent_signals_go_first_even_when_they_arrive_later() {
    let mut w = World::new().await;
    let routine = w.store.insert_signal(&signal(msg("routine"), Priority::P2, "routine"), t0()).await.unwrap();
    let urgent = w.store.insert_signal(&signal(msg("urgent"), Priority::P1, "urgent"), t0()).await.unwrap();

    assert!(w.core.step().await.unwrap());
    assert!(w.store.signal(urgent.id).await.unwrap().processed_at.is_some());
    assert!(w.store.signal(routine.id).await.unwrap().processed_at.is_none());
}

#[tokio::test]
async fn waiting_signals_age_upward_so_nothing_starves() {
    let mut w = World::new().await; // aging: one level per 30 min
    let old = w.store.insert_signal(&signal(msg("old housekeeping"), Priority::P3, "old"), t0()).await.unwrap();
    w.clock.advance_minutes(61);
    let fresh = w.store.insert_signal(&signal(msg("fresh"), Priority::P2, "fresh"), w.clock.now()).await.unwrap();

    w.core.step().await.unwrap();
    // After 61 minutes the P3 counts as P1 and beats the fresh P2.
    assert!(w.store.signal(old.id).await.unwrap().processed_at.is_some());
    assert!(w.store.signal(fresh.id).await.unwrap().processed_at.is_none());
}

#[tokio::test]
async fn stop_halts_every_worker_before_anything_else_runs() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.permission("Bash", json!({"command": "deploy prod"})).hang()));
    w.agents.push(Script::new().turn(|t| t.text("busy").hang()));
    w.model
        .will(vec![start_worker("Deploy", "/code/app", "Deploy"), start_worker("Refactor", "/code/lib", "Refactor")]);
    w.say("deploy and refactor").await;
    assert_eq!(w.open_decisions().await.len(), 1);

    // Queue something else first; stop must not wait behind it.
    w.core.say("also look at the docs").await.unwrap();
    let ack = w.core.say("STOP").await.unwrap();
    assert_eq!(ack.text, "Stopping all workers.");
    // Immediately, before the lead loop runs again:
    for id in [1, 2] {
        assert_eq!(w.task(id).await.status, TaskStatus::Stopped);
    }
    assert_eq!(w.agents.calls().iter().filter(|c| matches!(c, Call::Stop { .. })).count(), 2);
    assert!(w.open_decisions().await.is_empty(), "the deploy permission card is closed");
    assert!(w.messages().await.contains(&"Stopped 2 workers.".to_string()));
}

#[tokio::test]
async fn stop_with_nothing_running_says_so() {
    let mut w = World::new().await;
    w.say("stop").await;
    assert_eq!(w.messages().await, vec!["Stopped. Nothing was running."]);
}
