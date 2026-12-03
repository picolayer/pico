//! The restart test from the design: a fresh lead must pick up from the store alone. Worker
//! processes die with the daemon; the agents' own sessions survive and are resumed by id.

use monism_agents::scripted::{Call, Script};
use monism_core::testkit::*;
use monism_protocol::*;
use serde_json::json;

#[tokio::test]
async fn a_fresh_lead_picks_up_a_pending_question_from_the_store_alone() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .id("sess-a")
            .turn(|t| t.end(report(Report::needs_decision("Tabs or spaces?", &["tabs", "spaces"], Some("spaces")))))
            .turn(|t| t.end(report(Report::done("Reformatted with spaces", Some("cargo fmt --check: ok"))))),
    );
    w.model.will(vec![start_worker("Reformat", "/code/app", "Reformat the code")]);
    w.say("reformat the app").await;
    let before = w.brief_text().await;

    let resumed = w.restart().await;
    assert!(resumed.is_empty(), "a worker whose turn ended waits for the answer, it isn't resumed");
    assert_eq!(w.brief_text().await, before, "the brief survives a restart unchanged");

    let card = w.the_card().await;
    w.answer(card.id, "spaces").await;
    // The answer reached the same agent session, resumed by its id.
    let resumes: Vec<_> =
        w.agents.calls().into_iter().filter(|c| matches!(c, Call::Start { resume: Some(_), .. })).collect();
    assert_eq!(resumes.len(), 1);
    let Call::Start { resume, prompt, .. } = &resumes[0] else { unreachable!() };
    assert_eq!(resume.as_deref(), Some("sess-a"));
    assert!(prompt.contains("Tabs or spaces?") && prompt.contains("spaces"));
    assert_eq!(w.task(1).await.status, TaskStatus::Done);
}

#[tokio::test]
async fn workers_cut_off_mid_turn_are_resumed_and_their_stale_permission_cards_expire() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .id("sess-b")
            .turn(|t| t.permission("Bash", json!({"command": "make release"})).hang())
            .turn(|t| t.end(report(Report::done("Released", Some("https://github.com/acme/app/releases/v1"))))),
    );
    w.model.will(vec![start_worker("Release", "/code/app", "Cut the release")]);
    w.say("cut a release").await;
    let card = w.the_card().await;

    let resumed = w.restart().await;
    assert_eq!(resumed, vec![TaskId(1)]);
    let expired = w.decision(card.id).await;
    assert_eq!(expired.answer.as_deref(), Some("expired"));
    assert_eq!(expired.answered_by, Some(AnsweredBy::Rule));
    assert!(w.prompts_to(1).await.last().unwrap().contains("monism restarted"));
    assert_eq!(w.task(1).await.status, TaskStatus::Done);
    assert!(w.messages().await.contains(&"Restarted. Resumed t1.".to_string()));
}

#[tokio::test]
async fn the_raw_log_only_ever_grows() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("A or B?", &["a", "b"], None))))
            .turn(|t| t.end(report(Report::done("ok", Some("ok"))))),
    );
    w.model.will(vec![start_worker("Job", "/code/app", "Do it")]);
    w.say("do it").await;
    let before = w.store.log_since(0).await.unwrap();
    w.restart().await;
    let card = w.the_card().await;
    w.answer(card.id, "a").await;
    let after = w.store.log_since(0).await.unwrap();
    assert_eq!(&after[..before.len()], &before[..], "earlier entries are never changed");
    assert!(after.len() > before.len());
}
