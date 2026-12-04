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
    cfg.main_projects = vec!["lenstica".into()];
    let mut w = World::with_config(cfg).await;
    w.model.will(vec![reply("Looking.")]);
    w.say("what is the status of lenstica?").await;

    let context = w.model.last_request().unwrap().context;
    let lenstica = code.path().join("lenstica");
    let frost = code.path().join("polythings/frost");
    assert!(
        context
            .contains("PROJECTS (git repos on this machine: the name to use, its path, when it was last worked on)\n"),
        "{context}"
    );
    // Each by one short name (as its cards show it); which is main work, and how recently each
    // was touched, so the lead can rank by it.
    assert!(context.contains(&format!("lenstica {} main active ", lenstica.display())), "{context}");
    assert!(context.contains(&format!("frost {} side active ", frost.display())), "{context}");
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

#[tokio::test]
async fn an_answer_with_a_tree_is_a_card_that_answers_your_message() {
    let mut w = World::new().await;
    w.model.will(vec![ToolCall::new(
        tools::REPLY,
        json!({"text": "13 git repos in ~/Developer", "visual": {"type": "tree", "rows": [
            {"depth": 0, "label": "~/Developer"},
            {"depth": 1, "label": "lenstica", "note": "git repo"},
            {"depth": 1, "label": "polythings"},
            {"depth": 2, "label": "frost", "note": "git repo"}
        ]}}),
    )]);
    w.say("how many projects do I have?").await;

    assert!(w.messages().await.is_empty(), "not a line above the prompt");
    let card = w.brief().await.cards.pop().expect("a card");
    assert_eq!(card.title, "13 git repos in ~/Developer");
    assert_eq!(card.signal_id, Some(monism_protocol::SignalId(1)), "it answers your message");
    let Some(monism_protocol::Visual::Tree { rows }) = card.visual else { panic!("no tree: {card:?}") };
    assert_eq!(
        rows.iter().map(|r| (r.depth, r.label.as_str())).collect::<Vec<_>>(),
        [(0, "~/Developer"), (1, "lenstica"), (1, "polythings"), (2, "frost")]
    );
    assert!(
        w.model
            .last_request()
            .unwrap()
            .tools
            .iter()
            .any(|t| t.name == "reply" && t.input_schema.to_string().contains("\"tree\""))
    );
}

#[tokio::test]
async fn short_replies_stay_lines_and_long_ones_become_cards() {
    let mut w = World::new().await;
    w.model.will(vec![reply("On it.")]);
    w.say("fix the flaky test").await;
    w.model.will(vec![reply(
        "Polythings is an IoT platform at the design stage. Only the site and a console prototype are built so far; \
         the rest is specs and research.",
    )]);
    w.say("what's in polythings?").await;

    assert_eq!(w.messages().await, ["On it."]);
    let card = w.brief().await.cards.pop().unwrap();
    assert_eq!(card.title, "Polythings is an IoT platform at the design stage.");
    assert!(card.body.unwrap().starts_with("Only the site"));
}

/// A model that reads a file mid-step (as the Claude Code lead does), then starts a worker.
struct ReadingModel;

#[async_trait::async_trait]
impl monism_core::LeadModel for ReadingModel {
    async fn step(
        &self,
        req: &monism_core::model::LeadRequest,
    ) -> Result<monism_core::model::LeadResponse, monism_core::model::ModelError> {
        req.progress.report(monism_core::model::ToolUsed {
            name: "Read".into(),
            input: json!({"file_path": "/code/lenstica/README.md"}),
        });
        Ok(monism_core::model::LeadResponse::calls(vec![start_worker("Lenstica status", "/code/lenstica", "Report")]))
    }
}

#[tokio::test]
async fn the_lead_says_what_it_is_doing_as_it_goes() {
    let store = monism_store::Store::in_memory().await.unwrap();
    let agents = monism_agents::scripted::ScriptedBackend::new();
    agents.push(Script::new().turn(|t| t.text("on it").hang()));
    let activity = monism_core::Activity::default();
    let pool = monism_core::WorkerPool::new(vec![
        std::sync::Arc::new(agents.clone()) as std::sync::Arc<dyn monism_agents::Backend>
    ]);
    let services = monism_core::Services {
        clock: std::sync::Arc::new(monism_core::FakeClock::at(t0())),
        model: std::sync::Arc::new(ReadingModel),
        notifier: std::sync::Arc::new(monism_core::RecordingNotifier::default()),
        activity: activity.clone(),
        developer: monism_core::developer::Developer::default(),
    };
    let mut core = monism_core::Core::new(store, pool, services, test_config());
    core.say("status of lenstica?").await.unwrap();
    core.run_until_idle().await.unwrap();

    let seen: Vec<_> = activity.history().into_iter().map(|a| a.map(|a| (a.kind, a.detail))).collect();
    use monism_protocol::ActivityKind::*;
    assert_eq!(
        seen,
        [
            Some((Thinking, None)),
            Some((Reading, Some("/code/lenstica/README.md".into()))),
            Some((HandingOff, Some("Lenstica status".into()))),
            None,
        ]
    );
}
