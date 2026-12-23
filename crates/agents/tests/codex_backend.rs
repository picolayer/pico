//! The Codex backend end to end, against `fake-agent` replaying what `codex app-server` says.
//! The transcripts are written from the protocol's published schemas (0.180.0), and every line in
//! them was checked against those.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

mod support;

use pico_agents::codex::CodexBackend;
use pico_agents::{
    Access, Backend, Event, Events, ModelTokens, StartOptions, Trouble, TurnOutcome, UsageLimit, Window,
};
use serde_json::{Value, json};
use support::{Fake, next, until_exited, until_turn_end};

const THREAD: &str = "0199f3a0-1111-7000-8000-000000000001";
const WEEK: Window = Window { minutes: 10_080, used: 40, resets_at: Some(1_796_648_800) };

fn five_hours(used: u8) -> Window {
    Window { minutes: 300, used, resets_at: Some(1_796_245_800) }
}

fn codex() -> (Fake, CodexBackend) {
    (Fake::new("codex"), CodexBackend { program: Fake::program(), ..Default::default() })
}

fn options(fake: &Fake, transcript: &str) -> StartOptions {
    let mut o = fake.opts(transcript, "Report done");
    o.output_schema = Some(json!({
        "type": "object",
        "properties": {"status": {"type": "string"}, "summary": {"type": "string"}, "question": {"type": "string"}},
        "required": ["status", "summary"],
    }));
    o
}

/// The one request of `method` it was sent.
fn sent(fake: &Fake, method: &str) -> Value {
    fake.stdin_lines().into_iter().find(|l| l["method"] == method).unwrap_or_else(|| panic!("no {method}"))
}

/// What it was answered on `id`.
fn answered(fake: &Fake, id: &Value) -> Value {
    fake.stdin_lines().into_iter().find(|l| l["id"] == *id && l.get("method").is_none()).expect("an answer")
}

fn used(outcome: &TurnOutcome) -> ModelTokens {
    let [model] = outcome.usage.as_ref().expect("usage reported").models.as_slice() else { panic!("one model") };
    model.clone()
}

async fn all_until_turn_end(events: &mut Events) -> (Vec<Event>, TurnOutcome) {
    let mut seen = vec![];
    loop {
        match next(events).await {
            Event::TurnEnded(o) => return (seen, o),
            Event::Exited { code, stderr_tail, .. } => panic!("exited early ({code:?}): {stderr_tail}"),
            event => seen.push(event),
        }
    }
}

#[tokio::test]
async fn a_turn_ends_with_the_report_and_what_it_used() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "report.jsonl")).await.unwrap();
    let (seen, outcome) = all_until_turn_end(&mut events).await;

    assert!(matches!(seen.iter().find(|e| matches!(e, Event::Started { .. })), Some(Event::Started {
        native_id, model: Some(model), effort: Some(effort), agent_version: Some(version),
    }) if native_id == THREAD && model == "gpt-5.5-codex" && effort == "medium" && version == "0.180.0"));
    assert!(!seen.iter().any(|e| matches!(e, Event::Drift(_))), "{seen:?}");
    assert_eq!(
        outcome.structured,
        Some(json!({"status": "done", "summary": "hello from probe"})),
        "nothing said is absent"
    );
    assert_eq!(session.native_id().as_deref(), Some(THREAD));

    // Its own last total, and that of the agent it started; Codex doesn't say what it cost.
    let expected = ModelTokens {
        model: "gpt-5.5-codex".into(),
        input: 700 + 300,
        output: 150 + 20,
        cache_read: 1800,
        reasoning: 50,
        ..ModelTokens::default()
    };
    assert_eq!(used(&outcome), expected);
    session.stop().await;
    until_exited(&mut events).await;
}

#[tokio::test]
async fn the_plan_s_windows_come_with_the_run() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "report.jsonl")).await.unwrap();
    let (seen, _) = all_until_turn_end(&mut events).await;
    let windows: Vec<Vec<Window>> =
        seen.into_iter().filter_map(|e| if let Event::Windows(w) = e { Some(w) } else { None }).collect();
    // An update says only what changed; another model's own limit isn't the plan's.
    assert_eq!(windows, [vec![five_hours(25), WEEK], vec![five_hours(26), WEEK]]);
    session.stop().await;
}

#[tokio::test]
async fn a_session_carried_on_counts_only_its_own_turns() {
    let (fake, codex) = codex();
    let mut opts = options(&fake, "two-turns.jsonl");
    opts.resume = Some(THREAD.into());
    let (session, mut events) = codex.start(opts).await.unwrap();
    let (_, first) = until_turn_end(&mut events, true).await;
    session.prompt("Spaces").await.unwrap();
    let (_, second) = until_turn_end(&mut events, true).await;

    assert_eq!(first.structured.as_ref().unwrap()["status"], "needs_decision");
    assert_eq!(second.structured.as_ref().unwrap()["status"], "done");
    let tokens = |o| {
        let used = used(&o);
        (used.input, used.cache_read, used.output)
    };
    assert_eq!((tokens(first), tokens(second)), ((50, 50, 10), (100, 100, 20)));
    assert_eq!(sent(&fake, "thread/resume")["params"]["threadId"], THREAD);
    let turns: Vec<Value> = fake.stdin_lines().into_iter().filter(|l| l["method"] == "turn/start").collect();
    assert_eq!(turns[1]["params"]["input"][0]["text"], "Spaces");
    session.stop().await;
}

#[tokio::test]
async fn what_it_asks_is_asked_in_the_words_of_every_agent() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "asks.jsonl")).await.unwrap();
    let mut asked = vec![];
    let outcome = loop {
        match next(&mut events).await {
            Event::Permission(p) => {
                asked.push((p.tool.clone(), p.input.clone()));
                // All but the commit in another folder.
                if asked.len() == 2 { p.deny("not there").unwrap() } else { p.allow().unwrap() }
            }
            Event::TurnEnded(o) => break o,
            Event::Exited { stderr_tail, .. } => panic!("{stderr_tail}"),
            _ => {}
        }
    };
    let file = |path: &str| ("Edit".to_string(), json!({"file_path": path}));
    let inside = fake.dir.path().join("src/lib.rs").display().to_string();
    assert_eq!(
        asked,
        [
            ("Bash".into(), json!({"command": "cargo test", "description": "The tests need the network"})),
            ("Bash".into(), json!({"command": "cd /code/app && git commit -m x", "description": null})),
            file("/etc/hosts"),
            file(&inside),
            ("mcp__tracker__close_issue".into(), json!({"number": 7})),
        ]
    );
    let answers = [json!(0), json!(1), json!(2), json!("codex-7")].map(|id| answered(&fake, &id)["result"].clone());
    assert_eq!(
        answers,
        [
            json!({"decision": "accept"}),
            json!({"decision": "decline"}),
            json!({"decision": "accept"}),
            json!({"action": "accept"}),
        ]
    );
    assert_eq!(outcome.denied_tools, ["Bash"]);
    session.stop().await;
}

#[tokio::test]
async fn a_change_is_made_only_when_each_of_its_files_is_allowed() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "asks.jsonl")).await.unwrap();
    loop {
        match next(&mut events).await {
            Event::Permission(p) if p.input["file_path"] == "/etc/hosts" => p.deny("no").unwrap(),
            Event::Permission(p) => p.allow().unwrap(),
            Event::TurnEnded(_) => break,
            _ => {}
        }
    }
    assert_eq!(answered(&fake, &json!(2))["result"], json!({"decision": "decline"}));
    session.stop().await;
}

#[tokio::test]
async fn what_nobody_can_be_asked_is_refused_so_it_never_waits() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "refused.jsonl")).await.unwrap();
    let (seen, outcome) = until_turn_end(&mut events, true).await;
    assert_eq!(seen, ["started"], "nobody was asked");
    assert!(!outcome.is_error);
    assert!(answered(&fake, &json!(0))["error"].is_object());
    assert_eq!(answered(&fake, &json!(1))["result"], json!({"permissions": {}, "scope": "turn"}));
    assert_eq!(answered(&fake, &json!(2))["result"], json!({"action": "decline"}));
    assert_eq!(answered(&fake, &json!(3))["result"], json!({"decision": "decline"}));
    session.stop().await;
}

#[tokio::test]
async fn an_agent_that_only_looks_is_refused_without_asking() {
    let (fake, codex) = codex();
    let mut opts = options(&fake, "asks.jsonl");
    opts.access = Access::Look;
    let (session, mut events) = codex.start(opts).await.unwrap();
    let (seen, _) = until_turn_end(&mut events, true).await;
    assert_eq!(seen, ["started"]);
    for id in [json!(0), json!(2)] {
        assert_eq!(answered(&fake, &id)["result"], json!({"decision": "decline"}));
    }
    let thread = sent(&fake, "thread/start")["params"].clone();
    assert_eq!(thread["approvalPolicy"], "never");
    assert_eq!(thread["config"]["permissions.pico"]["extends"], ":read-only");
    assert_eq!(thread["config"]["web_search"], "disabled");
    session.stop().await;
}

#[tokio::test]
async fn a_run_works_in_its_folders_under_pico_s_own_rules() {
    let (fake, codex) = codex();
    let mut opts = options(&fake, "report.jsonl");
    opts.model = Some("gpt-5.5-codex".into());
    opts.effort = Some("high".into());
    opts.append_system_prompt = Some("Work in your own checkout.".into());
    opts.add_dirs = vec!["/work/task".into()];
    opts.private = vec!["/data/Pico".into()];
    let (session, mut events) = codex.start(opts).await.unwrap();
    let _ = until_turn_end(&mut events, true).await;

    assert_eq!(fake.args(), ["app-server"]);
    let thread = sent(&fake, "thread/start")["params"].clone();
    assert_eq!((&thread["permissions"], &thread["approvalPolicy"]), (&json!("pico"), &json!("on-request")));
    assert_eq!((&thread["model"], &thread["approvalsReviewer"]), (&json!("gpt-5.5-codex"), &json!("user")));
    assert_eq!(thread["developerInstructions"], "Work in your own checkout.");
    assert_eq!(
        thread["config"]["permissions.pico"],
        json!({
            "extends": ":workspace",
            "filesystem": {
                "/work/task": "write",
                "/data/Pico": "deny",
                ":workspace_roots": {".claude": "read", ".mcp.json": "read"},
            },
            "network": {"enabled": false},
        })
    );
    let turn = sent(&fake, "turn/start")["params"].clone();
    assert_eq!((&turn["effort"], &turn["input"][0]["text"]), (&json!("high"), &json!("Report done")));
    assert_eq!(turn["outputSchema"]["required"], json!(["question", "status", "summary"]), "as a strict form");
    assert!(!fake.variables().contains(&"CODEX_SANDBOX".to_string()));
    session.stop().await;
}

#[tokio::test]
async fn out_of_usage_says_when_it_s_back_and_what_the_turn_used() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "out-of-usage.jsonl")).await.unwrap();
    let (_, outcome) = until_turn_end(&mut events, true).await;
    assert!(outcome.is_error);
    assert_eq!(used(&outcome).input, 500);
    let message = "You've hit your usage limit. Upgrade to Pro or try again later.".to_string();
    assert_eq!(outcome.trouble, Some(Trouble::OutOfUsage(UsageLimit { resets_at: Some(1_796_245_800), message })));
    session.stop().await;
}

#[tokio::test]
async fn signed_out_is_known_before_anything_runs_or_when_it_expires() {
    for transcript in ["signed-out.jsonl", "expired.jsonl"] {
        let (fake, codex) = codex();
        let (session, mut events) = codex.start(options(&fake, transcript)).await.unwrap();
        let (_, outcome) = until_turn_end(&mut events, true).await;
        assert_eq!((outcome.is_error, outcome.trouble), (true, Some(Trouble::SignedOut)), "{transcript}");
        session.stop().await;
    }
}

#[tokio::test]
async fn a_codex_that_can_t_be_held_to_the_rules_isn_t_run() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "too-old.jsonl")).await.unwrap();
    let (seen, outcome) = until_turn_end(&mut events, true).await;
    assert!(seen.is_empty() && outcome.is_error);
    assert!(outcome.result.unwrap().contains("update Codex"));
    assert!(!fake.stdin_lines().iter().any(|l| l["method"] == "turn/start"));
    session.stop().await;
}

#[tokio::test]
async fn a_session_that_s_gone_says_so() {
    let (fake, codex) = codex();
    let mut opts = options(&fake, "gone.jsonl");
    opts.resume = Some(THREAD.into());
    let (session, mut events) = codex.start(opts).await.unwrap();
    let (_, outcome) = until_turn_end(&mut events, true).await;
    assert!(outcome.is_error && outcome.trouble.is_none());
    assert!(outcome.result.unwrap().starts_with("no rollout found"));
    session.stop().await;
}

#[tokio::test]
async fn a_turn_stopped_under_way_still_says_what_it_used() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "stopped.jsonl")).await.unwrap();
    while !matches!(next(&mut events).await, Event::Text(_)) {}
    session.stop().await;
    let Event::Exited { unfinished: Some(usage), .. } = next(&mut events).await else { panic!("no usage") };
    assert_eq!((usage.models[0].input, usage.models[0].cache_read, usage.models[0].output), (500, 200, 30));
}

#[tokio::test]
async fn an_interrupted_turn_ends_and_the_session_stays() {
    let (fake, codex) = codex();
    let (session, mut events) = codex.start(options(&fake, "interrupted.jsonl")).await.unwrap();
    while !matches!(next(&mut events).await, Event::Text(_)) {}
    session.interrupt().await.unwrap();
    let (_, outcome) = until_turn_end(&mut events, true).await;
    assert!(outcome.is_error);
    assert_eq!(sent(&fake, "turn/interrupt")["params"], json!({"threadId": THREAD, "turnId": "turn-1"}));
    session.stop().await;
}

#[tokio::test]
async fn the_account_is_known_without_a_run() {
    let (fake, codex) = codex();
    let account = codex.account(&fake.env("account.jsonl")).await.unwrap();
    assert!(account.signed_in);
    assert_eq!((account.who.as_deref(), account.plan.as_deref()), (Some("ana@example.com"), Some("plus")));
    assert_eq!(account.windows, [five_hours(25), WEEK]);
    // What it runs on when nobody chose: its own default model.
    assert_eq!((account.model.as_deref(), account.effort.as_deref()), (Some("gpt-5.5-codex"), Some("medium")));
    let models: Vec<&str> = account.models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(models, ["gpt-5.5-codex", "gpt-5.5-codex-mini"], "none it hides");
    assert_eq!(account.models[0].efforts, ["low", "medium", "high", "xhigh"]);
}
