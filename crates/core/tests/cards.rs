//! Cards: what the user sees instead of a transcript. Rules put up the obvious ones (finished,
//! blocked, failed); the lead adds, rewrites and dismisses the rest.

use monism_agents::scripted::Script;
use monism_core::testkit::*;
use monism_protocol::*;
use serde_json::json;

fn titles(cards: &[Card]) -> Vec<String> {
    cards.iter().map(|c| c.title.clone()).collect()
}

#[tokio::test]
async fn a_finished_task_puts_up_a_card_with_its_proof() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new().turn(|t| {
            t.end(report(Report::done("Bumped serde to 1.0.229", Some("https://github.com/acme/app/pull/43"))))
        }),
    );
    w.model.will(vec![start_worker("Bump serde", "/code/app", "Bump it")]);
    w.say("bump serde").await;

    let cards = w.brief().await.cards;
    assert_eq!(cards.len(), 1);
    let c = &cards[0];
    assert_eq!(
        (c.title.as_str(), c.tone, c.by, c.task_id),
        ("Bump serde", CardTone::Done, CardBy::Rule, Some(TaskId(1)))
    );
    assert_eq!(c.body.as_deref(), Some("Bumped serde to 1.0.229"));
    assert_eq!(c.links, ["https://github.com/acme/app/pull/43"]);
}

#[tokio::test]
async fn done_without_proof_is_flagged_on_its_card() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Updated the README", None)))));
    w.model.will(vec![start_worker("README refresh", "/code/app", "Refresh it")]);
    w.say("refresh the readme").await;
    let c = &w.brief().await.cards[0];
    assert_eq!(c.tone, CardTone::Info, "not shown as plain good news");
    assert_eq!(c.body.as_deref(), Some("Updated the README"));
    assert_eq!(c.facts, [Fact { label: "proof".into(), value: "none given".into(), tone: Some(FactTone::Warn) }]);
}

#[tokio::test]
async fn a_blocked_task_raises_an_alert_that_goes_when_it_moves_again() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::blocked("Can't reach staging", "Staging DB is down"))))
            .turn(|t| t.end(report(Report::done("Migrated", Some("migrate status: ok"))))),
    );
    w.model.will(vec![start_worker("Migrate staging", "/code/api", "Run migrations")]);
    w.say("migrate staging").await;

    let cards = w.brief().await.cards;
    assert_eq!(titles(&cards), ["Migrate staging: blocked"]);
    assert_eq!((cards[0].tone, cards[0].priority), (CardTone::Alert, Priority::P1));
    assert_eq!(cards[0].body.as_deref(), Some("Staging DB is down"));

    w.model.will(vec![message_worker(1, "The DB is back; try again.")]);
    w.say("staging db is back").await;
    let cards = w.brief().await.cards;
    assert_eq!(titles(&cards), ["Migrate staging"], "the blocker card went; the done card came");
    assert_eq!(cards[0].body.as_deref(), Some("Migrated"));
    let check = &cards[0].checks[0];
    assert_eq!(
        (check.status, check.summary.as_deref()),
        (CheckStatus::Pass, Some("migrate status: ok")),
        "text proof is a check"
    );
}

#[tokio::test]
async fn a_worker_that_dies_raises_an_alert() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("working").exit(Some(1))));
    w.model.will(vec![start_worker("Long job", "/code", "Do it")]);
    w.say("do the long job").await;
    let cards = w.brief().await.cards;
    assert_eq!(titles(&cards), ["Long job: failed"]);
    assert_eq!(cards[0].tone, CardTone::Alert);
}

#[tokio::test]
async fn a_dismissed_card_stays_away_until_something_new_happens() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::blocked("Can't reach staging", "DB down"))))
            .turn(|t| t.end(report(Report::blocked("Still can't reach staging", "DB still down")))),
    );
    w.model.will(vec![start_worker("Migrate staging", "/code/api", "Run migrations")]);
    w.say("migrate staging").await;
    let id = w.brief().await.cards[0].id;
    w.store.dismiss_card(id, t0()).await.unwrap();
    assert!(w.brief().await.cards.is_empty());

    w.model.will(vec![message_worker(1, "Try again.")]);
    w.say("try again").await;
    let cards = w.brief().await.cards;
    assert_eq!(cards.len(), 1, "blocked again: the card is back");
    assert_eq!((cards[0].id, cards[0].body.as_deref()), (id, Some("DB still down")));
}

#[tokio::test]
async fn the_lead_puts_up_rewrites_and_dismisses_its_own_cards() {
    let mut w = World::new().await;
    w.model.will(vec![
        show_card("Lenstica: looking into it", "A worker is checking the repo.", json!({})),
        reply("I'll put what I find on a card."),
    ]);
    w.say("what is the status of lenstica?").await;
    let cards = w.brief().await.cards;
    assert_eq!(titles(&cards), ["Lenstica: looking into it"]);
    assert_eq!((cards[0].by, cards[0].tone, cards[0].priority), (CardBy::Lead, CardTone::Info, Priority::P2));
    assert!(w.model.last_request().unwrap().tools.iter().any(|t| t.name == "show_card"));

    let id = cards[0].id.get();
    w.model.will(vec![show_card(
        "Lenstica: CI is red on main",
        "3 open PRs; the last green build was Tuesday.",
        json!({"card_id": id, "tone": "alert", "priority": "P1", "links": ["https://ci.example/lenstica"]}),
    )]);
    w.say("anything new on lenstica?").await;
    let cards = w.brief().await.cards;
    assert_eq!(titles(&cards), ["Lenstica: CI is red on main"], "rewritten, not added");
    assert_eq!((cards[0].tone, cards[0].priority, cards[0].links.len()), (CardTone::Alert, Priority::P1, 1));
    assert!(w.model.last_request().unwrap().context.contains(&format!("c{id} [P2 info, by lead]")), "it saw its card");

    w.model.will(vec![dismiss_card(id)]);
    w.say("ok, I fixed CI").await;
    assert!(w.brief().await.cards.is_empty());
}

fn status_report() -> Report {
    let mut r = Report::done("Lenstica is healthy; local main is behind", None);
    r.checks = vec![
        Check {
            name: "cargo test --workspace".into(),
            status: CheckStatus::Pass,
            summary: Some("228 passed, 0 failed".into()),
            detail: Some("$ cargo test --workspace\ntest result: ok. 228 passed; 0 failed".into()),
            url: None,
        },
        Check {
            name: "CI on main".into(),
            status: CheckStatus::Pass,
            summary: Some("success".into()),
            detail: None,
            url: Some("https://github.com/acme/lenstica/actions/runs/1".into()),
        },
    ];
    r.facts = vec![
        Fact { label: "CI on main".into(), value: "passing".into(), tone: Some(FactTone::Ok) },
        Fact { label: "behind origin".into(), value: "7 commits".into(), tone: Some(FactTone::Warn) },
    ];
    r.next = vec![
        NextStep {
            label: "Pull latest main".into(),
            instructions: Some("git pull --ff-only on main".into()),
            url: None,
        },
        NextStep {
            label: "Open PR #184".into(),
            instructions: None,
            url: Some("https://github.com/acme/lenstica/pull/184".into()),
        },
    ];
    r
}

#[tokio::test]
async fn a_report_becomes_facts_to_scan_and_next_steps_to_tap() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(status_report()))));
    w.model.will(vec![start_worker("Lenstica status", "/code/lenstica", "Report status")]);
    w.say("status of lenstica?").await;

    let c = &w.brief().await.cards[0];
    assert_eq!(c.body.as_deref(), Some("Lenstica is healthy; local main is behind"), "the headline, no prose");
    let facts: Vec<_> = c.facts.iter().map(|f| (f.label.as_str(), f.value.as_str(), f.tone)).collect();
    assert_eq!(
        facts,
        [("CI on main", "passing", Some(FactTone::Ok)), ("behind origin", "7 commits", Some(FactTone::Warn)),]
    );
    assert_eq!(c.tone, CardTone::Done, "checks count as proof");
    assert_eq!(c.checks.iter().map(|k| k.name.as_str()).collect::<Vec<_>>(), ["cargo test --workspace", "CI on main"]);
    assert!(c.checks[0].detail.as_deref().unwrap().starts_with("$ cargo test"), "the evidence, for when you open it");
    assert_eq!(c.actions.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(), ["Pull latest main", "Open PR #184"]);
}

#[tokio::test]
async fn tapping_a_next_step_starts_it_in_the_same_repo_without_asking_the_model() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(status_report()))));
    w.agents.push(Script::new().turn(|t| t.text("pulling").hang()));
    w.model.will(vec![start_worker("Lenstica status", "/code/lenstica", "Report status")]);
    w.say("status of lenstica?").await;
    let card = w.brief().await.cards[0].clone();
    let steps_before = w.model.requests().len();

    let (signal, _) = monism_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;

    let pull = w.task(2).await;
    assert_eq!((pull.title.as_str(), pull.repo.as_str()), ("Pull latest main", "/code/lenstica"));
    assert_eq!(pull.signal_id, Some(signal.id), "linked to your tap, for the chip under it");
    assert!(w.prompts_to(2).await[0].contains("git pull --ff-only on main"));
    assert!(w.prompts_to(2).await[0].contains("Lenstica is healthy"), "the card is the context");
    assert_eq!(w.model.requests().len(), steps_before, "no model call");
    assert_eq!(w.messages().await.last().map(String::as_str), Some("On it."));
}

#[tokio::test]
async fn a_step_that_is_a_link_or_out_of_range_is_not_started() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(status_report()))));
    w.model.will(vec![start_worker("Lenstica status", "/code/lenstica", "Report status")]);
    w.say("status of lenstica?").await;
    let card = w.brief().await.cards[0].id;
    let err = |r: Result<_, monism_core::intake::IntakeError>| r.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(err(monism_core::intake::act(&w.store, t0(), card, 1).await).contains("a link to open"));
    assert!(err(monism_core::intake::act(&w.store, t0(), card, 5).await).contains("has 2 next steps"));
    assert!(err(monism_core::intake::act(&w.store, t0(), CardId(99), 0).await).contains("no card c99"));
}
