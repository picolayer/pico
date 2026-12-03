//! What the lead knows and may do in a step, and what happens when its actions fail.

use monism_agents::scripted::Script;
use monism_core::model::{ToolCall, tools};
use monism_core::testkit::*;
use serde_json::json;

/// `start_worker` with no repo: fails when there's no default repo either.
fn start_without_repo(title: &str) -> ToolCall {
    ToolCall::new(tools::START_WORKER, json!({"title": title, "instructions": "Report the status."}))
}

fn no_default_repo() -> monism_core::Config {
    let mut cfg = test_config();
    cfg.default_repo = None;
    cfg
}

#[tokio::test]
async fn a_reply_that_assumed_a_failed_action_is_dropped_and_the_lead_tries_again() {
    let mut w = World::with_config(no_default_repo()).await;
    w.model.will(vec![start_without_repo("Lenstica status"), reply("I've asked a worker to look.")]);
    w.model.will(vec![reply("Where does lenstica live?")]);
    w.say("what is the status of lenstica?").await;

    assert_eq!(w.messages().await, ["Where does lenstica live?"], "never the false claim");
    let retry = &w.model.requests()[1].context;
    assert!(retry.contains("YOUR LAST ATTEMPT AT THIS FAILED"), "{retry}");
    assert!(retry.contains("- failed: start worker: no repo given"), "{retry}");
    assert!(w.log_kinds().await.contains(&"lead_actions_failed".to_string()));
}

#[tokio::test]
async fn if_the_retry_fails_too_you_get_the_error_not_the_claim() {
    let mut w = World::with_config(no_default_repo()).await;
    w.model.will(vec![start_without_repo("Lenstica status"), reply("Started a worker.")]);
    w.model.will(vec![start_without_repo("Lenstica status"), reply("Started a worker.")]);
    w.say("what is the status of lenstica?").await;

    let said = w.messages().await;
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("Couldn't start worker: no repo given"), "{said:?}");
    assert_eq!(w.model.requests().len(), 2, "tried twice, no more");
}

#[tokio::test]
async fn the_retry_is_told_what_already_worked_so_it_isnt_repeated() {
    let mut w = World::with_config(no_default_repo()).await;
    w.model.will(vec![ask_user("Squash or merge?", &["squash", "merge"], None), start_without_repo("Land the PR")]);
    w.model.will(vec![reply("Waiting on your squash/merge call; then I'll start it.")]);
    w.say("land PR 42 and tidy up").await;

    let retry = &w.model.requests()[1].context;
    assert!(retry.contains("- already done, don't repeat: ask user"), "{retry}");
    assert_eq!(w.open_decisions().await.len(), 1, "the card from the first attempt stays");
}

#[tokio::test]
async fn the_lead_knows_the_projects_on_this_machine() {
    let code = tempfile::tempdir().unwrap();
    for repo in ["lenstica", "polythings/frost"] {
        std::fs::create_dir_all(code.path().join(repo).join(".git")).unwrap();
    }
    let mut cfg = test_config();
    cfg.code_dirs = Some(vec![code.path().display().to_string()]);
    let mut w = World::with_config(cfg).await;
    w.model.will(vec![reply("Looking.")]);
    w.say("what is the status of lenstica?").await;

    let context = w.model.last_request().unwrap().context;
    let lenstica = code.path().join("lenstica");
    let frost = code.path().join("polythings/frost");
    assert!(context.contains("PROJECTS (git repos on this machine)\n"), "{context}");
    assert!(context.contains(&format!("lenstica {}\n", lenstica.display())), "{context}");
    assert!(context.contains(&format!("polythings/frost {}\n", frost.display())), "{context}");
}

#[tokio::test]
async fn only_steps_you_started_may_look_at_your_files() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new().turn(|t| {
            t.end(report(monism_protocol::Report::needs_decision("Retry or skip?", &["retry", "skip"], None)))
        }),
    );
    w.model.will(vec![start_worker("Fix test", "/code", "Fix it")]);
    w.model.will(vec![recommend(1, "retry")]); // the worker's question goes to the lead for a pick
    w.say("fix the flaky test").await;

    let requests = w.model.requests();
    assert!(requests[0].may_read_files, "your message");
    let from_worker = requests.iter().skip(1).find(|r| r.message.is_none()).expect("a step the worker triggered");
    assert!(!from_worker.may_read_files, "a worker's report");
}
