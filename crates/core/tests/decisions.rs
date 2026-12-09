//! Decision cards: a question, options, the lead's pick, one answer, routed to the right worker.
//! The decision log means you're never asked the same thing twice (within the answer's scope).

use pico_agents::scripted::{Call, Script};
use pico_core::Clock as _;
use pico_core::model::tools;
use pico_core::testkit::*;
use pico_protocol::*;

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

/// The CLA question, the way a worker should bring it: why it's needed, and each option laid out.
fn cla_question() -> Report {
    let choice = |option: &str, does: &str, pros: &[&str], cons: &[&str]| Choice {
        option: option.into(),
        does: does.into(),
        pros: pros.iter().map(|s| (*s).to_string()).collect(),
        cons: cons.iter().map(|s| (*s).to_string()).collect(),
        one_way: false,
    };
    Report {
        context: Some(
            "CLA is the bot that asks outside contributors to sign the contributor agreement. A repo admin \
             disabled its workflow on Dec 2, so every PR waits on it."
                .into(),
        ),
        choices: vec![
            choice("Re-enable it", "Turns the CLA workflow back on", &["unblocks #518 and #519"], &[]),
            // Agents don't always match an option's case, or stick to the options.
            choice(
                "stop requiring it",
                "Makes the check optional",
                &["nothing waits"],
                &["outside PRs merge unsigned"],
            ),
            choice("Ask legal", "Not an option", &[], &[]),
        ],
        recommendation: Some("Re-enable it — the outage was by hand, not a bug".into()),
        ..Report::needs_decision(
            "Turn the CLA bot back on?",
            &["Re-enable it", "Stop requiring it"],
            Some("Re-enable it"),
        )
    }
}

async fn world_with_cla_question() -> World {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.text("The CLA workflow shows disabled_manually since Dec 2").end(report(cla_question())))
            .turn(|t| t.end(report(Report::done("CLA is back on", Some("https://github.com/acme/lines/pull/518"))))),
    );
    w.model.will(vec![start_worker("Watch PR #518's CI", "/code/lines", "Get #518 merged")]);
    w.say("get 518 merged").await;
    w
}

#[tokio::test]
async fn a_decision_comes_with_why_it_is_needed_and_each_option_laid_out() {
    let w = world_with_cla_question().await;
    let card = w.the_card().await;
    assert!(card.context.as_deref().unwrap().contains("A repo admin disabled its workflow on Dec 2"));
    let laid_out: Vec<(&str, &str)> = card.choices.iter().map(|c| (c.option.as_str(), c.does.as_str())).collect();
    assert_eq!(
        laid_out,
        vec![("Re-enable it", "Turns the CLA workflow back on"), ("Stop requiring it", "Makes the check optional")]
    );
    assert_eq!(card.recommendation.as_deref(), Some("Re-enable it"));
    assert_eq!(card.recommendation_reason.as_deref(), Some("the outage was by hand, not a bug"));
    let shown = &w.brief().await.needs_you[0];
    assert_eq!((shown.context.clone(), shown.choices.clone()), (card.context.clone(), card.choices.clone()));
}

#[tokio::test]
async fn a_question_about_a_decision_is_answered_from_everything_known_and_kept_with_it() {
    let mut w = world_with_cla_question().await;
    let card = w.the_card().await;
    let (_, i) = w.store.ask_about(card.id, "what is CLA?", w.clock.now()).await.unwrap();
    w.model.will_answer("The bot that asks outside contributors to sign the agreement before a PR merges.");
    pico_core::discuss::answer(&w.store, &w.model, &w.clock, card.id, i).await.unwrap();

    let d = w.decision(card.id).await;
    assert_eq!(
        d.asked[0].answer.as_deref(),
        Some("The bot that asks outside contributors to sign the agreement before a PR merges.")
    );
    assert!(d.is_open(), "asking isn't deciding");
    assert_eq!(w.prompts_to(1).await.len(), 1, "the worker wasn't disturbed");

    // It was given the decision laid out, the work behind it, and what the worker did.
    let asked = &w.model.questions()[0];
    for part in [
        "Question: Turn the CLA bot back on?",
        "Why: CLA is the bot",
        "1. Re-enable it (recommended: the outage was by hand, not a bug)",
        "   + unblocks #518 and #519",
        "   - outside PRs merge unsigned",
        "TASK t1 \"Watch PR #518's CI\"",
        "said: The CLA workflow shows disabled_manually since Dec 2",
    ] {
        assert!(asked.context.contains(part), "missing {part:?} in:\n{}", asked.context);
    }
    assert!(asked.context.ends_with("THE QUESTION\nwhat is CLA?\n"), "{}", asked.context);
    assert_eq!(asked.cwd.as_deref(), Some(std::path::Path::new("/code/lines")));

    // A follow-up sees the earlier answer.
    let (_, j) = w.store.ask_about(card.id, "who disabled it?", w.clock.now()).await.unwrap();
    w.model.will_answer("A repo admin, by hand: the workflow says disabled_manually.");
    pico_core::discuss::answer(&w.store, &w.model, &w.clock, card.id, j).await.unwrap();
    assert!(w.model.questions()[1].context.contains("Q: what is CLA?\nA: The bot that asks"));

    // Deciding tells the worker what the user wanted to know first.
    w.answer(card.id, "1").await;
    let told = &w.prompts_to(1).await[1];
    assert!(told.contains(": Re-enable it"), "{told}");
    assert!(told.contains("they asked first: \"what is CLA?\", \"who disabled it?\""), "{told}");
}

#[tokio::test]
async fn a_question_that_cannot_be_answered_says_why() {
    let w = world_with_cla_question().await;
    let card = w.the_card().await;
    let (_, i) = w.store.ask_about(card.id, "what is CLA?", w.clock.now()).await.unwrap();
    w.model.will_run_out_answering();
    pico_core::discuss::answer(&w.store, &w.model, &w.clock, card.id, i).await.unwrap();
    let asked = &w.decision(card.id).await.asked[0];
    assert_eq!(asked.answer, None);
    assert!(asked.error.as_deref().unwrap().starts_with("Out of usage"), "{asked:?}");
}

#[tokio::test]
async fn the_same_work_asking_again_updates_its_question_instead_of_adding_one() {
    let mut w = World::new().await;
    let ask = |context: &str| {
        let mut r =
            Report::needs_decision("Roll the fix out to all VPN users?", &["roll out", "wait"], Some("roll out"));
        r.context = Some(context.into());
        report(r)
    };
    let (first, second) = (ask("The drop hits all 31 users."), ask("Still holding after 66 minutes."));
    w.agents.push(Script::new().turn(move |t| t.end(first)).turn(move |t| t.end(second)));
    w.model.will(vec![start_worker("Diagnose slow VPN", "/code/vpn", "Diagnose")]);
    w.say("why is the vpn slow?").await;
    let d = w.the_card().await;

    // It woke up (a check it left running finished) and asked the same again.
    w.model.will(vec![message_worker(1, "is it still holding?")]);
    w.say("is the fix still holding?").await;
    let brief = w.brief().await;
    assert_eq!(brief.needs_you.len(), 1, "one question");
    assert_eq!(brief.needs_you[0].decision_id, d.id, "the same card");
    assert_eq!(brief.needs_you[0].context.as_deref(), Some("Still holding after 66 minutes."), "in its newest words");
}

#[tokio::test]
async fn one_answer_settles_the_same_question_asked_twice_before() {
    let w = world_with_question(Some("retry")).await;
    let first = w.the_card().await;
    // As it was before one question per task: the same one, twice.
    let task = w.task(1).await;
    let again = pico_store::NewDecision::for_task(
        &task,
        DecisionKind::WorkerQuestion,
        first.question.clone(),
        first.options.clone(),
    );
    let second = w.store.insert_decision(&again, t0()).await.unwrap();
    assert_eq!(w.brief().await.needs_you.len(), 1, "shown once: the newest");
    assert_eq!(w.brief().await.needs_you[0].decision_id, second.id);

    pico_core::intake::answer(&w.store, t0(), second.id, "retry", None, None).await.unwrap();
    let older = w.store.decision(first.id).await.unwrap();
    assert_eq!(older.answer.as_deref(), Some("retry"));
    assert_eq!(older.reason.as_deref(), Some(format!("same as {}", second.id).as_str()));
    assert!(w.store.open_decisions().await.unwrap().is_empty());
}

#[tokio::test]
async fn history_says_what_you_chose() {
    let mut w = world_with_question(Some("retry")).await;
    let card = w.the_card().await;
    w.answer(card.id, "retry").await;
    let history = pico_core::history::build(&w.store, 10).await.unwrap();
    let d = history.iter().find(|h| h.key == format!("d{}", card.id.get())).unwrap();
    assert_eq!((d.title.as_str(), d.outcome.as_str()), ("Retry the flaky call, or skip the test?", "Chose “retry”"));
    // Its project (its task's repo), so you can tell where it was and find it by it.
    assert!(d.project.is_some(), "a decision from work in a repo has its project");
}
