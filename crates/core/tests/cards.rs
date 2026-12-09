//! Cards: what the user sees instead of a transcript. Rules put up the obvious ones (finished,
//! blocked, failed); the lead adds, rewrites and dismisses the rest.

use pico_agents::scripted::Script;
use pico_core::testkit::*;
use pico_protocol::*;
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

#[tokio::test]
async fn cards_about_the_same_thing_fold_into_one() {
    let mut w = World::new().await;
    w.model.will(vec![
        show_card("GH-26050 turbine rows finding", "172 rows are cumulative readings.", json!({"priority": "P1"})),
        show_card(
            "Update for Adil on 26050",
            "Asks the account how the pumper reads the meters.",
            json!({"links": ["https://github.com/acme/app/issues/26050"]}),
        ),
    ]);
    w.say("look into 26050 and tell Adil").await;
    let cards = w.brief().await.cards;
    assert_eq!(cards.len(), 2);
    let (finding, update) = (cards[0].id, cards[1].id);
    // It sees what each card is about, and is told to keep one card per thing.
    let request = w.model.last_request().unwrap();
    assert!(request.tools.iter().any(|t| t.name == "merge_cards"));
    assert!(request.system.contains("One card per thing"));

    w.model.will(vec![merge_cards(finding.get(), &[update.get()], "26050: bad turbine rows, update for Adil")]);
    w.say("those are the same thing").await;
    let cards = w.brief().await.cards;
    assert_eq!(titles(&cards), ["26050: bad turbine rows, update for Adil"], "one card");
    let c = &cards[0];
    assert_eq!((c.id, c.priority), (finding, Priority::P1), "the card kept, as urgent as the most urgent");
    assert_eq!(c.links, ["https://github.com/acme/app/issues/26050"], "with what the other had");
    assert_eq!(c.merged, [MergedCard { id: update, title: "Update for Adil on 26050".into() }], "and says so");

    // A card that's gone can't be folded in, and the step says why.
    w.model.will(vec![merge_cards(finding.get(), &[update.get()], "Again")]);
    w.say("merge them again").await;
    assert_eq!(titles(&w.brief().await.cards), ["26050: bad turbine rows, update for Adil"]);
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
            fix: None,
        },
        Check {
            name: "CI on main".into(),
            status: CheckStatus::Pass,
            summary: Some("success".into()),
            detail: None,
            url: Some("https://github.com/acme/lenstica/actions/runs/1".into()),
            fix: None,
        },
    ];
    r.facts = vec![
        Fact { label: "CI on main".into(), value: "passing".into(), tone: Some(FactTone::Ok) },
        Fact { label: "behind origin".into(), value: "7 commits".into(), tone: Some(FactTone::Warn) },
    ];
    r.next = vec![
        NextStep {
            label: "Pull latest main".into(),
            detail: None,
            instructions: Some("git pull --ff-only on main".into()),
            url: None,
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
        NextStep {
            label: "Open PR #184".into(),
            detail: None,
            instructions: None,
            url: Some("https://github.com/acme/lenstica/pull/184".into()),
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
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

    let (signal, _) = pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;

    let pull = w.task(2).await;
    assert_eq!((pull.title.as_str(), pull.repo.as_str()), ("Pull latest main", "/code/lenstica"));
    assert_eq!(pull.signal_id, Some(signal.id), "linked to your tap, for the chip under it");
    assert!(w.prompts_to(2).await[0].contains("git pull --ff-only on main"));
    assert!(w.prompts_to(2).await[0].contains("Lenstica is healthy"), "the card is the context");
    assert_eq!(w.model.requests().len(), steps_before, "no model call");
    assert_eq!(w.messages().await.last().map(String::as_str), Some("On it."));
    assert!(w.brief().await.cards.iter().all(|c| c.id != card.id), "you've decided: the card goes");
    let history = pico_core::history::build(&w.store, 10).await.unwrap();
    assert_eq!(history[0].outcome, "Started “Pull latest main”");
}

#[tokio::test]
async fn a_card_the_lead_keeps_stays_up_after_you_act_on_it() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("rolling back").hang()));
    w.model.will(vec![show_card(
        "Production is down",
        "502s on every route since 14:02",
        json!({"tone": "alert", "priority": "P0", "keep": true,
               "actions": [{"label": "Roll back", "detail": "redeploy yesterday's build",
                            "instructions": "Roll back to the previous deploy"}]}),
    )]);
    w.say("is prod ok?").await;
    let card = w.brief().await.cards[0].clone();
    assert!(card.keep);
    assert_eq!(card.actions[0].detail.as_deref(), Some("redeploy yesterday's build"));

    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;

    assert_eq!(titles(&w.brief().await.cards), ["Production is down"], "still critical: it stays");
}

#[tokio::test]
async fn a_step_that_is_a_link_or_out_of_range_is_not_started() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(status_report()))));
    w.model.will(vec![start_worker("Lenstica status", "/code/lenstica", "Report status")]);
    w.say("status of lenstica?").await;
    let card = w.brief().await.cards[0].id;
    let err = |r: Result<_, pico_core::intake::IntakeError>| r.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(err(pico_core::intake::act(&w.store, t0(), card, 1).await).contains("a link to open"));
    assert!(err(pico_core::intake::act(&w.store, t0(), card, 5).await).contains("has 2 next steps"));
    assert!(err(pico_core::intake::act(&w.store, t0(), CardId(99), 0).await).contains("no card c99"));
}

#[tokio::test]
async fn cards_and_questions_say_which_project_they_are_about() {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Bumped serde", None)))));
    w.agents.push(
        Script::new().turn(|t| t.end(report(Report::needs_decision("Squash or merge?", &["squash", "merge"], None)))),
    );
    w.model.will(vec![start_worker("Bump serde", "/code/polythings/frost", "Bump it")]);
    w.say("bump serde in frost").await;
    w.model.will(vec![start_worker("Land PR", "/code/lenstica", "Land it")]);
    w.say("land the PR in lenstica").await;
    w.model.will(vec![show_card(
        "Checkout is down",
        "502s since 14:02",
        json!({"project": "production", "priority": "P0"}),
    )]);
    w.say("is checkout ok?").await;

    let brief = w.brief().await;
    let cards: Vec<_> = brief.cards.iter().map(|c| (c.title.as_str(), c.project.as_deref())).collect();
    assert_eq!(cards, [("Checkout is down", Some("production")), ("Bump serde", Some("frost"))]);
    assert_eq!(brief.needs_you[0].project.as_deref(), Some("lenstica"));
}

#[tokio::test]
async fn side_projects_rank_a_step_below_main_work() {
    let mut cfg = test_config();
    cfg.main_projects = vec!["monorepo".into()];
    let mut w = World::with_config(cfg).await;
    w.agents.push(Script::new().turn(|t| t.end(report(Report::blocked("Needs a token", "you")))));
    w.agents.push(Script::new().turn(|t| t.end(report(Report::blocked("Needs a token", "you")))));
    w.model.will(vec![start_worker("Deploy side thing", "/code/toy", "Deploy")]);
    w.say("deploy toy").await;
    w.model.will(vec![start_worker("Deploy main thing", "/code/monorepo", "Deploy")]);
    w.say("deploy monorepo").await;

    let ranks: Vec<_> = w.brief().await.cards.iter().map(|c| (c.title.clone(), c.priority)).collect();
    assert_eq!(
        ranks,
        [
            ("Deploy main thing: blocked".to_string(), Priority::P1),
            ("Deploy side thing: blocked".to_string(), Priority::P2)
        ]
    );
}

fn step(label: &str, project: Option<&str>) -> NextStep {
    NextStep {
        label: label.into(),
        detail: Some(format!("{label}, because")),
        instructions: Some(format!("{label}.")),
        url: None,
        after: None,
        continue_on: None,
        project: project.map(Into::into),
        run: None,
        taken: None,
    }
}

#[tokio::test]
async fn a_follow_up_in_another_project_is_its_own_card_saying_where_it_came_from() {
    let mut w = World::new().await;
    let mut r = Report::done("Most active: app and the monorepo", Some("git log per repo"));
    r.next = vec![step("Pull latest main", None), step("Triage stale monorepo PRs", Some("/code/monorepo"))];
    r.refs = vec!["https://github.com/acme/app/pull/43".into()];
    w.agents.push(Script::new().turn(|t| t.end(report(r))));
    w.model.will(vec![start_worker("What am I working on", "/code/app", "Look")]);
    w.say("what am I working on").await;

    let cards = w.brief().await.cards;
    let result = cards.iter().find(|c| c.title == "What am I working on").unwrap();
    let labels: Vec<&str> = result.actions.iter().map(|a| a.label.as_str()).collect();
    assert_eq!(labels, ["Pull latest main"], "only steps about this card stay on it");
    assert_eq!(result.refs.iter().map(|r| (r.kind, r.id.as_str())).collect::<Vec<_>>(), [(RefKind::Pr, "#43")]);

    let finding = cards.iter().find(|c| c.title == "Triage stale monorepo PRs").expect("a card of its own");
    assert_eq!(finding.project.as_deref(), Some("monorepo"));
    assert_eq!(finding.origin.as_deref(), Some("What am I working on"));
    assert_eq!((finding.task_id, finding.actions.len()), (Some(TaskId(1)), 1));

    // Started from there, it runs in that project.
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Closed 3 stale PRs", Some("gh pr list: 0"))))));
    pico_core::intake::act(&w.store, t0(), finding.id, 0).await.unwrap();
    w.settle().await;
    assert_eq!(w.task(2).await.repo, "/code/monorepo");
}

#[tokio::test]
async fn separate_things_work_turns_up_are_a_card_each_not_steps_on_its_card() {
    let mut w = World::new().await;
    let mut r = Report::done("12 open Slack items; 2 promises not kept", Some("Slack search"));
    r.next = vec![step("Look again next week", None)];
    r.separate = vec![step("Check the Shock Score aggregate for Louis", None), step("Send Seb the OIDC numbers", None)];
    w.agents.push(Script::new().turn(|t| t.end(report(r))));
    w.model.will(vec![start_worker("Find Slack items I missed", "/code/app", "Look")]);
    w.say("find Slack items I missed or never returned to").await;

    let cards = w.brief().await.cards;
    let result = cards.iter().find(|c| c.title == "Find Slack items I missed").unwrap();
    let labels: Vec<&str> = result.actions.iter().map(|a| a.label.as_str()).collect();
    assert_eq!(labels, ["Look again next week"], "the work's own follow-ups only");
    for title in ["Check the Shock Score aggregate for Louis", "Send Seb the OIDC numbers"] {
        let card = cards.iter().find(|c| c.title == title).expect("a card of its own");
        assert_eq!(card.project.as_deref(), Some("app"), "in the work's project");
        assert_eq!(card.origin.as_deref(), Some("Find Slack items I missed"));
        assert_eq!(card.actions.len(), 1, "its one step");
    }
}

#[tokio::test]
async fn a_next_step_that_later_work_already_did_shows_as_done() {
    let mut w = World::new().await;
    let mut r = Report::done("Pico has a lot of uncommitted work", Some("git status"));
    r.next = vec![step("Back up Pico", None), step("Pull latest main", None)];
    w.agents.push(Script::new().turn(|t| t.end(report(r))));
    w.model.will(vec![start_worker("What am I working on", "/code/app", "Look")]);
    w.say("what am I working on").await;

    w.clock.advance_minutes(5);
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Backed up", Some("git push: ok"))))));
    w.model.will(vec![start_worker("Back up Pico.", "/code/pico", "Push it")]);
    w.say("back up Pico").await;

    let card = w.brief().await.cards.into_iter().find(|c| c.title == "What am I working on").unwrap();
    let taken = card.actions[0].taken.as_ref().expect("marked as taken");
    assert_eq!((taken.task_id, taken.status), (TaskId(2), TaskStatus::Done));
    assert!(card.actions[1].taken.is_none());
}

#[tokio::test]
async fn work_run_in_a_whole_code_folder_takes_the_project_it_names() {
    let code = tempfile::tempdir().unwrap();
    for repo in ["pico", "lines"] {
        std::fs::create_dir_all(code.path().join(repo).join(".git")).unwrap();
    }
    let mut cfg = test_config();
    cfg.code_dirs = Some(vec![code.path().display().to_string()]);
    let mut w = World::with_config(cfg).await;
    let done = Report::done("main is now the default branch of picolayer/pico", Some("gh repo view: main"));
    w.agents.push(Script::new().turn(|t| t.end(report(done))));
    // `/code` holds every project: the task itself isn't in one.
    w.model.will(vec![start_worker("Make main the default branch", "/code", "Do it")]);
    w.say("make main the default branch").await;
    let card = w.brief().await.cards.into_iter().next().unwrap();
    assert_eq!(card.project.as_deref(), Some("pico"));
}

#[tokio::test]
async fn what_the_work_made_to_read_is_on_its_card_its_write_up_first() {
    let mut w = World::new().await;
    let writeup = format!(
        "# T3 Code: what it is and how you could use it\n\nT3 Code is a control plane for coding agents.\n\n{}",
        "- It runs Claude Code and Codex threads in worktrees.\n".repeat(20)
    );
    let mut done = Report::done("Read all 59 T3 Code doc pages", Some("read every page"));
    done.artifacts = vec![
        Artifact { title: "Adoption notes".into(), text: None, path: Some("/tmp/t3/notes.md".into()), url: None },
        Artifact { title: "Docs".into(), text: None, path: None, url: Some("https://t3.codes/docs".into()) },
        // Not somewhere the user can open: left out.
        Artifact { title: "Somewhere".into(), text: None, path: Some("notes.md".into()), url: None },
    ];
    w.agents.push(Script::new().turn(move |t| t.end_after(&writeup, report(done))));
    w.model.will(vec![start_worker("Explain T3 Code", "/code/pico", "Explain t3.codes")]);
    w.say("explain t3.codes").await;

    let card = w.store.open_cards().await.unwrap().into_iter().find(|c| c.task_id == Some(TaskId(1))).unwrap();
    let titles: Vec<&str> = card.artifacts.iter().map(|a| a.title.as_str()).collect();
    assert_eq!(titles, vec!["T3 Code: what it is and how you could use it", "Adoption notes", "Docs"]);
    assert!(card.artifacts[0].text.as_deref().unwrap().contains("control plane for coding agents"));
    assert_eq!(card.artifacts[1].path.as_deref(), Some("/tmp/t3/notes.md"));
}

#[tokio::test]
async fn a_short_final_message_is_not_a_write_up() {
    let mut w = World::new().await;
    w.agents
        .push(Script::new().turn(|t| t.end_after("Done, PR is up.", report(Report::done("Bumped serde", Some("ok"))))));
    w.model.will(vec![start_worker("Bump serde", "/code/app", "Bump it")]);
    w.say("bump serde").await;
    let card = w.store.open_cards().await.unwrap().into_iter().find(|c| c.task_id == Some(TaskId(1))).unwrap();
    assert!(card.artifacts.is_empty());
}

#[tokio::test]
async fn a_task_keeps_what_it_makes_in_a_folder_of_its_own_not_tmp() {
    let work = tempfile::tempdir().unwrap();
    let mut cfg = test_config();
    cfg.worker.work_dir = Some(work.path().to_path_buf());
    let mut w = World::with_config(cfg).await;
    let writeup = format!("# Slack complaints\n\n{}", "Three people said the app hangs on login.\n".repeat(20));
    w.agents.push(
        Script::new().turn(move |t| t.end_after(&writeup, report(Report::done("Wrote it up", Some("read them"))))),
    );
    w.model.will(vec![start_worker("Summarise Slack complaints", "/code/app", "Look")]);
    w.say("what are people complaining about on slack").await;

    // The write-up is kept as a file in the task's folder, so it opens in a window and stays.
    let card = w.store.open_cards().await.unwrap().into_iter().find(|c| c.task_id == Some(TaskId(1))).unwrap();
    let path = card.artifacts[0].path.clone().expect("kept as a file");
    let folder = work.path().join("t1-summarise-slack-complaints");
    assert_eq!(path, folder.join("slack-complaints.md").display().to_string());
    assert!(std::fs::read_to_string(&path).unwrap().contains("hangs on login"));
    // The worker's folder was made before it started (it's told where, as $PICO_WORK).
    assert!(folder.is_dir());
}

#[tokio::test]
async fn a_card_put_up_before_write_ups_were_kept_gets_its_write_up_back_on_restart() {
    let mut w = World::new().await;
    let writeup = format!("# Findings\n\n{}", "The queue backs up when the camera uploads spike.\n".repeat(20));
    w.agents
        .push(Script::new().turn(move |t| t.end_after(&writeup, report(Report::done("Found it", Some("read logs"))))));
    w.model.will(vec![start_worker("Investigate SQS backlog", "/code/app", "Look into it")]);
    w.say("why is the queue backed up").await;
    let card = w.store.open_cards().await.unwrap().into_iter().find(|c| c.task_id == Some(TaskId(1))).unwrap();
    w.store.set_card_artifacts(card.id, &[]).await.unwrap(); // as before the change

    w.core.recover().await.unwrap();
    let card = w.store.card(card.id).await.unwrap();
    assert_eq!(card.artifacts.len(), 1);
    assert_eq!(card.artifacts[0].title, "Findings");
    assert!(card.artifacts[0].text.as_deref().unwrap().contains("camera uploads spike"));
}

#[tokio::test]
async fn a_step_for_after_something_happens_watches_for_it_instead_of_starting_now() {
    let mut w = World::new().await;
    w.model.will(vec![start_worker("Resolve the queue incident", "/code/monorepo", "Look")]);
    let mut r = Report::done("The fix isn't on main yet", Some("no promotion PR"));
    r.next = vec![NextStep {
        label: "Recheck after promotion".into(),
        detail: Some("confirm the queue age drops".into()),
        instructions: Some("Confirm the GH-21984 fix deployed and the queue age is under 96 h.".into()),
        url: None,
        after: Some("a promotion PR for GH-21984 merges into main".into()),
        continue_on: None,
        project: None,
        run: None,
        taken: None,
    }];
    w.agents.push(Script::new().turn(move |t| t.end(report(r))));
    w.say("resolve the incident once the fix is on main").await;
    let card = w.brief().await.cards[0].clone();

    pico_core::intake::act(&w.store, t0(), card.id, 0).await.unwrap();
    w.settle().await;
    assert_eq!(w.store.tasks().await.unwrap().len(), 1, "nothing started now: it would only find it hasn't happened");
    assert_eq!(
        w.messages().await.last().map(String::as_str),
        Some("Watching for a promotion PR for GH-21984 merges into main; then recheck after promotion.")
    );
    let later = w.brief().await.later;
    assert_eq!(later.len(), 1);
    assert!(later[0].title.starts_with("Watch for: a promotion PR for GH-21984 merges into main."));

    // Half an hour on, the lead looks, and may start it (it's Pico's own step: trusted).
    w.model.will(vec![]);
    w.advance_minutes(31).await;
    let req = w.model.last_request().unwrap();
    assert!(
        req.context.contains("start_worker in /code/monorepo titled \"Recheck after promotion\""),
        "{}",
        req.context
    );
    assert!(req.tool_names().contains(&pico_core::model::tools::START_WORKER));
}

#[tokio::test]
async fn a_card_opened_anywhere_is_opened_everywhere() {
    let mut w = World::new().await;
    w.model.will(vec![show_card("Staging is slow", "p95 doubled", serde_json::json!({}))]);
    w.say("watch staging").await;
    let card = w.brief().await.cards.remove(0);
    assert!(w.brief().await.opened.is_empty(), "new everywhere");
    let key = format!("c{}", card.id.get());
    assert!(pico_core::brief::mark_opened(&w.store, &key).await.unwrap());
    assert!(!pico_core::brief::mark_opened(&w.store, &key).await.unwrap(), "known already");
    assert_eq!(w.brief().await.opened, vec![key]);
    w.store.dismiss_card(card.id, pico_core::Clock::now(&w.clock)).await.unwrap();
    assert!(w.brief().await.opened.is_empty(), "only what's up");
}
