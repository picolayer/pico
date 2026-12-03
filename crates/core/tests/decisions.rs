//! Decision cards: a question, options, the lead's pick, one answer, routed to the right worker.
//! The decision log means you're never asked the same thing twice (within the answer's scope).

use monism_agents::scripted::{Call, Script};
use monism_core::model::tools;
use monism_core::testkit::*;
use monism_protocol::*;

fn asks(question: &str, options: &[&str], pick: Option<&str>) -> serde_json::Value {
    report(Report::needs_decision(question, options, pick))
}

async fn world_with_question(pick: Option<&str>) -> World {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(asks("Retry the flaky call, or skip the test?", &["retry", "skip"], pick)))
            .turn(|t| t.end(report(Report::done("Added a retry around the call", Some("cargo test: 20/20 passed"))))),
    );
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.say("fix the flaky test").await;
    w
}

#[tokio::test]
async fn a_worker_question_becomes_a_card_with_its_options_and_pick() {
    let w = world_with_question(Some("retry")).await;
    let card = w.the_card().await;
    assert_eq!(card.question, "Retry the flaky call, or skip the test?");
    assert_eq!(card.options, vec!["retry", "skip"]);
    assert_eq!(card.recommendation.as_deref(), Some("retry"));
    assert_eq!(card.task_id, Some(TaskId(1)));
    assert_eq!(w.task(1).await.status, TaskStatus::AwaitingDecision);
    assert_eq!(w.brief().await.needs_you.len(), 1);
}

#[tokio::test]
async fn answering_routes_the_answer_back_to_the_same_worker() {
    let mut w = world_with_question(Some("retry")).await;
    let card = w.the_card().await;
    w.answer(card.id, "1").await;

    let prompts = w.prompts_to(1).await;
    assert_eq!(prompts.len(), 2);
    assert!(prompts[1].contains("Decision on \"Retry the flaky call, or skip the test?\": retry"), "{}", prompts[1]);
    assert!(w.open_decisions().await.is_empty());
    let task = w.task(1).await;
    assert_eq!(task.status, TaskStatus::Done);
    assert_eq!(task.proof.as_deref(), Some("cargo test: 20/20 passed"));
    let d = w.decision(card.id).await;
    assert_eq!((d.answer.as_deref(), d.answered_by), (Some("retry"), Some(AnsweredBy::Me)));
}

#[tokio::test]
async fn the_lead_recommends_when_the_worker_does_not() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(asks("Retry or skip?", &["retry", "skip"], None))));
    w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    w.model.will(vec![recommend(1, "retry")]);
    w.say("fix the flaky test").await;

    let card = w.the_card().await;
    assert_eq!(card.recommendation.as_deref(), Some("retry"));
    assert_eq!(card.recommendation_reason.as_deref(), Some("lower risk"));
    let req = w.model.last_request().unwrap();
    assert_eq!(req.tool_names(), vec![tools::UPDATE_SITUATION, tools::RECOMMEND]);
}

#[tokio::test]
async fn a_standing_answer_is_not_asked_twice() {
    let mut w = world_with_question(None).await;
    let card = w.the_card().await;
    w.answer_with(card.id, "retry", Some(Scope::Standing)).await;

    // Another worker, elsewhere, hits the same question (different punctuation).
    w.agents.push(
        Script::new()
            .turn(|t| t.end(asks("retry the flaky call or skip the test", &["retry", "skip"], None)))
            .turn(|t| t.end(report(Report::done("Retried", Some("ok"))))),
    );
    w.model.will(vec![start_worker("Fix other flaky test", "/code/billing", "Fix it")]);
    w.say("fix billing's flaky test too").await;

    assert!(w.open_decisions().await.is_empty(), "no new card");
    let auto = w.decision(card.id.get() + 1).await;
    assert_eq!(auto.answered_by, Some(AnsweredBy::DecisionLog));
    assert_eq!(auto.answer.as_deref(), Some("retry"));
    assert!(w.prompts_to(2).await[1].contains(": retry"));
    assert!(w.messages().await.iter().any(|m| m.contains("asked \"retry the flaky call or skip the test\" again")));
    assert_eq!(w.task(2).await.status, TaskStatus::Done);
}

#[tokio::test]
async fn a_one_off_answer_is_asked_again() {
    let mut w = world_with_question(None).await;
    let card = w.the_card().await;
    w.answer(card.id, "retry").await; // scope defaults to once

    w.agents
        .push(Script::new().turn(|t| t.end(asks("Retry the flaky call, or skip the test?", &["retry", "skip"], None))));
    w.model.will(vec![start_worker("Fix other flaky test", "/code/billing", "Fix it")]);
    w.say("fix billing's flaky test too").await;
    assert_eq!(w.open_decisions().await.len(), 1);
}

#[tokio::test]
async fn a_task_scoped_answer_applies_only_to_that_task() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(asks("Push to main?", &["yes", "no"], None)))
            .turn(|t| t.end(asks("Push to main?", &["yes", "no"], None)))
            .turn(|t| t.end(report(Report::done("Pushed", Some("ok"))))),
    );
    w.agents.push(Script::new().turn(|t| t.end(asks("Push to main?", &["yes", "no"], None))));
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    let first = w.the_card().await;
    w.answer_with(first.id, "yes", Some(Scope::Task)).await;
    // Same task asks again: answered from the log.
    assert!(w.open_decisions().await.is_empty());
    assert_eq!(w.task(1).await.status, TaskStatus::Done);

    // A different task asks: a card.
    w.model.will(vec![start_worker("B", "/code/b", "do b")]);
    w.say("do b").await;
    assert_eq!(w.the_card().await.task_id, Some(TaskId(2)));
}

#[tokio::test]
async fn the_lead_can_ask_and_gets_the_answer_back_with_full_tools() {
    let mut w = World::new().await;
    w.model.will(vec![ask_user(
        "Which repo is \"ingest\"?",
        &["/code/ingest", "/code/ingest-v2"],
        Some("/code/ingest-v2"),
    )]);
    w.say("fix the ingest flake").await;
    let card = w.the_card().await;
    assert_eq!(card.kind, DecisionKind::LeadQuestion);
    assert_eq!(card.recommendation.as_deref(), Some("/code/ingest-v2"));

    w.agents.push(Script::new().turn(|t| t.hang()));
    w.model.will(vec![start_worker("Fix ingest flake", "/code/ingest-v2", "Fix it")]);
    w.answer(card.id, "2").await;

    let req = w.model.last_request().unwrap();
    assert!(req.context.contains("ANSWER FROM ME to d1"));
    assert!(req.tool_names().contains(&tools::START_WORKER));
    assert_eq!(w.task(1).await.repo, "/code/ingest-v2");
}

#[tokio::test]
async fn a_free_form_answer_goes_to_the_worker_and_a_card_is_answered_once() {
    let mut w = world_with_question(None).await;
    let card = w.the_card().await;
    let err = w.core.answer(card.id, "3", None, None).await.unwrap_err();
    assert!(err.to_string().contains("no option 3"), "a wrong number is a typo: {err}");
    w.answer(card.id, "neither: quarantine the test and open an issue").await;
    let told = w.prompts_to(1).await.pop().unwrap();
    assert!(told.contains("neither: quarantine the test and open an issue"), "{told}");
    assert!(w.core.answer(card.id, "retry", None, None).await.unwrap_err().to_string().contains("already answered"));
    assert!(w.core.answer(DecisionId(999), "retry", None, None).await.is_err());
}

#[tokio::test]
async fn a_question_with_too_few_options_gets_continue_or_stop() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(asks("Should I keep going?", &[], None))));
    w.model.will(vec![start_worker("A", "/code/a", "do a")]);
    w.say("do a").await;
    assert_eq!(w.the_card().await.options, vec!["continue", "stop"]);
    assert!(w.agents.calls().iter().all(|c| !matches!(c, Call::Stop { .. })));
}
