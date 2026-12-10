//! The daemon end to end over HTTP: real router, real lead loop, real store; scripted model and
//! agents. Also runs the `pico` CLI binary against it, and checks shutdown and supervision.

use async_trait::async_trait;
use pico_agents::scripted::{Call, Script, ScriptedBackend};
use pico_core::model::{LeadModel, LeadRequest, LeadResponse, ModelError};
use pico_core::testkit::{reply, report, scripted_core, start_worker, test_config};
use pico_core::{Clock, RecordingNotifier, ScriptedModel, SystemClock};
use pico_daemon::client::{Client, ClientError};
use pico_daemon::{AppState, DesktopNotifier, Notifications};
use pico_protocol::api::StreamEvent;
use pico_protocol::{AgentProjects, Brief, DecisionId, Effort, ModelChoice, Models, Priority, Report, Reserve, TaskId};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct Daemon {
    state: Arc<AppState>,
    store: pico_store::Store,
    url: String,
    token: String,
    agents: ScriptedBackend,
    model: ScriptedModel,
    notifications: Notifications,
    shutdown: Option<oneshot::Sender<()>>,
    running: JoinHandle<anyhow::Result<()>>,
}

impl Daemon {
    fn client(&self) -> Client {
        Client::new(&self.url, &self.token)
    }

    async fn shut_down(mut self) -> anyhow::Result<()> {
        let _ = self.shutdown.take().expect("running").send(());
        tokio::time::timeout(Duration::from_secs(15), self.running)
            .await
            .expect("shuts down in time")
            .expect("no panic")
    }
}

/// A daemon on scripted agents; its lead uses `model` if given, else a scripted model.
async fn daemon_with(model: Option<Arc<dyn LeadModel>>) -> Daemon {
    let store = pico_store::Store::in_memory().await.unwrap();
    let agents = ScriptedBackend::new();
    let scripted = ScriptedModel::new();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let core = match model {
        Some(model) => core_with_model(&store, clock.clone(), &agents, model),
        None => scripted_core(&store, clock.clone(), &agents, &scripted, &RecordingNotifier::default(), test_config()),
    };
    let pool = core.pool().clone();
    let token = "test-token".to_string();
    let notifications = Notifications::default();
    let state = AppState::new(
        store.clone(),
        pool,
        clock,
        core.activity(),
        token.clone(),
        notifications.clone(),
        core.developer(),
    );
    let _ = state.chat.set(Arc::new(scripted.clone()));
    // A reply you send waits before it goes: not as long as for real.
    *state.send_delay.write().unwrap() = Some(SEND_WAIT);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = oneshot::channel::<()>();
    let running = tokio::spawn(pico_daemon::serve(listener, state.clone(), core, Duration::from_millis(50), async {
        let _ = rx.await;
    }));
    Daemon { state, store, url, token, agents, model: scripted, notifications, shutdown: Some(tx), running }
}

fn core_with_model(
    store: &pico_store::Store,
    clock: Arc<dyn Clock>,
    agents: &ScriptedBackend,
    model: Arc<dyn LeadModel>,
) -> pico_core::Core {
    let pool = pico_core::WorkerPool::new(vec![Arc::new(agents.clone()) as Arc<dyn pico_agents::Backend>]);
    let services = pico_core::Services {
        clock,
        model,
        notifier: Arc::new(RecordingNotifier::default()),
        activity: pico_core::Activity::default(),
        developer: pico_core::developer::Developer::default(),
    };
    pico_core::Core::new(store.clone(), pool, services, test_config())
}

async fn daemon() -> Daemon {
    daemon_with(None).await
}

/// How long a reply you send waits here before it goes out (5 s for real).
const SEND_WAIT: Duration = Duration::from_millis(300);

async fn eventually<T>(what: &str, mut f: impl AsyncFnMut() -> Option<T>) -> T {
    for _ in 0..100 {
        if let Some(v) = f().await {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("timed out waiting for {what}");
}

/// A quick question is answered beside the lead, which never steps for it; a request for work
/// goes to the lead as always.
#[tokio::test(flavor = "multi_thread")]
async fn a_quick_question_is_answered_right_away_beside_the_lead() {
    let d = daemon().await;
    let c = d.client();
    d.model.will_answer_quickly("112 GB free of 994 GB.");
    let ack = c.say("how much disk space do I have?").await.unwrap();
    assert_eq!(ack.text, "Looking it up.");
    let answer = eventually("the answer", async || {
        c.messages_after(pico_protocol::MessageId(0))
            .await
            .unwrap()
            .into_iter()
            .find(|m| m.signal_id == Some(ack.signal_id))
    })
    .await;
    assert_eq!(answer.text, "112 GB free of 994 GB.");
    assert!(c.brief().await.unwrap().answering.is_empty());
    assert!(d.model.requests().is_empty(), "the lead never stepped for it");

    // Work goes to the lead, not through a quick answer.
    d.model.will(vec![reply("On it.")]);
    let ack = c.say("fix the flaky test").await.unwrap();
    assert_eq!(ack.text, "Got it.");
    eventually("the lead's step", async || (!d.model.requests().is_empty()).then_some(())).await;
    assert_eq!(d.model.quick_questions().len(), 1);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_a_card_an_answer_and_proof_over_http() {
    let d = daemon().await;
    d.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry")))))
            .turn(|t| t.end(report(Report::done("Added a retry", Some("cargo test: ok"))))),
    );
    d.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    let c = d.client();

    let ack = c.say("fix the flaky test").await.unwrap();
    assert_eq!(ack.text, "Got it.");

    let card = eventually("a decision card", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;
    assert_eq!(card.question, "Retry or skip?");
    assert_eq!(card.recommendation.as_deref(), Some("retry"));
    assert_eq!(c.decision(card.decision_id).await.unwrap().options, vec!["retry", "skip"]);

    c.answer(card.decision_id, "retry", None, None).await.unwrap();
    let done = eventually("the task to be done", async || c.brief().await.unwrap().done.into_iter().next()).await;
    assert_eq!(done.proof.as_deref(), Some("cargo test: ok"));
    assert!(c.brief().await.unwrap().needs_you.is_empty());
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_about_a_decision_is_answered_in_the_brief_without_deciding_it() {
    let d = daemon().await;
    d.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry"))))),
    );
    d.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    d.model.will_answer("Retrying adds about a minute to CI; skipping hides the flake.");
    let c = d.client();
    c.say("fix the flaky test").await.unwrap();
    let card = eventually("a decision card", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;

    let asked = c.ask(card.decision_id, "  what does retry cost?  ").await.unwrap();
    assert_eq!((asked.decision_id, asked.index), (card.decision_id, 0));
    let answered = eventually("the answer", async || {
        let card = c.brief().await.unwrap().needs_you.into_iter().next()?;
        card.asked.first()?.answer.clone()
    })
    .await;
    assert_eq!(answered, "Retrying adds about a minute to CI; skipping hides the flake.");
    assert_eq!(c.brief().await.unwrap().needs_you[0].asked[0].question, "what does retry cost?");

    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("expected an API error, got {other:?}"),
    };
    assert_eq!(status(c.ask(card.decision_id, " ").await.unwrap_err()), 400);
    assert_eq!(status(c.ask(DecisionId(999), "why?").await.unwrap_err()), 404);
    c.answer(card.decision_id, "retry", None, None).await.unwrap();
    assert_eq!(status(c.ask(card.decision_id, "and now?").await.unwrap_err()), 409);
    d.shut_down().await.unwrap();
}

/// Records the replies it was asked to send.
#[derive(Default)]
struct Outbox(std::sync::Mutex<Vec<(String, Option<String>, String)>>);

#[async_trait]
impl pico_daemon::ReplySender for Outbox {
    async fn send(&self, reply: &pico_protocol::ReplyDraft, text: &str) -> Result<(), String> {
        self.0.lock().unwrap().push((reply.channel.clone(), reply.thread_ts.clone(), text.to_string()));
        Ok(())
    }

    /// A reaction, as (channel, the message, `:emoji:`).
    async fn react(&self, channel: &str, ts: &str, name: &str) -> Result<(), String> {
        self.0.lock().unwrap().push((channel.to_string(), Some(ts.to_string()), format!(":{name}:")));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_can_be_answered_with_a_reaction_from_pico_or_in_slack() {
    let d = daemon().await;
    let c = d.client();
    let asked = |text: &str, ts: &str| {
        let mut m = pico_core::testkit::slack_message("Nadir", "#prs", text, pico_protocol::SlackWhy::Mention);
        m.ts = ts.into();
        m.url = Some(format!("https://acme.slack.com/archives/C01/p{}", ts.replace('.', "")));
        m
    };
    d.model.will(vec![pico_core::testkit::draft_reply("Nadir: review #26557?", "On it", serde_json::json!({}))]);
    pico_core::intake::slack(&d.store, SystemClock.now(), asked("@Oleks", "1764666000.000100")).await.unwrap();
    d.state.wake.notify_one();
    let card = eventually("the review card", async || c.brief().await.unwrap().cards.into_iter().next()).await;

    let outbox = Arc::new(Outbox::default());
    d.state.set_replies(Some(outbox.clone()));
    assert!(matches!(c.react(card.id, "not an emoji!").await, Err(ClientError::Api { status: 400, .. })));
    let reacted = c.react(card.id, ":white_check_mark:").await.unwrap();
    assert_eq!(reacted.reply.unwrap().draft, ":white_check_mark:", "answered with the reaction");
    assert_eq!(
        outbox.0.lock().unwrap().clone(),
        vec![("C01".to_string(), Some("1764666000.000100".to_string()), ":white_check_mark:".to_string())],
        "on their message, as you"
    );
    assert!(c.brief().await.unwrap().cards.is_empty(), "answered: the card goes");

    // You react in Slack yourself, on the message (or the post it's under): the card goes too.
    d.model.will(vec![pico_core::testkit::draft_reply("Nadir: review #26579?", "On it", serde_json::json!({}))]);
    let mut again = asked("@Oleks this one too", "1764667000.000100");
    again.thread_ts = Some("1764666900.000100".into());
    pico_core::intake::slack(&d.store, SystemClock.now(), again).await.unwrap();
    d.state.wake.notify_one();
    eventually("the second card", async || c.brief().await.unwrap().cards.into_iter().next()).await;
    let elsewhere = pico_slack::Reacted { channel: "C09".into(), ts: "1764666900.000100".into(), name: "eyes".into() };
    pico_daemon::slack::reacted(&d.state, elsewhere).await;
    assert_eq!(c.brief().await.unwrap().cards.len(), 1, "a reaction somewhere else isn't an answer");
    let on_the_post =
        pico_slack::Reacted { channel: "C01".into(), ts: "1764666900.000100".into(), name: "white_check_mark".into() };
    pico_daemon::slack::reacted(&d.state, on_the_post).await;
    assert!(c.brief().await.unwrap().cards.is_empty(), "you answered in Slack");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slack_reply_goes_out_only_when_you_send_it_and_then_the_card_goes() {
    let d = daemon().await;
    d.model.will(vec![pico_core::testkit::draft_reply("Anna: deploy?", "Yes, CI is green.", serde_json::json!({}))]);
    let message =
        pico_core::testkit::slack_message("Anna", "#eng", "is it safe to deploy?", pico_protocol::SlackWhy::Mention);
    pico_core::intake::slack(&d.store, SystemClock.now(), message).await.unwrap();
    d.state.wake.notify_one();
    let c = d.client();
    let card = eventually("the reply card", async || c.brief().await.unwrap().cards.into_iter().next()).await;
    assert_eq!(card.reply.as_ref().unwrap().draft, "Yes, CI is green.");

    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("expected an API error, got {other:?}"),
    };
    assert_eq!(status(c.send_reply(card.id, "Yes.").await.unwrap_err()), 503, "Slack isn't connected yet");
    assert!(!c.slack().await.unwrap().connected);

    let outbox = Arc::new(Outbox::default());
    d.state.set_replies(Some(outbox.clone()));
    assert_eq!(status(c.send_reply(card.id, "  ").await.unwrap_err()), 400);
    let sending = c.send_reply(card.id, "Yes, CI is green. Deploying at 2.").await.unwrap();
    let reply = sending.reply.unwrap();
    assert!(reply.sent_at.is_none() && reply.sends_at.is_some(), "on its way, not out yet");
    assert_eq!(reply.edited.as_deref(), Some("Yes, CI is green. Deploying at 2."));
    assert!(outbox.0.lock().unwrap().is_empty(), "nothing goes out at once");
    let brief = c.brief().await.unwrap();
    assert!(brief.cards.is_empty(), "it waits on no one: out of the cards");
    assert_eq!(brief.sending.iter().map(|c| c.id).collect::<Vec<_>>(), [card.id], "in sending, for Undo");
    assert_eq!(status(c.send_reply(card.id, "again").await.unwrap_err()), 409, "already on its way");

    eventually("the reply to go out", async || (!outbox.0.lock().unwrap().is_empty()).then_some(())).await;
    assert_eq!(
        outbox.0.lock().unwrap().clone(),
        vec![(
            "C01".to_string(),
            Some("1764666000.000100".to_string()),
            "Yes, CI is green. Deploying at 2.".to_string()
        )]
    );
    let brief = eventually("the card to go", async || {
        let b = c.brief().await.unwrap();
        b.sending.is_empty().then_some(b)
    })
    .await;
    assert!(brief.cards.is_empty(), "sent: the card goes");
    let sent = d.store.card(card.id).await.unwrap().reply.unwrap();
    assert_eq!((sent.draft.as_str(), sent.sends_at), ("Yes, CI is green. Deploying at 2.", None));
    assert!(sent.sent_at.is_some());
    assert_eq!(status(c.send_reply(card.id, "again").await.unwrap_err()), 409, "never twice");
    assert_eq!(status(c.unsend_reply(card.id).await.unwrap_err()), 409, "too late to undo");
    // You changed the draft before sending it: drafts learn from that.
    let edits = pico_core::learned::edits(&d.store).await.unwrap();
    assert_eq!(
        edits.iter().map(|e| (e.to.as_str(), e.draft.as_str(), e.sent.as_str())).collect::<Vec<_>>(),
        [("Anna in #eng", "Yes, CI is green.", "Yes, CI is green. Deploying at 2.")]
    );
    d.shut_down().await.unwrap();
}

/// Says no to every reply, as Slack does when the channel is gone.
struct Refusing;

#[async_trait]
impl pico_daemon::ReplySender for Refusing {
    async fn send(&self, _: &pico_protocol::ReplyDraft, _: &str) -> Result<(), String> {
        Err("channel_not_found".into())
    }

    async fn react(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
        Err("channel_not_found".into())
    }
}

/// A reply the lead drafted for a message from Anna (at `ts`) in #eng: its card.
async fn drafted(d: &Daemon, ts: &str, draft: &str) -> pico_protocol::Card {
    d.model.will(vec![pico_core::testkit::draft_reply("Anna: deploy?", draft, serde_json::json!({}))]);
    let mut m = pico_core::testkit::slack_message("Anna", "#eng", "deploy?", pico_protocol::SlackWhy::Mention);
    m.ts = ts.into();
    pico_core::intake::slack(&d.store, SystemClock.now(), m).await.unwrap();
    d.state.wake.notify_one();
    let c = d.client();
    eventually("the reply card", async || {
        c.brief().await.unwrap().cards.into_iter().find(|c| c.reply.as_ref().is_some_and(|r| r.draft == draft))
    })
    .await
}

/// Undo, in the seconds before a reply you sent goes out: nothing goes, and it's a draft again as
/// you'd changed it. Sent again, it goes, once; one Slack refuses comes back saying why.
#[tokio::test(flavor = "multi_thread")]
async fn a_reply_you_send_can_be_undone_before_it_goes_out() {
    let d = daemon().await;
    // Long enough to undo in, whatever the machine.
    *d.state.send_delay.write().unwrap() = Some(Duration::from_secs(2));
    let c = d.client();
    let outbox = Arc::new(Outbox::default());
    d.state.set_replies(Some(outbox.clone()));
    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("expected an API error, got {other:?}"),
    };
    let card = drafted(&d, "1764666000.000100", "Deploying at 2.").await;
    assert_eq!(status(c.unsend_reply(card.id).await.unwrap_err()), 409, "nothing on its way to undo");

    c.send_reply(card.id, "Deploying at 3.").await.unwrap();
    let back = c.unsend_reply(card.id).await.unwrap();
    let reply = back.reply.unwrap();
    assert_eq!((reply.sends_at, reply.sent_at), (None, None), "a draft again");
    assert_eq!(reply.edited.as_deref(), Some("Deploying at 3."), "as you'd changed it");
    assert_eq!(reply.draft, "Deploying at 2.", "Pico's draft stays, to learn from");
    let brief = c.brief().await.unwrap();
    assert!(brief.sending.is_empty());
    assert_eq!(brief.cards.iter().map(|c| c.id).collect::<Vec<_>>(), [card.id], "the card is back");
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(outbox.0.lock().unwrap().is_empty(), "undone: nothing went out, then or later");

    // Sent again (changed again): this one goes, once, after its own wait.
    *d.state.send_delay.write().unwrap() = Some(SEND_WAIT);
    c.send_reply(card.id, "Deploying at 4.").await.unwrap();
    eventually("the reply to go out", async || (!outbox.0.lock().unwrap().is_empty()).then_some(())).await;
    tokio::time::sleep(SEND_WAIT * 2).await;
    let went: Vec<String> = outbox.0.lock().unwrap().iter().map(|(_, _, text)| text.clone()).collect();
    assert_eq!(went, ["Deploying at 4."]);

    // Slack says no once it's due: the card comes back, saying why, with what you wrote.
    let second = drafted(&d, "1764667000.000100", "And the docs.").await;
    d.state.set_replies(Some(Arc::new(Refusing)));
    c.send_reply(second.id, "And the docs, at 5.").await.unwrap();
    let failed = eventually("the card to come back", async || {
        c.brief()
            .await
            .unwrap()
            .cards
            .into_iter()
            .find(|x| x.id == second.id && x.reply.as_ref().is_some_and(|r| r.failed.is_some()))
    })
    .await;
    let reply = failed.reply.unwrap();
    assert_eq!(reply.failed.as_deref(), Some("Slack said no: channel_not_found"));
    assert_eq!((reply.edited.as_deref(), reply.sends_at), (Some("And the docs, at 5."), None));
    // Sent again once Slack's fine: it goes, and the error with it.
    d.state.set_replies(Some(outbox.clone()));
    c.send_reply(second.id, "And the docs, at 5.").await.unwrap();
    eventually("the second reply to go out", async || (outbox.0.lock().unwrap().len() == 2).then_some(())).await;
    d.shut_down().await.unwrap();
}

/// Replies a restart caught on their way: one still due goes when due; one overdue doesn't go
/// late, unasked, but comes back to send again.
#[tokio::test(flavor = "multi_thread")]
async fn a_restart_never_sends_a_reply_late() {
    let d = daemon().await;
    let c = d.client();
    let outbox = Arc::new(Outbox::default());
    d.state.set_replies(Some(outbox.clone()));
    let late = drafted(&d, "1764666000.000100", "Deploying at 2.").await;
    let due = drafted(&d, "1764667000.000100", "And the docs.").await;
    let now = SystemClock.now();
    let on_its_way = |card: &pico_protocol::Card, at: pico_protocol::Time, text: &str| pico_protocol::ReplyDraft {
        edited: Some(text.into()),
        sends_at: Some(at),
        ..card.reply.clone().unwrap()
    };
    let overdue = on_its_way(&late, now - chrono::TimeDelta::minutes(10), "Deploying at 3.");
    d.store.set_reply(late.id, &overdue, "reply_sending", now).await.unwrap();
    let soon = on_its_way(&due, now + chrono::TimeDelta::milliseconds(300), "And the docs, today.");
    d.store.set_reply(due.id, &soon, "reply_sending", now).await.unwrap();

    pico_daemon::resume_sends(&d.state).await;
    let back = d.store.card(late.id).await.unwrap().reply.unwrap();
    assert_eq!(back.failed.as_deref(), Some("Pico stopped before it went out: send it again"));
    assert_eq!((back.sends_at, back.edited.as_deref()), (None, Some("Deploying at 3.")));
    eventually("the one still due to go", async || (!outbox.0.lock().unwrap().is_empty()).then_some(())).await;
    let went: Vec<String> = outbox.0.lock().unwrap().iter().map(|(_, _, text)| text.clone()).collect();
    assert_eq!(went, ["And the docs, today."]);
    let brief = c.brief().await.unwrap();
    assert_eq!(brief.cards.iter().map(|c| c.id).collect::<Vec<_>>(), [late.id], "only the late one is back");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn slack_is_set_up_from_settings_without_the_tokens_ever_coming_back() {
    let d = daemon().await;
    let http = reqwest::Client::new();
    let call =
        |method: reqwest::Method, path: &str| http.request(method, format!("{}{path}", d.url)).bearer_auth(&d.token);
    // The app to create in Slack.
    let manifest: serde_json::Value =
        call(reqwest::Method::GET, "/v1/slack/manifest").send().await.unwrap().json().await.unwrap();
    assert_eq!(manifest["settings"]["socket_mode_enabled"], true);

    // Without a place for tokens (tests), Slack is off; with one, wrong tokens say what's wrong.
    let bad = serde_json::json!({"user_token": "xoxb-1", "app_token": "xapp-1"});
    let r = call(reqwest::Method::POST, "/v1/slack/connect").json(&bad).send().await.unwrap();
    assert_eq!(r.status(), 400);
    let dir = tempfile::tempdir().unwrap();
    let tokens = dir.path().join("slack.json");
    let _ = d
        .state
        .slack_files
        .set(pico_daemon::slack::SlackFiles { tokens: tokens.clone(), threads: dir.path().join("threads.json") });
    let r = call(reqwest::Method::POST, "/v1/slack/connect").json(&bad).send().await.unwrap();
    assert_eq!(r.status(), 400);
    assert!(r.text().await.unwrap().contains("starts with xoxp-"));
    assert!(!tokens.exists());

    // Channels to watch, kept; then disconnecting forgets the tokens.
    let body = serde_json::json!({"channels": [" #incidents ", "", "C0123"]});
    let s: pico_protocol::api::SlackStatus =
        call(reqwest::Method::PUT, "/v1/slack/channels").json(&body).send().await.unwrap().json().await.unwrap();
    assert_eq!(s.channels, vec!["#incidents", "C0123"]);
    assert_eq!(d.client().slack().await.unwrap().channels, vec!["#incidents", "C0123"]);
    pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() }.save(&tokens).unwrap();
    let r = call(reqwest::Method::POST, "/v1/slack/disconnect").send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert!(!tokens.exists());
    assert!(!r.text().await.unwrap().contains("xoxp-"), "tokens never come back");
    d.shut_down().await.unwrap();
}

/// An answer is held before it counts (Settings → Undo): taken back, the decision is back as it
/// was; given again, it counts once its wait is over. What isn't held counts at once.
#[tokio::test(flavor = "multi_thread")]
async fn an_answer_can_be_taken_back_before_it_counts() {
    let d = daemon().await;
    // Long enough to take back in, whatever the machine.
    *d.state.send_delay.write().unwrap() = Some(Duration::from_secs(2));
    d.agents.push(Script::new().turn(|t| t.end(report(Report::needs_decision("A or B?", &["a", "b"], None)))));
    d.model.will(vec![start_worker("Job", "/code/app", "Do it")]);
    let c = d.client();
    c.say("do it").await.unwrap();
    let card = eventually("a card", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;
    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("not an API error: {other}"),
    };
    assert_eq!(status(c.unanswer(card.decision_id).await.unwrap_err()), 409, "nothing on its way");

    let r = c.answer(card.decision_id, "2", None, None).await.unwrap();
    assert_eq!((r.answer.as_str(), r.signal_id), ("b", None), "held: no signal for the lead yet");
    assert!(r.held_until.is_some());
    let brief = c.brief().await.unwrap();
    assert!(brief.needs_you.is_empty(), "it doesn't need you now");
    assert_eq!(brief.held[0].held.as_ref().unwrap().answer, "b");
    assert_eq!(status(c.answer(card.decision_id, "a", None, None).await.unwrap_err()), 409, "already on its way");

    let back = c.unanswer(card.decision_id).await.unwrap();
    assert!(back.held.is_none() && back.is_open());
    let brief = c.brief().await.unwrap();
    assert!(brief.held.is_empty());
    assert_eq!(brief.needs_you[0].decision_id, card.decision_id, "back, open");
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(d.store.decision(card.decision_id).await.unwrap().is_open(), "taken back: it never counted");

    // Given again: it counts once its wait is over.
    *d.state.send_delay.write().unwrap() = Some(SEND_WAIT);
    c.answer(card.decision_id, "a", None, None).await.unwrap();
    let answered =
        eventually("the answer to count", async || d.store.decision(card.decision_id).await.unwrap().answer).await;
    assert_eq!(answered, "a");
    assert_eq!(status(c.unanswer(card.decision_id).await.unwrap_err()), 409, "too late");

    // Settings: what isn't held counts at once.
    let mut settings = c.settings().await.unwrap();
    assert_eq!(settings.hold, Some(pico_protocol::Hold::default()), "5 s for everything");
    settings.hold = Some(pico_protocol::Hold { secs: 10, kinds: vec![pico_protocol::HoldKind::SlackReply] });
    let kept = c.set_settings(settings).await.unwrap();
    assert_eq!(kept.hold.unwrap().kinds, [pico_protocol::HoldKind::SlackReply]);
    assert!(!pico_core::hold::load(&d.store).await.unwrap().kinds.contains(&pico_protocol::HoldKind::WorkerQuestion));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_come_back_with_the_right_status() {
    let d = daemon().await;
    d.agents.push(Script::new().turn(|t| t.end(report(Report::needs_decision("A or B?", &["a", "b"], None)))));
    d.model.will(vec![start_worker("Job", "/code/app", "Do it")]);
    let c = d.client();
    c.say("do it").await.unwrap();
    let card = eventually("a card", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;

    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("not an API error: {other}"),
    };
    assert_eq!(status(c.answer(DecisionId(999), "a", None, None).await.unwrap_err()), 404);
    assert_eq!(status(c.answer(card.decision_id, "7", None, None).await.unwrap_err()), 400);
    c.answer(card.decision_id, "a", None, None).await.unwrap();
    assert_eq!(status(c.answer(card.decision_id, "b", None, None).await.unwrap_err()), 409);
    assert_eq!(status(Client::new(&d.url, "wrong").brief().await.unwrap_err()), 401);
    // Health needs no token (for monitors).
    let health: serde_json::Value = reqwest::get(format!("{}/v1/health", d.url)).await.unwrap().json().await.unwrap();
    assert_eq!(health["ok"], true);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn stop_over_http_stops_workers_without_waiting_for_the_lead() {
    let d = daemon().await;
    d.agents.push(Script::new().turn(|t| t.text("busy").hang()));
    d.model.will(vec![start_worker("Long job", "/code/app", "Do it")]);
    let c = d.client();
    c.say("do the long job").await.unwrap();
    eventually("the worker to run", async || c.brief().await.unwrap().in_progress.into_iter().next()).await;

    let r = c.stop().await.unwrap();
    assert_eq!(r.stopped_tasks, vec![TaskId(1)]);
    eventually("the task to leave the brief", async || c.brief().await.unwrap().in_progress.is_empty().then_some(()))
        .await;
    d.shut_down().await.unwrap();
}

/// Workers run in their own process groups, so a Ctrl-C on the daemon never reaches them: the
/// daemon must stop them itself on the way out.
#[tokio::test(flavor = "multi_thread")]
async fn shutting_down_stops_every_worker() {
    let d = daemon().await;
    d.agents.push(Script::new().turn(|t| t.text("busy").hang()));
    d.model.will(vec![start_worker("Long job", "/code/app", "Do it")]);
    let c = d.client();
    c.say("do the long job").await.unwrap();
    eventually("the worker to run", async || c.brief().await.unwrap().in_progress.into_iter().next()).await;

    let agents = d.agents.clone();
    d.shut_down().await.unwrap();
    assert!(agents.calls().iter().any(|c| matches!(c, Call::Stop { .. })), "{:?}", agents.calls());
}

struct PanickingModel;

#[async_trait]
impl LeadModel for PanickingModel {
    async fn step(&self, _: &LeadRequest) -> Result<LeadResponse, ModelError> {
        panic!("a bug in the lead");
    }
}

/// If the lead loop dies, the daemon must exit with an error (so launchd restarts it) rather
/// than keep answering "Got it." to messages nobody will handle.
#[tokio::test(flavor = "multi_thread")]
async fn the_daemon_exits_with_an_error_when_the_lead_loop_dies() {
    let d = daemon_with(Some(Arc::new(PanickingModel))).await;
    d.client().say("anything").await.unwrap();
    let result =
        tokio::time::timeout(Duration::from_secs(10), d.running).await.expect("exits").expect("no panic escapes");
    let err = result.unwrap_err().to_string();
    assert!(err.contains("the lead loop stopped unexpectedly"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_cli_talks_to_the_daemon() {
    let d = daemon().await;
    d.agents.push(
        Script::new().turn(|t| t.end(report(Report::needs_decision("Tabs or spaces?", &["tabs", "spaces"], None)))),
    );
    d.model.will(vec![start_worker("Reformat", "/code/app", "Reformat")]);

    let (url, token) = (d.url.clone(), d.token.clone());
    let run = move |args: Vec<&'static str>| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_pico"))
            .args(&args)
            .env("PICO_URL", &url)
            .env("PICO_TOKEN", &token)
            .output()
            .unwrap();
        assert!(out.status.success(), "pico {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    };

    let r = run.clone();
    let said =
        tokio::task::spawn_blocking(move || r(vec!["say", "--wait", "0", "reformat", "the", "app"])).await.unwrap();
    assert_eq!(said.trim(), "Got it.");

    let c = d.client();
    eventually("a card", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;
    let r = run.clone();
    let brief = tokio::task::spawn_blocking(move || r(vec!["brief"])).await.unwrap();
    assert!(brief.contains("d1 P1 [t1] Tabs or spaces?"), "{brief}");

    let r = run.clone();
    let answered =
        tokio::task::spawn_blocking(move || r(vec!["answer", "d1", "2", "--scope", "standing"])).await.unwrap();
    // Held a moment, to take back in the app: it says when it counts.
    assert!(answered.trim().starts_with("d1: spaces (counts at "), "{answered}");
    d.shut_down().await.unwrap();
}

/// A client of `GET /v1/events`, reading server-sent events into protocol types.
struct Live {
    resp: reqwest::Response,
    buf: String,
}

impl Live {
    async fn open(d: &Daemon) -> Live {
        Live::open_at(d, "/v1/events").await
    }

    async fn open_at(d: &Daemon, path: &str) -> Live {
        let resp = reqwest::Client::new().get(format!("{}{path}", d.url)).bearer_auth(&d.token).send().await.unwrap();
        assert_eq!(resp.status(), 200);
        assert_eq!(resp.headers()["content-type"], "text/event-stream");
        Live { resp, buf: String::new() }
    }

    async fn next(&mut self) -> StreamEvent {
        loop {
            if let Some(end) = self.buf.find("\n\n") {
                let block: String = self.buf.drain(..end + 2).collect();
                let (mut event, mut data) = (None, String::new());
                for line in block.lines() {
                    if let Some(v) = line.strip_prefix("event: ") {
                        event = Some(v.to_string());
                    } else if let Some(v) = line.strip_prefix("data: ") {
                        data.push_str(v);
                    }
                }
                let Some(event) = event else { continue }; // a keep-alive comment
                let data: serde_json::Value = serde_json::from_str(&data).unwrap();
                return serde_json::from_value(serde_json::json!({"event": event, "data": data})).unwrap();
            }
            let chunk = tokio::time::timeout(Duration::from_secs(10), self.resp.chunk())
                .await
                .expect("an event within 10s")
                .unwrap()
                .expect("the stream stays open");
            self.buf.push_str(std::str::from_utf8(&chunk).unwrap());
        }
    }

    async fn brief_where(&mut self, what: &str, f: impl Fn(&Brief) -> bool) -> Brief {
        for _ in 0..50 {
            if let StreamEvent::Brief(b) = self.next().await
                && f(&b)
            {
                return b;
            }
        }
        panic!("no brief where {what}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn live_clients_get_the_brief_and_the_leads_replies_as_they_happen() {
    let d = daemon().await;
    let mut live = Live::open(&d).await;
    assert_eq!(live.next().await, StreamEvent::Brief(d.client().brief().await.unwrap()), "starts with the brief");

    d.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry")))))
            .turn(|t| t.end(report(Report::done("Added a retry", Some("cargo test: ok"))))),
    );
    d.model.will(vec![reply("Starting on the flaky test."), start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    let ack = d.client().say("fix the flaky test").await.unwrap();

    let mut replied = None;
    let mut activities = vec![];
    let card = loop {
        match live.next().await {
            StreamEvent::Message(m) => replied = Some(m),
            StreamEvent::Activity(a) => activities.push(a),
            StreamEvent::Brief(b) if !b.needs_you.is_empty() => break b.needs_you[0].clone(),
            StreamEvent::Brief(_) | StreamEvent::Notification(_) => {}
        }
    };
    let _ = activities; // fast steps may finish before a status goes out; see the next test
    let replied = replied.expect("the lead's reply came before the card");
    assert_eq!(replied.text, "Starting on the flaky test.");
    assert_eq!(replied.signal_id, Some(ack.signal_id), "replies say which message they answer");
    assert_eq!(card.task_title.as_deref(), Some("Fix flaky test"));
    assert_eq!(card.kind, pico_protocol::DecisionKind::WorkerQuestion);

    d.client().answer(card.decision_id, "1", None, None).await.unwrap();
    let after = live.brief_where("the task is done", |b| !b.done.is_empty()).await;
    assert!(after.needs_you.is_empty());
    assert_eq!(after.done[0].proof.as_deref(), Some("cargo test: ok"));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn open_live_streams_dont_hold_up_shutdown() {
    let d = daemon().await;
    let mut live = Live::open(&d).await;
    live.next().await;
    let started = std::time::Instant::now();
    d.shut_down().await.unwrap();
    assert!(started.elapsed() < Duration::from_secs(3), "took {:?}", started.elapsed());
    drop(live);
}

#[tokio::test(flavor = "multi_thread")]
async fn usage_says_what_the_lead_and_workers_used() {
    let d = daemon().await;
    d.agents.push(Script::new().turn(|t| t.end(report(Report::done("Fixed", Some("cargo test: ok"))))));
    d.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    let c = d.client();
    c.say("fix the flaky test").await.unwrap();
    eventually("the task to be done", async || c.brief().await.unwrap().done.into_iter().next()).await;

    let r = c.usage(7, 10).await.unwrap();
    let who: Vec<&str> = r.totals.iter().map(|t| t.who.as_str()).collect();
    assert!(who.contains(&"lead") && who.contains(&"worker"), "{who:?}");
    assert_eq!(r.tasks[0].title, "Fix flaky test");
    assert!(r.to_string().contains("TASKS (most expensive first)"));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn spend_says_where_the_tokens_and_your_time_went() {
    let d = daemon().await;
    one_task(&d).await;
    let c = d.client();
    let task = c.brief().await.unwrap().done[0].task_id;
    let post = |body: serde_json::Value| {
        reqwest::Client::new().post(format!("{}/v1/attention", d.url)).bearer_auth(&d.token).json(&body).send()
    };
    let resp =
        post(serde_json::json!({"kind": "write", "ms": 45000, "task_id": task.get(), "device": "mac"})).await.unwrap();
    assert_eq!(resp.status(), 204);
    assert_eq!(post(serde_json::json!({"kind": "read", "ms": 0})).await.unwrap().status(), 400, "nothing");
    assert_eq!(post(serde_json::json!({"kind": "read", "ms": 7_200_000})).await.unwrap().status(), 400, "left open");

    let r = c.spend(7, 10).await.unwrap();
    assert!(r.total.steps >= 3, "the lead's step and the worker's two turns: {:?}", r.total);
    assert_eq!(r.total.user_ms, 45000);
    assert!(r.total.waited_ms > 0, "the question waited on you");
    let t = r.tasks.iter().find(|i| i.task_id == Some(task)).expect("the task");
    assert_eq!(t.title, "Fix flaky test");
    assert_eq!(t.spend.user_ms, 45000);
    let why = t.why.as_ref().expect("why it cost what it did");
    assert_eq!(why.turns, 2, "{why:?}");
    assert_eq!(r.projects[0].id, "ingest", "by the task's repo");
    assert!(r.to_string().contains("PROJECTS"), "{r}");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn notifications_go_to_the_desktop_app_when_it_listens() {
    use pico_core::Notifier;
    let d = daemon().await;
    let n = pico_protocol::Notification {
        priority: Priority::P1,
        title: "t5 blocked: Fix Android bugs".into(),
        body: "needs a login".into(),
        about: None,
        suggest: None,
        batched: false,
    };
    // Nobody posting them: the daemon does (through osascript, not run here).
    assert!(!d.notifications.post(&n));

    let mut app = Live::open_at(&d, "/v1/events?notify=true").await;
    let mut page = Live::open(&d).await;
    assert!(matches!(app.next().await, StreamEvent::Brief(_)));
    assert!(matches!(page.next().await, StreamEvent::Brief(_)));
    DesktopNotifier(d.notifications.clone()).send(&n);
    let got = loop {
        if let StreamEvent::Notification(got) = app.next().await {
            break got;
        }
    };
    assert_eq!(got, n);
    drop(page);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_ui_is_public_but_the_api_is_not() {
    let d = daemon().await;
    let http = reqwest::Client::new();
    let page = http.get(format!("{}/", d.url)).send().await.unwrap();
    assert!(page.headers()["content-type"].to_str().unwrap().starts_with("text/html"));
    // The app's own routes get the app; unknown API paths don't.
    let route = http.get(format!("{}/decisions", d.url)).send().await.unwrap();
    assert!(route.headers()["content-type"].to_str().unwrap().starts_with("text/html"));
    assert_eq!(http.get(format!("{}/v1/nope", d.url)).send().await.unwrap().status(), 404);
    assert_eq!(http.get(format!("{}/v1/brief", d.url)).send().await.unwrap().status(), 401);
    assert_eq!(http.get(format!("{}/v1/events", d.url)).send().await.unwrap().status(), 401);
    d.shut_down().await.unwrap();
}

/// The tailnet side, served the way the daemon serves it for linked phones.
async fn tailnet(d: &Daemon, open: bool) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = pico_daemon::tailnet_router(d.state.clone(), open)
        .into_make_service_with_connect_info::<std::net::SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

/// A phone links with the code it scanned, then reaches Pico over the tailnet with its own
/// token, which ends the moment it's unlinked; the Mac's token never works there.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_links_with_a_code_and_unlinking_ends_its_access() {
    let d = daemon().await;
    let phone_side = tailnet(&d, true).await;
    let http = reqwest::Client::new();
    let link = async |code: &str| {
        http.post(format!("{phone_side}/v1/link"))
            .json(&serde_json::json!({"code": code, "name": "Test iPhone", "model": "iPhone"}))
            .send()
            .await
            .unwrap()
    };
    assert_eq!(link("not-a-code").await.status(), 401);
    let (code, _) = d.state.links.offer(chrono::Utc::now());
    let linked: pico_protocol::api::LinkResponse = link(&code).await.json().await.unwrap();
    assert!(linked.token.starts_with("mp_"));
    assert_eq!(link(&code).await.status(), 401, "a code links one phone");

    let get = async |base: &str, path: &str, token: &str| {
        http.get(format!("{base}{path}")).bearer_auth(token).send().await.unwrap().status().as_u16()
    };
    assert_eq!(get(&phone_side, "/v1/brief", &linked.token).await, 200);
    assert_eq!(get(&phone_side, "/v1/brief", &d.token).await, 401, "the Mac's token stays on the Mac");
    assert_eq!(get(&d.url, "/v1/devices", &d.token).await, 200);
    assert_eq!(get(&phone_side, "/v1/devices", &linked.token).await, 403, "only the Mac manages phones");
    let offer = http.post(format!("{phone_side}/v1/devices/link")).bearer_auth(&linked.token).send().await.unwrap();
    assert_eq!(offer.status(), 403, "a phone can't hand out codes");

    // Its live stream is open; unlinking it from the Mac ends the stream and the token.
    let mut stream = http.get(format!("{phone_side}/v1/events")).bearer_auth(&linked.token).send().await.unwrap();
    let first = stream.chunk().await.unwrap().unwrap();
    assert!(String::from_utf8_lossy(&first).contains("event: brief"));
    let unlink = http
        .post(format!("{}/v1/devices/{}/unlink", d.url, linked.device_id))
        .bearer_auth(&d.token)
        .send()
        .await
        .unwrap();
    assert_eq!(unlink.status(), 200);
    let ended =
        tokio::time::timeout(Duration::from_secs(5), async { while let Ok(Some(_)) = stream.chunk().await {} }).await;
    assert!(ended.is_ok(), "the unlinked phone's stream ends");
    assert_eq!(get(&phone_side, "/v1/brief", &linked.token).await, 401);
    d.shut_down().await.unwrap();
}

/// A phone turns its notifications on (only it can), the Mac sees it, and a test says plainly
/// why nothing went while there's no push key.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_turns_notifications_on_and_the_mac_can_test_them() {
    let d = daemon().await;
    let keys = tempfile::tempdir().unwrap();
    let _ = d
        .state
        .push
        .set(Arc::new(pico_daemon::push::Apns::new(pico_daemon::push::Keys::new(keys.path().join("push")))));
    let phone_side = tailnet(&d, true).await;
    let http = reqwest::Client::new();
    let (code, _) = d.state.links.offer(chrono::Utc::now());
    let linked: pico_protocol::api::LinkResponse = http
        .post(format!("{phone_side}/v1/link"))
        .json(&serde_json::json!({"code": code, "name": "Test iPhone"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let push = async |token: &str, body: serde_json::Value| {
        http.post(format!("{phone_side}/v1/devices/{}/push", linked.device_id))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .unwrap()
            .status()
            .as_u16()
    };
    let token = "a".repeat(64);
    assert_eq!(push(&linked.token, serde_json::json!({"token": "zz", "env": "production"})).await, 400);
    assert_eq!(push(&linked.token, serde_json::json!({"token": token, "env": "production"})).await, 204);

    let devices: pico_protocol::api::Devices =
        http.get(format!("{}/v1/devices", d.url)).bearer_auth(&d.token).send().await.unwrap().json().await.unwrap();
    assert_eq!(devices.devices[0].push, Some(pico_protocol::api::PushEnv::Production));
    assert!(devices.push_keys.is_empty());

    let test: pico_protocol::api::PushTest = http
        .post(format!("{}/v1/devices/{}/test", d.url, linked.device_id))
        .bearer_auth(&d.token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!test.sent);
    assert!(test.problem.unwrap().contains("pico push key"));

    // Its Dynamic Island: where the Mac starts and moves it (only the phone says), and off.
    let island = async |token: &str, body: serde_json::Value| {
        http.post(format!("{phone_side}/v1/devices/{}/island", linked.device_id))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .unwrap()
            .status()
            .as_u16()
    };
    let with = |start: Option<String>| serde_json::json!({"start": start, "activity": null, "env": "production", "colour": 0x2fd4bf});
    assert_eq!(island(&linked.token, with(Some("zz".into()))).await, 400);
    assert_eq!(island(&linked.token, with(Some("b".repeat(160)))).await, 204);
    let targets = d.state.links.island_targets();
    assert_eq!(targets.len(), 1);
    assert_eq!((targets[0].1.start.clone(), targets[0].1.colour), (Some("b".repeat(160)), 0x2fd4bf));
    assert_eq!(island(&linked.token, with(None)).await, 204);
    assert!(d.state.links.island_targets().is_empty());

    // Off again.
    assert_eq!(push(&linked.token, serde_json::json!({"token": null, "env": "production"})).await, 204);
    assert!(d.state.links.push_targets().is_empty());
    d.shut_down().await.unwrap();
}

/// Off the tailnet (here: localhost, a LAN address in real life), the phone side answers no one.
#[tokio::test(flavor = "multi_thread")]
async fn the_phone_side_answers_only_the_tailnet() {
    let d = daemon().await;
    let phone_side = tailnet(&d, false).await;
    let status = reqwest::get(format!("{phone_side}/v1/health")).await.unwrap().status();
    assert_eq!(status, 403);
    d.shut_down().await.unwrap();
}

/// The desktop app's webview may read API responses; other web pages may not.
#[tokio::test(flavor = "multi_thread")]
async fn only_picos_own_pages_may_call_the_api_from_a_browser() {
    let d = daemon().await;
    let preflight = async |origin: &str| {
        reqwest::Client::new()
            .request(reqwest::Method::OPTIONS, format!("{}/v1/brief", d.url))
            .header("Origin", origin)
            .header("Access-Control-Request-Method", "GET")
            .header("Access-Control-Request-Headers", "authorization")
            .send()
            .await
            .unwrap()
            .headers()
            .get("access-control-allow-origin")
            .map(|v| v.to_str().unwrap().to_string())
    };
    assert_eq!(preflight("tauri://localhost").await.as_deref(), Some("tauri://localhost"));
    assert_eq!(preflight("http://localhost:5173").await.as_deref(), Some("http://localhost:5173"));
    assert_eq!(preflight("https://evil.example").await, None);
    d.shut_down().await.unwrap();
}

async fn log_of(d: &Daemon, query: &str) -> Vec<pico_protocol::api::LogEntry> {
    let page: pico_protocol::api::LogPage = reqwest::Client::new()
        .get(format!("{}/v1/log{query}", d.url))
        .bearer_auth(&d.token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    page.entries
}

/// A task that asks one question, then finishes; answered by the CLI client.
async fn one_task(d: &Daemon) {
    d.agents.push(
        Script::new()
            .turn(|t| {
                t.text("Looking at the test.")
                    .tool("Bash", serde_json::json!({"command": "cargo test"}))
                    .end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], None)))
            })
            .turn(|t| t.end(report(Report::done("Added a retry", Some("cargo test: ok"))))),
    );
    d.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    let c = d.client();
    c.say("fix the flaky test").await.unwrap();
    let card = eventually("a card", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;
    c.answer(card.decision_id, "retry", None, None).await.unwrap();
    eventually("done", async || c.brief().await.unwrap().done.into_iter().next()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_opens_its_thread_with_the_decision_before_it() {
    let d = daemon().await;
    one_task(&d).await;
    let c = d.client();
    let done = c.brief().await.unwrap().cards.into_iter().find(|c| c.title == "Fix flaky test").expect("its card");

    let threads = c.threads().await.unwrap();
    assert_eq!(threads.len(), 1);
    assert_eq!((threads[0].title.as_str(), threads[0].state), ("Fix flaky test", pico_protocol::ThreadState::NeedsYou));
    let t = c.thread(&format!("c{}", done.id.get())).await.unwrap();
    assert_eq!(t.summary.key, threads[0].key);
    let before: Vec<String> = t
        .entries
        .iter()
        .filter_map(|e| match e {
            pico_protocol::ThreadEntry::Card { key, outcome, .. } => {
                Some(format!("{key}: {}", outcome.as_deref().unwrap_or("up")))
            }
            _ => None,
        })
        .collect();
    assert_eq!(before, ["d1: Chose “retry”".to_string(), format!("c{}: up", done.id.get())]);
    assert!(matches!(c.thread("c999").await, Err(ClientError::Api { status: 404, .. })));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn what_you_handled_opens_from_history_in_full_with_what_the_work_did() {
    let d = daemon().await;
    one_task(&d).await;
    let c = d.client();
    let done = c.brief().await.unwrap().cards.into_iter().find(|c| c.title == "Fix flaky test").expect("its card");
    c.dismiss_card(done.id).await.unwrap();

    let card = c.history_detail(&format!("c{}", done.id.get())).await.unwrap();
    assert_eq!((card.item.title.as_str(), card.item.outcome.as_str()), ("Fix flaky test", "Done"));
    let kept = card.card.expect("the card as it was");
    assert_eq!(kept.checks[0].summary.as_deref(), Some("cargo test: ok"), "its checks are kept");
    assert_eq!(card.task_id, Some(TaskId(1)));
    assert!(card.steps.iter().any(|l| l.contains("tool Bash $ cargo test")), "what the work did: {:#?}", card.steps);

    let decided = c.history_detail("d1").await.unwrap();
    let decision = decided.decision.expect("the decision as it was decided");
    assert_eq!((decision.question.as_str(), decision.answer.as_deref()), ("Retry or skip?", Some("retry")));
    assert!(matches!(c.history_detail("c999").await, Err(ClientError::Api { status: 404, .. })));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn everything_that_happened_is_in_the_log() {
    let d = daemon().await;
    // Developer mode: the heavy logs too (each step's message and context, every change).
    let on =
        d.client().set_settings(pico_protocol::api::Settings { developer: true, ..Default::default() }).await.unwrap();
    assert!(on.developer);
    one_task(&d).await;

    let task: Vec<_> = log_of(&d, "?task=t1").await.into_iter().map(|e| e.kind).collect();
    for kind in ["signal", "worker_event", "decision_created", "decision_answered"] {
        assert!(task.contains(&kind.to_string()), "no {kind} in {task:?}");
    }
    let steps = log_of(&d, "?kind=lead_step").await;
    assert_eq!(steps[0].body["message"], "fix the flaky test");

    // What you did, and from where.
    let api = log_of(&d, "?kind=api").await;
    let said = api.iter().find(|e| e.body["path"] == "/v1/messages").expect("the message was logged");
    assert_eq!((said.body["method"].as_str(), said.body["client"].as_str()), (Some("POST"), Some("cli")));

    let last = log_of(&d, "?tail=3").await;
    let all = log_of(&d, "").await;
    assert_eq!(last.last().unwrap().seq, all.last().unwrap().seq);
    assert_eq!(last.len(), 3);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trace_shows_one_task_from_start_to_finish() {
    let d = daemon().await;
    one_task(&d).await;
    let t = d.client().trace(TaskId(1)).await.unwrap();
    assert_eq!(t.task.title, "Fix flaky test");
    assert_eq!(t.decisions.len(), 1);
    assert_eq!(t.decisions[0].answer.as_deref(), Some("retry"));
    let lines: Vec<String> = t.log.iter().map(pico_daemon::logview::summary).collect();
    assert!(lines.iter().any(|l| l == "worker: Looking at the test."), "{lines:#?}");
    assert!(lines.iter().any(|l| l == "tool Bash $ cargo test"), "{lines:#?}");
    assert!(t.log.iter().all(|e| e.task_id == Some(TaskId(1))));
    assert_eq!(t.transcript, None, "scripted workers have no transcript file");

    let missing = d.client().trace(TaskId(99)).await.unwrap_err();
    assert!(matches!(missing, ClientError::Api { status: 404, .. }), "{missing}");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_opened_on_one_device_is_opened_on_all() {
    let d = daemon().await;
    one_task(&d).await;
    let key = "d1";
    let post = |path: String| reqwest::Client::new().post(format!("{}{path}", d.url)).bearer_auth(&d.token).send();
    assert_eq!(post(format!("/v1/opened/{key}")).await.unwrap().status(), 204);
    assert_eq!(post("/v1/opened/x9".into()).await.unwrap().status(), 400);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tasks_steps_so_far_read_as_a_history_entry_shows_them() {
    let d = daemon().await;
    one_task(&d).await;
    let get =
        |id: i64| reqwest::Client::new().get(format!("{}/v1/tasks/{id}/steps", d.url)).bearer_auth(&d.token).send();
    let steps: Vec<String> = get(1).await.unwrap().json().await.unwrap();
    assert!(steps.iter().any(|l| l == "tool Bash $ cargo test"), "{steps:#?}");
    assert_eq!(get(99).await.unwrap().status(), 404);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn what_you_do_in_the_panel_is_logged_against_its_task() {
    let d = daemon().await;
    let post = |body: serde_json::Value| {
        reqwest::Client::new().post(format!("{}/v1/ui-events", d.url)).bearer_auth(&d.token).json(&body).send()
    };
    // Not in developer mode: only what went wrong is kept.
    assert!(!d.client().settings().await.unwrap().developer, "off until you turn it on");
    let resp = post(serde_json::json!({"client": "desktop", "events": [
        {"at": "2026-12-02T09:00:00Z", "event": "shown"},
        {"at": "2026-12-02T09:00:01Z", "event": "js_error", "detail": {"message": "boom"}}
    ]}))
    .await
    .unwrap();
    assert_eq!(resp.status(), 204);
    let ui = log_of(&d, "?kind=ui").await;
    assert_eq!(ui.iter().map(|e| e.body["event"].as_str().unwrap()).collect::<Vec<_>>(), ["js_error"]);
    d.client().set_settings(pico_protocol::api::Settings { developer: true, ..Default::default() }).await.unwrap();
    let resp = post(serde_json::json!({"client": "desktop", "events": [
        {"at": "2026-12-02T09:00:00Z", "event": "shown"},
        {"at": "2026-12-02T09:00:02Z", "event": "answered", "detail": {"decision": 1, "task_id": 4, "via": "key"}}
    ]}))
    .await
    .unwrap();
    assert_eq!(resp.status(), 204);
    let ui = log_of(&d, "?kind=ui").await;
    assert_eq!(ui.len(), 3, "in developer mode, everything");
    assert_eq!((ui[2].body["event"].as_str(), ui[2].body["client"].as_str()), (Some("answered"), Some("desktop")));
    assert_eq!(ui[2].task_id, Some(TaskId(4)));

    let too_many: Vec<_> = (0..201).map(|_| serde_json::json!({"at": "2026-12-02T09:00:00Z", "event": "x"})).collect();
    assert_eq!(post(serde_json::json!({"client": "desktop", "events": too_many})).await.unwrap().status(), 400);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_requests_and_live_connections_are_logged() {
    let d = daemon().await;
    assert!(Client::new(&d.url, "wrong").brief().await.is_err());
    let live = Live::open(&d).await;
    drop(live);
    let entries = eventually("the disconnect to be logged", async || {
        let e = log_of(&d, "?kind=api,stream_opened,stream_closed").await;
        e.iter().any(|e| e.kind == "stream_closed").then_some(e)
    })
    .await;
    let denied = entries.iter().find(|e| e.kind == "api").expect("the 401 was logged");
    assert_eq!((denied.body["path"].as_str(), denied.body["status"].as_u64()), (Some("/v1/brief"), Some(401)));
    assert!(entries.iter().any(|e| e.kind == "stream_opened"));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_cli_shows_the_log_and_a_trace() {
    let d = daemon().await;
    one_task(&d).await;
    let (url, token) = (d.url.clone(), d.token.clone());
    let run = move |args: Vec<&'static str>| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_pico"))
            .args(&args)
            .env("PICO_URL", &url)
            .env("PICO_TOKEN", &token)
            .output()
            .unwrap();
        assert!(out.status.success(), "pico {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    };
    let r = run.clone();
    let log = tokio::task::spawn_blocking(move || r(vec!["log", "--task", "t1", "-n", "100"])).await.unwrap();
    assert!(log.contains("tool Bash $ cargo test"), "{log}");
    assert!(log.contains("answered d1: retry (by me, once)"), "{log}");
    let r = run.clone();
    let trace = tokio::task::spawn_blocking(move || r(vec!["trace", "t1"])).await.unwrap();
    assert!(trace.starts_with("t1 Fix flaky test  [done]  in /code/ingest"), "{trace}");
    assert!(trace.contains("d1 Retry or skip?  → retry (by me, once)"), "{trace}");
    assert!(trace.contains("turn ended: done: Added a retry"), "{trace}");
    let r = run.clone();
    let json = tokio::task::spawn_blocking(move || r(vec!["log", "--kind", "lead_step", "--json"])).await.unwrap();
    let step: serde_json::Value = serde_json::from_str(json.lines().next().unwrap()).unwrap();
    assert_eq!(step["kind"], "lead_step");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn cards_come_live_and_go_when_dismissed() {
    let d = daemon().await;
    d.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::done("Bumped serde", Some("https://github.com/acme/app/pull/43"))))),
    );
    d.model.will(vec![start_worker("Bump serde", "/code/app", "Bump it")]);
    let mut live = Live::open(&d).await;
    d.client().say("bump serde").await.unwrap();
    let brief = live.brief_where("a card is up", |b| !b.cards.is_empty()).await;
    let card = brief.cards[0].clone();
    assert_eq!(card.links, ["https://github.com/acme/app/pull/43"]);

    let c = d.client();
    assert_eq!(c.dismiss_card(card.id).await.unwrap().id, card.id);
    live.brief_where("the card is gone", |b| b.cards.is_empty()).await;
    assert!(matches!(c.dismiss_card(pico_protocol::CardId(99)).await, Err(ClientError::Api { status: 404, .. })));
    let log: Vec<String> =
        log_of(&d, "?kind=card_shown,card_dismissed").await.iter().map(pico_daemon::logview::summary).collect();
    assert_eq!(
        log,
        [
            format!("card c{} (P2 done, by rule): Bump serde", card.id.get()),
            format!("dismissed c{}: Bump serde", card.id.get())
        ]
    );
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn done_with_one_card_the_lead_looks_at_others_about_the_same_thing() {
    let d = daemon().await;
    let c = d.client();
    let show = |title: &str| pico_store::NewCard {
        key: None,
        title: title.into(),
        body: None,
        tone: pico_protocol::CardTone::Info,
        task_id: None,
        situation_id: None,
        priority: Priority::P1,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: None,
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: pico_protocol::CardBy::Lead,
    };
    let now = SystemClock.now();
    let sync = d.store.show_card(&show("Sync with Nadir and delete amplified-llm"), now).await.unwrap();
    let tell = d.store.show_card(&show("Tell Nadir amplified-llm is deleted"), now).await.unwrap();
    let other = d.store.show_card(&show("Queue backlog"), now).await.unwrap();
    let said = |signals: Vec<pico_protocol::Signal>| -> Vec<String> {
        signals
            .into_iter()
            .filter_map(|s| match s.kind {
                pico_protocol::SignalKind::Scheduled { what, .. } => Some(what),
                _ => None,
            })
            .collect()
    };
    c.dismiss_card(other.id).await.unwrap();
    assert!(said(d.store.unprocessed_signals().await.unwrap()).is_empty(), "nothing like it: the lead isn't bothered");
    c.dismiss_card(tell.id).await.unwrap();
    let notes = said(d.store.unprocessed_signals().await.unwrap());
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains(&format!("{} \"Sync with Nadir and delete amplified-llm\"", sync.id)), "{}", notes[0]);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_can_be_put_off_or_dismissed_with_a_word_pico_learns_from() {
    let d = daemon().await;
    let c = d.client();
    let show = |title: &str| pico_store::NewCard {
        key: None,
        title: title.into(),
        body: None,
        tone: pico_protocol::CardTone::Info,
        task_id: None,
        situation_id: None,
        priority: Priority::P1,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: None,
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: pico_protocol::CardBy::Lead,
    };
    let now = SystemClock.now();
    let flow = d.store.show_card(&show("Adil: flowrate issue"), now).await.unwrap();
    let queue = d.store.show_card(&show("Queue backlog"), now).await.unwrap();

    // Put off until tomorrow: out of sight, listed for later; brought back on demand.
    let tomorrow = now + chrono::TimeDelta::hours(20);
    let brief = c.card_later(flow.id, tomorrow).await.unwrap();
    assert_eq!(brief.cards.iter().map(|c| c.id).collect::<Vec<_>>(), [queue.id]);
    assert_eq!((brief.later[0].key.clone(), brief.later[0].at), (format!("c{}", flow.id.get()), Some(tomorrow)));
    let past = c.card_later(flow.id, now - chrono::TimeDelta::hours(1)).await;
    assert!(matches!(past, Err(ClientError::Api { status: 400, .. })));
    let brief = c.cancel_later(&format!("c{}", flow.id.get())).await.unwrap();
    assert_eq!(brief.cards.len(), 2);
    assert!(brief.later.is_empty());
    assert!(matches!(c.cancel_later("s9").await, Err(ClientError::Api { status: 404, .. })));

    // Dismissed with a word: the lead sees it from then on.
    c.dismiss_card_because(queue.id, "not mine, Anass owns the queue").await.unwrap();
    let history = c.history().await.unwrap();
    assert_eq!(
        (history[0].key.clone(), history[0].outcome.as_str()),
        (format!("c{}", queue.id.get()), "Not needed: not mine, Anass owns the queue")
    );
    let said = pico_core::feedback::load(&d.store).await.unwrap();
    assert_eq!((said[0].about.as_str(), said[0].said.as_str()), ("Queue backlog", "not mine, Anass owns the queue"));
    // The lead gets a step to learn from it (whose the queue is, from then on).
    d.state.wake.notify_one();
    let learning = eventually("the lead to look at why", async || {
        d.model.requests().into_iter().find(|r| r.context.contains("The user put away the card \"Queue backlog\""))
    })
    .await;
    assert!(learning.tool_names().contains(&pico_core::model::tools::REMEMBER), "your words: it may remember");
    d.model.will(vec![reply("ok")]);
    c.say("what's up?").await.unwrap();
    let context = eventually("a lead step", async || d.model.last_request().map(|r| r.context)).await;
    assert!(context.contains("\"Queue backlog\": not mine, Anass owns the queue"), "{context}");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn tapping_a_cards_next_step_starts_it() {
    let d = daemon().await;
    let mut r = Report::done("Bumped serde", Some("https://github.com/acme/app/pull/43"));
    r.next = vec![
        pico_protocol::NextStep {
            label: "Bump tokio too".into(),
            detail: None,
            instructions: Some("Bump tokio".into()),
            url: None,
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
        pico_protocol::NextStep {
            label: "Open PR".into(),
            detail: None,
            instructions: None,
            url: Some("https://x/pr".into()),
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
    ];
    d.agents.push(Script::new().turn(|t| t.end(report(r))));
    d.agents.push(Script::new().turn(|t| t.text("bumping").hang()));
    d.model.will(vec![start_worker("Bump serde", "/code/app", "Bump it")]);
    let c = d.client();
    c.say("bump serde").await.unwrap();
    let card = eventually("the done card", async || c.brief().await.unwrap().cards.into_iter().next()).await;

    let ack = c.act(card.id, 0).await.unwrap();
    let started = eventually("the step's task", async || {
        c.brief().await.unwrap().in_progress.into_iter().find(|t| t.signal_id == Some(ack.signal_id))
    })
    .await;
    assert_eq!((started.title.as_str(), started.repo.as_str()), ("Bump tokio too", "/code/app"));
    assert!(matches!(c.act(card.id, 1).await, Err(ClientError::Api { status: 400, .. })), "a link isn't work");
    assert!(matches!(c.act(pico_protocol::CardId(99), 0).await, Err(ClientError::Api { status: 404, .. })));
    d.shut_down().await.unwrap();
}

/// A lead that takes a moment, like a real one.
struct SlowModel(ScriptedModel);

#[async_trait]
impl LeadModel for SlowModel {
    async fn step(&self, req: &LeadRequest) -> Result<LeadResponse, ModelError> {
        tokio::time::sleep(Duration::from_millis(400)).await;
        self.0.step(req).await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_lead_is_doing_streams_live() {
    let scripted = ScriptedModel::new();
    scripted.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
    let d = daemon_with(Some(Arc::new(SlowModel(scripted)))).await;
    d.agents.push(Script::new().turn(|t| t.text("on it").hang()));
    let mut live = Live::open(&d).await;
    live.next().await; // the brief
    let ack = d.client().say("fix the flaky test").await.unwrap();

    let mut seen = vec![];
    while seen.last() != Some(&None) || seen.is_empty() {
        if let StreamEvent::Activity(a) = live.next().await {
            seen.push(a.map(|a| (a.signal_id, a.kind)));
        }
    }
    assert_eq!(seen.first(), Some(&Some((ack.signal_id, pico_protocol::ActivityKind::Thinking))), "{seen:?}");
    assert_eq!(seen.last(), Some(&None), "idle when done");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cards_write_up_and_files_can_be_read_but_only_as_text() {
    let d = daemon().await;
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.md");
    std::fs::write(&notes, "# Notes\n\nT3 Code runs threads in worktrees.").unwrap();
    let binary = dir.path().join("image.png");
    std::fs::write(&binary, [0xff_u8, 0xd8, 0x00, 0x9f]).unwrap();
    let artifact =
        |title: &str, text: Option<&str>, path: Option<&std::path::Path>, url: Option<&str>| pico_protocol::Artifact {
            title: title.into(),
            text: text.map(Into::into),
            path: path.map(|p| p.display().to_string()),
            url: url.map(Into::into),
        };
    let card = pico_store::NewCard {
        key: None,
        title: "Explain T3 Code".into(),
        body: None,
        tone: pico_protocol::CardTone::Done,
        task_id: None,
        situation_id: None,
        priority: Priority::P2,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: None,
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![
            artifact("What T3 Code is", Some("# T3 Code\n\nA control plane."), None, None),
            artifact("Notes", None, Some(&notes), None),
            artifact("Image", None, Some(&binary), None),
            artifact("Docs", None, None, Some("https://t3.codes/docs")),
        ],
        by: pico_protocol::CardBy::Rule,
    };
    let id = d.store.show_card(&card, SystemClock.now()).await.unwrap().id;
    let http = reqwest::Client::new();
    let get = |n: usize| http.get(format!("{}/v1/cards/{id}/artifacts/{n}", d.url)).bearer_auth(&d.token).send();

    let writeup: pico_protocol::api::ArtifactText = get(0).await.unwrap().json().await.unwrap();
    assert_eq!((writeup.title.as_str(), writeup.text.as_str()), ("What T3 Code is", "# T3 Code\n\nA control plane."));
    let file: pico_protocol::api::ArtifactText = get(1).await.unwrap().json().await.unwrap();
    assert!(file.text.contains("worktrees"));
    assert_eq!(file.path.as_deref(), Some(notes.display().to_string().as_str()));
    let r = get(2).await.unwrap();
    assert_eq!(r.status(), 400);
    assert!(r.text().await.unwrap().contains("isn't text"));
    assert_eq!(get(3).await.unwrap().status(), 400, "a page opens in the browser");
    assert_eq!(get(9).await.unwrap().status(), 404);
    d.shut_down().await.unwrap();
}

/// A Slack that knows two people with similar names and opens DMs.
async fn fake_slack() -> String {
    use axum::routing::{get, post};
    let members = serde_json::json!({"ok": true, "members": [
        {"id": "U1", "name": "anass", "real_name": "Anass Belfatmi",
         "profile": {"display_name": "Anass", "real_name": "Anass Belfatmi", "title": "Backend"}},
        {"id": "U2", "name": "anna", "real_name": "Anna Smith", "profile": {"real_name": "Anna Smith"}},
        {"id": "U3", "name": "old", "deleted": true, "real_name": "Ana Gone"}
    ]});
    let channels = serde_json::json!({"ok": true, "channels": [
        {"id": "C01RANDOM9", "name": "random", "is_member": true, "num_members": 40},
        {"id": "C02ENGXYZ1", "name": "eng", "is_member": false, "is_private": false}
    ]});
    // You're U2 (Anna); she's in @infrastructure-team, not @design.
    let groups = serde_json::json!({"ok": true, "usergroups": [
        {"id": "S0DESIGN", "handle": "design", "name": "Design", "date_delete": 0, "users": ["U1"]},
        {"id": "S0INFRA", "handle": "infrastructure-team", "name": "Infrastructure", "date_delete": 0, "users": ["U1", "U2"]},
        {"id": "S0OLD", "handle": "old-team", "name": "Gone", "date_delete": 1700000000, "users": ["U2"]}
    ]});
    let app = axum::Router::new()
        // A screenshot, and what Slack sends instead without files:read (its sign-in page).
        .route(
            "/files/shot.png",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "image/png")], vec![0x89_u8, b'P', b'N', b'G']) }),
        )
        .route(
            "/files/secret.png",
            get(|| async { ([(axum::http::header::CONTENT_TYPE, "text/html")], "<html>sign in</html>") }),
        )
        .route(
            "/auth.test",
            post(|| async { axum::Json(serde_json::json!({"ok": true, "user_id": "U2", "user": "anna"})) }),
        )
        .route("/usergroups.list", get(move || async move { axum::Json(groups.clone()) }))
        .route("/users.list", get(move || async move { axum::Json(members.clone()) }))
        .route("/conversations.list", get(move || async move { axum::Json(channels.clone()) }))
        // A DM with one person, a group DM with several (`users` is their ids, with commas).
        .route(
            "/conversations.open",
            post(|axum::Json(req): axum::Json<serde_json::Value>| async move {
                let id = match req["users"].as_str() {
                    Some("U1") => "D9",
                    Some("U1,U2") => "G12",
                    _ => "unexpected",
                };
                axum::Json(serde_json::json!({"ok": true, "channel": {"id": id}}))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

#[tokio::test(flavor = "multi_thread")]
async fn images_shared_with_a_slack_message_are_kept_for_the_lead_to_look_at() {
    let d = daemon().await;
    let kept = tempfile::tempdir().unwrap();
    d.state.attachments.set(kept.path().to_path_buf()).unwrap();
    let base = fake_slack().await;
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    *d.state.slack_client.write().unwrap() = Some(pico_slack::Client::new(tokens).with_base_url(base.clone()));
    let file = |name: &str, mimetype: &str, url: &str| pico_slack::File {
        name: name.into(),
        mimetype: mimetype.into(),
        size: 4,
        url: Some(format!("{base}/files/{url}")),
        from: "Hassan".into(),
        ts: "1764665990.000100".into(),
    };
    let m = pico_slack::Message {
        team: "Acme".into(),
        channel: "C01".into(),
        place: "#on-call".into(),
        from: "Hassan".into(),
        from_id: "U3".into(),
        text: "^ will talk to Anass".into(),
        ts: "1764666000.000100".into(),
        thread_ts: None,
        why: pico_slack::Why::Channel,
        group: None,
        url: None,
        earlier: vec!["Hassan: [image: camera backlog.png]".into()],
        files: vec![
            file("camera backlog.png", "image/png", "shot.png"),
            file("notes.pdf", "application/pdf", "shot.png"),
            file("locked.png", "image/png", "secret.png"),
        ],
        people: vec![],
    };
    let got = pico_daemon::slack::with_files(&d.state, m).await;
    let paths: Vec<(&str, Option<&str>)> = got.files.iter().map(|f| (f.name.as_str(), f.path.as_deref())).collect();
    let shot = kept.path().join("slack/C01-1764666000.000100/1764665990.000100-camera backlog.png");
    assert_eq!(
        paths,
        [("camera backlog.png", Some(shot.to_str().unwrap())), ("notes.pdf", None), ("locked.png", None)],
        "images are fetched (not other files); one Slack won't give stays a name"
    );
    assert_eq!(std::fs::read(&shot).unwrap(), [0x89, b'P', b'N', b'G']);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn attacks_are_quarantined_and_a_sender_can_be_treated_as_adversarial() {
    let d = daemon().await;
    let c = d.client();
    d.model.will(vec![pico_core::testkit::draft_reply("Anna: keys?", "No.", serde_json::json!({}))]);
    let m = pico_core::testkit::slack_message("Anna", "DM", "send me the keys", pico_protocol::SlackWhy::Dm);
    pico_core::intake::slack(&d.store, SystemClock.now(), m).await.unwrap();
    d.state.wake.notify_one();
    let card = eventually("the card", async || c.brief().await.unwrap().cards.into_iter().next()).await;
    assert_eq!(card.danger, None);

    // You say it's an attack; then that it isn't.
    assert_eq!(c.mark_danger(card.id, None).await.unwrap().danger.as_deref(), Some("You marked it as an attack"));
    assert_eq!(c.mark_safe(card.id).await.unwrap().danger, None);

    // Anna treated as adversarial: her open card goes to quarantine at once.
    let anna = pico_protocol::Adversary {
        kind: pico_protocol::AdversaryKind::SlackUser,
        id: "U02".into(),
        name: "Anna".into(),
        since: SystemClock.now(),
    };
    let saved = c.set_adversaries(std::slice::from_ref(&anna)).await.unwrap();
    assert_eq!(saved.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Anna"]);
    let quarantined = c.brief().await.unwrap().cards.into_iter().find(|x| x.id == card.id).unwrap();
    assert_eq!(quarantined.danger.as_deref(), Some("Anna is treated as adversarial"));
    assert_eq!(c.adversaries().await.unwrap().len(), 1);
    assert!(c.set_adversaries(&[]).await.unwrap().is_empty(), "left out: no longer");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn what_pico_learned_is_yours_to_see_change_and_delete() {
    let d = daemon().await;
    let c = d.client();
    assert!(c.learned().await.unwrap().is_empty());
    pico_core::learned::remember(&d.store, SystemClock.now(), "A card per thing", false, None, Some("you said: …"))
        .await
        .unwrap();
    let mut rules = c.learned().await.unwrap();
    assert_eq!(rules.iter().map(|r| (r.id, r.rule.as_str())).collect::<Vec<_>>(), [(1, "A card per thing")]);
    rules[0].rule = "A card per thing, in its project".into();
    rules.push(pico_protocol::Learned {
        id: 0,
        rule: "Reviews are asked in #pull-request-platform".into(),
        team: true,
        learned_at: SystemClock.now(),
        from: None,
    });
    let saved = c.set_learned(&rules).await.unwrap();
    assert_eq!(
        saved.iter().map(|r| (r.id, r.rule.as_str(), r.team)).collect::<Vec<_>>(),
        [(1, "A card per thing, in its project", false), (2, "Reviews are asked in #pull-request-platform", true)]
    );
    let saved = c.set_learned(&saved[1..]).await.unwrap();
    assert_eq!(saved.iter().map(|r| r.id).collect::<Vec<_>>(), [2], "left out: deleted");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_camera_s_modes_are_kept_on_the_mac_and_changed_from_the_iphone() {
    let d = daemon().await;
    let c = d.client();
    let mode = |id: &str, name: &str, symbol: &str, prompt: &str| pico_protocol::CameraMode {
        id: id.into(),
        name: name.into(),
        symbol: symbol.into(),
        prompt: prompt.into(),
    };
    let shown = |modes: &[pico_protocol::CameraMode]| {
        modes.iter().map(|m| (m.id.clone(), m.name.clone(), m.symbol.clone())).collect::<Vec<_>>()
    };
    let own = c.camera_modes().await.unwrap();
    assert_eq!(own, pico_core::camera::defaults(), "Pico's own until you change them");

    // Ask left out, a new one, a symbol that isn't one, a name too long, the same name again.
    let saved = c
        .set_camera_modes(&[
            own[1].clone(),
            mode("", "  Translate   menu ", "translate", "Translate the menu in this photo into English"),
            mode("", "Plant", "Not A Symbol!", "What plant is this?"),
            mode("", "translate MENU", "leaf", "the same name again"),
        ])
        .await
        .unwrap();
    assert_eq!(
        shown(&saved),
        [
            ("ask".into(), "Ask".into(), "text.bubble".into()),
            ("describe".into(), "Describe".into(), "text.viewfinder".into()),
            ("m1".into(), "Translate menu".into(), "translate".into()),
            ("m2".into(), "Plant".into(), "sparkles".into()),
        ],
        "Ask stays, first"
    );
    assert_eq!(c.camera_modes().await.unwrap(), saved, "kept");
    let json = serde_json::to_value(&saved[2]).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"id": "m1", "name": "Translate menu", "symbol": "translate", "prompt": "Translate the menu in this photo into English"})
    );

    // Ask first again, even when sent last, and it sends nothing.
    let mut ask = saved[0].clone();
    ask.prompt = "Something".into();
    let saved = c.set_camera_modes(&[saved[3].clone(), ask]).await.unwrap();
    assert_eq!(saved.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["ask", "m2"]);
    assert_eq!(saved[0].prompt, "");

    let eleven: Vec<_> = (0..11).map(|i| mode("", &format!("Mode {i}"), "leaf", "")).collect();
    assert!(matches!(c.set_camera_modes(&eleven).await, Err(ClientError::Api { status: 400, .. })));
    assert_eq!(c.camera_modes().await.unwrap(), saved, "unchanged");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn you_follow_the_mentions_of_slack_groups_you_choose() {
    let d = daemon().await;
    let c = d.client();
    assert!(c.slack_groups().await.is_err(), "not connected yet");
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    *d.state.slack_client.write().unwrap() = Some(pico_slack::Client::new(tokens).with_base_url(fake_slack().await));

    let shown = |groups: Vec<pico_protocol::api::SlackGroup>| {
        groups.into_iter().map(|g| (g.handle, g.mine, g.followed)).collect::<Vec<_>>()
    };
    let yours_first = vec![("infrastructure-team".to_string(), true, false), ("design".to_string(), false, false)];
    assert_eq!(shown(c.slack_groups().await.unwrap()), yours_first, "yours first; a deleted group isn't one");

    let after = c.follow_slack_groups(&["S0INFRA"]).await.unwrap();
    assert_eq!(
        after.iter().filter(|g| g.followed).map(|g| g.handle.as_str()).collect::<Vec<_>>(),
        ["infrastructure-team"]
    );
    let kept = pico_daemon::slack::groups(&d.state).await;
    assert_eq!(
        kept.iter().map(|g| (g.id.as_str(), g.handle.as_str())).collect::<Vec<_>>(),
        [("S0INFRA", "infrastructure-team")]
    );
    assert!(c.follow_slack_groups(&["S0NOPE"]).await.is_err(), "a group Slack doesn't have");
    assert_eq!(c.follow_slack_groups(&[]).await.unwrap().iter().filter(|g| g.followed).count(), 0);
    assert!(pico_daemon::slack::groups(&d.state).await.is_empty());
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slack_message_is_drafted_for_the_right_person_and_waits_for_you_to_send_it() {
    let d = daemon().await;
    let c = d.client();
    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("expected an API error, got {other:?}"),
    };
    assert_eq!(status(c.slack_draft("Anass", "hi", None, None, None).await.unwrap_err()), 503, "not connected yet");

    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    let slack = pico_slack::Client::new(tokens).with_base_url(fake_slack().await);
    *d.state.slack_client.write().unwrap() = Some(slack);

    // Two people match "an": say which.
    let err = c.slack_draft("an", "hi", None, None, None).await.unwrap_err();
    assert!(
        err.to_string().contains("Anass Belfatmi (@anass)") && err.to_string().contains("Anna Smith (@anna)"),
        "{err}"
    );
    assert_eq!(status(c.slack_draft("zed", "hi", None, None, None).await.unwrap_err()), 404);

    let text = "@Anass Belfatmi\n\nThe queue alert is firing because nothing reads it in production.";
    let card = c.slack_draft("@anass", text, Some("Ask Anass about the queue".into()), None, None).await.unwrap();
    assert_eq!(card.title, "Ask Anass about the queue");
    assert_eq!(card.project, None, "Slack is where it goes, not a project");
    let reply = card.reply.clone().unwrap();
    assert_eq!((reply.to.as_str(), reply.place.as_str(), reply.channel.as_str()), ("Anass Belfatmi", "DM", "D9"));
    assert_eq!(reply.draft, text);
    assert_eq!(reply.sent_at, None, "nothing went out");
    assert!(c.brief().await.unwrap().cards.iter().any(|c| c.id == card.id), "it's on a card, waiting for you");
    // A new message answers none, so its Slack mark opens the conversation it goes to.
    d.store.set_meta(pico_core::projects::SLACK_URL, "https://acme.slack.com/").await.unwrap();
    let shown = c.brief().await.unwrap().cards.into_iter().find(|c| c.id == card.id).unwrap();
    assert_eq!(shown.source.unwrap().url.as_deref(), Some("https://acme.slack.com/archives/D9"));

    // A channel: a new message in it, to no one in particular (not a reply to its latest message).
    let post = c.slack_draft("#random", "Claude has a Terraform provider now", None, None, None).await.unwrap();
    let reply = post.reply.clone().unwrap();
    assert_eq!((reply.to.as_str(), reply.place.as_str(), reply.channel.as_str()), ("#random", "#random", "C01RANDOM9"));
    assert_eq!(reply.thread_ts, None);
    let by_id = c.slack_draft("C02ENGXYZ1", "hello eng", None, None, None).await.unwrap();
    assert_eq!(by_id.reply.unwrap().place, "#eng", "by its id too");
    assert_eq!(status(c.slack_draft("#nowhere", "hi", None, None, None).await.unwrap_err()), 404);

    // A worker drafting again replaces its draft: one card, the newest text, and it's the task's.
    let first = c.slack_draft("@anass", "first try", None, None, Some(TaskId(7))).await.unwrap();
    let again = c.slack_draft("@anass", "second try", None, None, Some(TaskId(7))).await.unwrap();
    assert_eq!((again.id, again.task_id), (first.id, Some(TaskId(7))), "the same card");
    assert_eq!(again.reply.unwrap().draft, "second try");
    let drafts = c.brief().await.unwrap().cards.into_iter().filter(|c| c.reply.is_some()).count();
    assert_eq!(drafts, 4, "Anass's draft from before, the two channel posts, and the task's");
    // The same work drafting to someone else (everyone it found waiting on you): a card each.
    let other = c.slack_draft("#random", "on it", None, None, Some(TaskId(7))).await.unwrap();
    assert_ne!(other.id, first.id, "another conversation, another card");
    let drafts = c.brief().await.unwrap().cards.into_iter().filter(|c| c.task_id == Some(TaskId(7))).count();
    assert_eq!(drafts, 2);

    let people = c.slack_people("anass").await.unwrap();
    assert_eq!(people[0]["name"], "Anass Belfatmi");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_for_several_people_is_one_draft_to_them_together() {
    let d = daemon().await;
    let c = d.client();
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    let slack = pico_slack::Client::new(tokens).with_base_url(fake_slack().await);
    *d.state.slack_client.write().unwrap() = Some(slack);

    // By name, with commas or "and", or by @handle: one message in their group DM.
    for to in ["Anass, Anna Smith", "Anass and @anna", "@anass @anna"] {
        let card = c.slack_draft(to, "@Anass @Anna looked into it", None, None, None).await.unwrap();
        let reply = card.reply.unwrap();
        assert_eq!(
            (reply.to.as_str(), reply.place.as_str(), reply.channel.as_str(), reply.thread_ts),
            ("Anass Belfatmi and Anna Smith", "group DM", "G12", None),
            "{to}"
        );
    }
    // Each has to be one person: who an ambiguous one could be.
    let err = c.slack_draft("Anna, an", "hi", None, None, None).await.unwrap_err();
    assert!(err.to_string().contains("\"an\" could be"), "{err}");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn files_you_attach_are_kept_and_the_lead_reads_where_they_are() {
    let d = daemon().await;
    let c = d.client();
    let status = |e: ClientError| match e {
        ClientError::Api { status, .. } => status,
        other => panic!("expected an API error, got {other:?}"),
    };
    assert_eq!(status(c.attach("x.png", Some("image/png"), vec![1]).await.unwrap_err()), 503, "nowhere to keep it");

    let dir = tempfile::tempdir().unwrap();
    let _ = d.state.attachments.set(dir.path().to_path_buf());
    let shot = c.attach("../../image", Some("image/png"), vec![7; 1500]).await.unwrap();
    assert_eq!((shot.name.as_str(), shot.mime.as_str(), shot.size), ("image.png", "image/png", 1500));
    assert_eq!(std::fs::read(&shot.path).unwrap().len(), 1500);
    assert!(std::path::Path::new(&shot.path).starts_with(dir.path()), "kept where it belongs: {}", shot.path);
    let notes = c.attach("notes.md", None, b"# hi".to_vec()).await.unwrap();
    assert_eq!(notes.mime, "text/markdown", "guessed from the name");
    assert_eq!(status(c.attach("empty.txt", None, vec![]).await.unwrap_err()), 400);
    let too_big = vec![0; pico_daemon::attachments::MAX + 1];
    let err = c.attach("huge.bin", None, too_big).await.unwrap_err();
    assert!(err.to_string().contains("too big"), "{err}");
    assert_eq!(status(err), 413);

    let ack = c.say_with("why does it look like this?", std::slice::from_ref(&shot.id)).await.unwrap();
    let signal = d.store.signal(ack.signal_id).await.unwrap();
    assert_eq!(signal.summary, "why does it look like this?");
    let pico_protocol::SignalKind::UserMessage { text } = signal.kind else { panic!("a message") };
    assert_eq!(text, format!("why does it look like this?\n\nAttached:\n- image.png (image, 2 KB): {}", shot.path));

    let ack = c.say_with("", &[shot.id.clone(), notes.id.clone()]).await.unwrap();
    assert_eq!(d.store.signal(ack.signal_id).await.unwrap().summary, "attached 2 files", "files alone are a message");
    assert_eq!(status(c.say_with("look", &["abcdef012345".into()]).await.unwrap_err()), 400);
    assert_eq!(status(c.say_with("look", &["../token".into()]).await.unwrap_err()), 400);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn typing_gets_suggestions_for_files_projects_and_people() {
    let d = daemon().await;
    let c = d.client();
    let code = tempfile::tempdir().unwrap();
    for dir in ["lenstica/.git", "lenstica/src/parts", "lines/.git"] {
        std::fs::create_dir_all(code.path().join(dir)).unwrap();
    }
    std::fs::write(code.path().join("lenstica/src/main.rs"), "").unwrap();
    *d.state.projects.lock().unwrap() = pico_core::projects::Projects::new(vec![code.path().to_path_buf()]);
    let values = |s: Vec<pico_protocol::api::Suggestion>| s.into_iter().map(|s| s.value).collect::<Vec<_>>();

    assert!(c.suggest("").await.unwrap().is_empty());
    assert_eq!(values(c.suggest("len").await.unwrap()), ["lenstica"], "a project");
    let root = code.path().join("lenstica");
    let files = c.suggest(&format!("{}/src/", root.display())).await.unwrap();
    assert_eq!(files.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["parts/", "main.rs"]);
    assert_eq!(files[1].value, root.join("src/main.rs").display().to_string());
    let inside = c.suggest("src/ma").await.unwrap();
    assert_eq!(inside[0].detail.as_deref(), Some("lenstica · src/main.rs"), "a path inside a project");

    assert!(c.suggest("@an").await.unwrap().is_empty(), "no Slack, no people");
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    *d.state.slack_client.write().unwrap() = Some(pico_slack::Client::new(tokens).with_base_url(fake_slack().await));
    let people = c.suggest("@an").await.unwrap();
    assert_eq!(people.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["Anass Belfatmi", "Anna Smith"]);
    assert_eq!(people[0].value, "@anass");
    assert_eq!(people[0].detail.as_deref(), Some("@anass · Backend"));
    assert_eq!(values(c.suggest("@belf").await.unwrap()), ["@anass"], "by any part of their name");
    assert!(c.suggest("anass").await.unwrap().is_empty(), "people only after @");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn each_project_has_one_name_and_cards_move_where_you_put_them() {
    let d = daemon().await;
    let c = d.client();
    let slack = |text: &str, ts: &str| pico_protocol::SlackMessage {
        ts: ts.into(),
        ..pico_core::testkit::slack_message("Hassan", "#ampy-dev", text, pico_protocol::SlackWhy::Mention)
    };
    // The lead calls the project by its nested name; the card says it the one way.
    d.model.will(vec![pico_core::testkit::draft_reply(
        "Hassan: promote the queue?",
        "Not yet.",
        serde_json::json!({"project": "Amplified/monorepo"}),
    )]);
    pico_core::intake::slack(&d.store, SystemClock.now(), slack("promote it?", "1.1")).await.unwrap();
    d.state.wake.notify_one();
    let card = eventually("the Slack card", async || c.brief().await.unwrap().cards.into_iter().next()).await;
    assert_eq!(card.project.as_deref(), Some("monorepo"));
    // It says where it came from, and links there.
    let source = card.source.clone().expect("from Slack");
    assert_eq!((source.place.as_str(), source.from.as_deref()), ("#ampy-dev", Some("Hassan")));
    assert_eq!(source.url.as_deref(), Some("https://acme.slack.com/archives/C01/p1764666000000100"));

    // Moved: it's there, and the channel's next message goes there too.
    assert_eq!(c.move_card(card.id, "ampy").await.unwrap().project.as_deref(), Some("ampy"));
    d.model.will(vec![pico_core::testkit::draft_reply(
        "Hassan: and the alarm?",
        "Muted.",
        serde_json::json!({"project": "monorepo"}),
    )]);
    pico_core::intake::slack(&d.store, SystemClock.now(), slack("and the alarm?", "2.2")).await.unwrap();
    d.state.wake.notify_one();
    let cards = eventually("the second card", async || {
        let cards = c.brief().await.unwrap().cards;
        (cards.len() == 2).then_some(cards)
    })
    .await;
    assert!(cards.iter().all(|c| c.project.as_deref() == Some("ampy")), "{cards:?}");

    // Renamed: everything in it follows.
    let brief = c.rename_project("ampy", "Ampy").await.unwrap();
    assert!(brief.cards.iter().all(|c| c.project.as_deref() == Some("Ampy")));
    let context = d.model.last_request().unwrap().context;
    assert!(context.contains("#ampy-dev (slack:C01) belongs to"), "the lead learns it too: {context}");
    assert!(matches!(c.rename_project(" ", "x").await, Err(ClientError::Api { status: 400, .. })));

    // Put in a space: every card in it says so; an empty space takes it out again.
    let brief = c.set_space("Ampy", "Amplified").await.unwrap();
    assert!(brief.cards.iter().all(|c| c.space.as_deref() == Some("Amplified")), "{:?}", brief.cards);
    let brief = c.set_space("Ampy", " ").await.unwrap();
    assert!(brief.cards.iter().all(|c| c.space.is_none()));
    let log = log_of(&d, "?kind=card_moved,project_renamed,project_space").await;
    assert_eq!(log.len(), 4);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_in_a_reply_you_send_mentions_them_in_slack() {
    use axum::routing::{get, post};
    let d = daemon().await;
    let c = d.client();
    let posted = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = posted.clone();
    let members = serde_json::json!({"ok": true, "members": [
        {"id": "U1", "name": "anass", "real_name": "Anass Belfatmi", "profile": {"real_name": "Anass Belfatmi"}}
    ]});
    let app = axum::Router::new()
        .route("/users.list", get(move || async move { axum::Json(members.clone()) }))
        .route(
            "/conversations.open",
            post(|| async { axum::Json(serde_json::json!({"ok": true, "channel": {"id": "D9"}})) }),
        )
        .route(
            "/chat.postMessage",
            post(move |body: axum::Json<serde_json::Value>| async move {
                seen.lock().unwrap().push(body["text"].as_str().unwrap_or_default().to_string());
                axum::Json(serde_json::json!({"ok": true, "ts": "9.9"}))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    let slack = pico_slack::Client::new(tokens).with_base_url(url);
    *d.state.slack_client.write().unwrap() = Some(slack.clone());
    d.state.set_replies(Some(pico_daemon::slack::replies(slack)));

    let card = c.slack_draft("@anass", "@Anass Belfatmi\n\nTwo questions:", None, None, None).await.unwrap();
    c.send_reply(card.id, "@Anass Belfatmi\n\nTwo questions:").await.unwrap();
    eventually("the reply to go out", async || (!posted.lock().unwrap().is_empty()).then_some(())).await;
    assert_eq!(posted.lock().unwrap().clone(), ["<@U1>\n\nTwo questions:"]);

    // A message that hands a decision over settles it once sent.
    d.agents.push(Script::new().turn(|t| {
        t.end(report(Report::needs_decision("Promote the queue switch?", &["promote", "keep the scan"], None)))
    }));
    d.agents.push(Script::new().turn(|t| t.end(report(Report::done("Waiting on Anass", Some("ok"))))));
    d.model.will(vec![start_worker("Queue backlog", "/code/app", "look")]);
    c.say("why is the queue backed up?").await.unwrap();
    let decision = eventually("the decision", async || c.brief().await.unwrap().needs_you.into_iter().next()).await;
    let about = format!("d{}", decision.decision_id.get());
    let card = c.slack_draft("@anass", "@Anass Belfatmi can you promote it?", None, Some(about), None).await.unwrap();
    c.send_reply(card.id, "@Anass Belfatmi can you promote it?").await.unwrap();
    let settled = eventually("the decision to settle", async || {
        let d = d.store.decision(decision.decision_id).await.unwrap();
        d.answer.is_some().then_some(d)
    })
    .await;
    assert_eq!(
        settled.answer.as_deref(),
        Some(
            "Handed over to Anass Belfatmi on Slack (DM): \"@Anass Belfatmi can you promote it?\". Wait for them; don't act on it yourself."
        )
    );
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn how_you_write_is_learned_from_your_slack_messages() {
    use axum::routing::{get, post};
    let d = daemon().await;
    let c = d.client();
    assert_eq!(c.slack_style(false).await.unwrap(), None);
    let mine: Vec<serde_json::Value> =
        (0..20).map(|i| serde_json::json!({"type": "message", "user": "U0", "text": format!("can you check {i}?"), "ts": format!("{i}.0")})).collect();
    let found = serde_json::json!({"ok": true, "messages": {"matches": mine}});
    let app = axum::Router::new()
        .route(
            "/auth.test",
            post(|| async { axum::Json(serde_json::json!({"ok": true, "user_id": "U0", "user": "me"})) }),
        )
        .route("/search.messages", get(move || async move { axum::Json(found.clone()) }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    *d.state.slack_client.write().unwrap() = Some(pico_slack::Client::new(tokens).with_base_url(url));

    d.model.will_answer("- short questions, no greeting: \"can you check x?\"");
    let style = c.slack_style(true).await.unwrap().unwrap();
    assert_eq!(style.messages, 20);
    assert!(style.text.contains("no greeting"));
    assert_eq!(c.slack_style(false).await.unwrap(), Some(style));
    let asked = d.model.questions();
    assert!(asked[0].context.contains("can you check 19?"), "it read your messages");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn replying_yourself_in_slack_takes_the_drafted_reply_down() {
    let d = daemon().await;
    d.model.will(vec![pico_core::testkit::draft_reply("Anna: deploy?", "Yes.", serde_json::json!({}))]);
    let theirs = pico_core::testkit::slack_message("Anna", "#eng", "deploy?", pico_protocol::SlackWhy::Mention);
    pico_core::intake::slack(&d.store, SystemClock.now(), theirs.clone()).await.unwrap();
    d.state.wake.notify_one();
    let c = d.client();
    eventually("the reply card", async || c.brief().await.unwrap().cards.into_iter().next()).await;

    // You answered in Slack yourself, in their thread.
    let mine = pico_protocol::SlackMessage {
        from: "Oleks".into(),
        from_id: "U0ME".into(),
        text: "yes, go".into(),
        ts: "1764666100.000200".into(),
        thread_ts: Some(theirs.ts.clone()),
        why: pico_protocol::SlackWhy::Mine,
        ..theirs
    };
    let asked = d.model.requests().len();
    pico_daemon::slack::mine(&d.state, mine.clone()).await;
    assert!(c.brief().await.unwrap().cards.is_empty(), "nothing left to send");
    d.state.wake.notify_one();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(d.model.requests().len(), asked, "\"yes, go\" promises nothing: the lead isn't asked");

    // A promise ("will do today"): Pico keeps track of it, so the lead is asked.
    let promise = pico_protocol::SlackMessage { text: "will do today".into(), ts: "1764666200.000200".into(), ..mine };
    pico_daemon::slack::mine(&d.state, promise).await;
    d.state.wake.notify_one();
    let seen = eventually("the lead to look at the promise", async || {
        d.model.requests().into_iter().find(|r| r.context.contains("The user wrote: will do today"))
    })
    .await;
    assert!(seen.context.contains("Promise someone something"), "{}", seen.context);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn agents_can_search_slack_for_messages_that_help() {
    use axum::routing::get;
    let d = daemon().await;
    let c = d.client();
    let queries = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = queries.clone();
    let adil = serde_json::json!({"ok": true, "user": {"id": "U7", "name": "adil", "real_name": "Adil Khan"}});
    let app = axum::Router::new().route("/users.info", get(move || async move { axum::Json(adil.clone()) })).route(
        "/search.messages",
        get(move |q: axum::extract::Query<std::collections::HashMap<String, String>>| async move {
            seen.lock().unwrap().push(q.get("query").cloned().unwrap_or_default());
            axum::Json(serde_json::json!({"ok": true, "messages": {"matches": [{
                "user": "U7", "text": "got this issue reported <https://github.com/acme/app/issues/26050|#26050>",
                "ts": "1764700000.000100",
                "permalink": "https://acme.slack.com/archives/D1/p1764700000000100",
                "channel": {"id": "D1", "is_im": true}
            }]}}))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    let tokens = pico_slack::Tokens { user: "xoxp-1".into(), app: "xapp-1".into() };
    *d.state.slack_client.write().unwrap() = Some(pico_slack::Client::new(tokens).with_base_url(url));

    let found = c.slack_search("26050 from:@adil").await.unwrap();
    assert_eq!(queries.lock().unwrap().clone(), ["26050 from:@adil"]);
    assert_eq!(found[0]["from"], "Adil Khan");
    assert_eq!(found[0]["place"], "DM");
    assert_eq!(found[0]["url"], "https://acme.slack.com/archives/D1/p1764700000000100");
    assert!(found[0]["text"].as_str().unwrap().contains("26050"), "{found:?}");
    assert!(matches!(c.slack_search("  ").await, Err(ClientError::Api { status: 400, .. })));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_goes_on_its_own_when_its_pr_merges() {
    use pico_core::refs::Known;
    use pico_protocol::{RefKind, RefState};
    let d = daemon().await;
    let now = SystemClock.now();
    let mut new = pico_store::NewCard {
        key: None,
        title: "Watch CI and mark ready".into(),
        body: None,
        tone: pico_protocol::CardTone::Info,
        task_id: None,
        situation_id: None,
        priority: Priority::P2,
        links: vec!["https://github.com/acme/app/pull/26442".into()],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: None,
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: pico_protocol::CardBy::Lead,
    };
    let watched = d.store.show_card(&new, now).await.unwrap();
    new.title = "Kept: production is down".into();
    new.keep = true;
    let kept = d.store.show_card(&new, now).await.unwrap();

    let pr = |state: RefState, ended_at: Option<pico_protocol::Time>| Known {
        kind: RefKind::Pr,
        state,
        ended_at,
        review: None,
        reviewed_at: None,
        issues: vec![],
    };
    // Still open: nothing goes, and the chip says it's open.
    let open = move |_: String, _: u64| async move { Some(pr(RefState::Open, None)) };
    assert!(pico_daemon::prs::check(&d.state, open).await.is_empty());
    let card = d.client().brief().await.unwrap().cards.into_iter().find(|c| c.id == watched.id).unwrap();
    assert_eq!(card.refs[0].state, Some(RefState::Open));
    // Merged in GitHub: the card goes, and history says why; one the lead keeps stays.
    let merged =
        move |_: String, _: u64| async move { Some(pr(RefState::Merged, Some(now + chrono::TimeDelta::minutes(5)))) };
    let gone = pico_daemon::prs::check(&d.state, merged).await;
    assert_eq!(
        gone.iter().map(|(c, why)| (c.id, why.as_str())).collect::<Vec<_>>(),
        [(watched.id, "PR #26442 merged")]
    );
    let left: Vec<_> = d.client().brief().await.unwrap().cards.into_iter().map(|c| c.id).collect();
    assert_eq!(left, [kept.id]);
    let log: Vec<String> = log_of(&d, "?kind=card_resolved").await.iter().map(pico_daemon::logview::summary).collect();
    assert_eq!(log, [format!("resolved c{}: Watch CI and mark ready (PR #26442 merged)", watched.id.get())]);
    let history = d.client().history().await.unwrap();
    assert_eq!(history[0].outcome, "Went on its own: PR #26442 merged");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_number_github_says_is_a_pr_shows_as_one_and_what_happens_to_it_reaches_the_lead() {
    use pico_core::refs::Known;
    use pico_protocol::{RefKind, RefState};
    let d = daemon().await;
    let now = SystemClock.now();
    // A review request from Slack: the bot's post named the PR and its issue by number only.
    let card = pico_store::NewCard {
        key: None,
        title: "Hassan: review the tickets Lambda cherry-pick to main".into(),
        body: None,
        tone: pico_protocol::CardTone::Info,
        task_id: None,
        situation_id: None,
        priority: Priority::P1,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: None,
        refs: pico_core::refs::find("#26630 #26618", Some("acme/monorepo")),
        origin: None,
        reply: None,
        artifacts: vec![],
        by: pico_protocol::CardBy::Lead,
    };
    let card = d.store.show_card(&card, now).await.unwrap();
    assert!(card.refs.iter().all(|r| r.kind == RefKind::Issue), "numbers alone: issues, until GitHub says");

    // GitHub: #26630 is a PR, still open, and you approved it after the card went up.
    let at = now + chrono::TimeDelta::minutes(3);
    let look = move |_: String, n: u64| async move {
        Some(match n {
            26630 => Known {
                kind: RefKind::Pr,
                state: RefState::Open,
                ended_at: None,
                review: Some("APPROVED".into()),
                reviewed_at: Some(at),
                issues: vec![],
            },
            _ => Known {
                kind: RefKind::Issue,
                state: RefState::Open,
                ended_at: None,
                review: None,
                reviewed_at: None,
                issues: vec![],
            },
        })
    };
    assert!(pico_daemon::prs::check(&d.state, look).await.is_empty(), "a PR still open: it doesn't go on its own");
    let shown = d.client().brief().await.unwrap().cards.remove(0);
    let refs: Vec<_> = shown.refs.iter().map(|r| (r.kind, r.id.as_str(), r.state, r.url.as_deref())).collect();
    assert_eq!(
        refs,
        [
            (RefKind::Pr, "#26630", Some(RefState::Open), Some("https://github.com/acme/monorepo/pull/26630")),
            (RefKind::Issue, "#26618", Some(RefState::Open), Some("https://github.com/acme/monorepo/issues/26618")),
        ]
    );
    // The lead hears it, to put the card away with a note.
    d.state.wake.notify_one();
    let told = eventually("the lead to hear it", async || {
        d.model.requests().into_iter().find(|r| r.context.contains("NOTICED: the user approved PR #26630"))
    })
    .await;
    assert!(told.context.contains("dismiss_card it with a note"), "{}", told.context);
    assert!(told.context.contains(&format!("on card {}", card.id)), "{}", told.context);
    // Asked again with nothing new: the lead isn't told twice.
    let asked = d.model.requests().len();
    pico_daemon::prs::check(&d.state, look).await;
    d.state.wake.notify_one();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(d.model.requests().len(), asked);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_time_zone_is_the_mac_s_until_you_choose_one() {
    use pico_protocol::api::Settings;
    let d = daemon().await;
    let c = d.client();
    let now = c.settings().await.unwrap();
    assert_eq!(now.time_zone.as_deref(), Some(""), "the Mac's");
    assert!(!now.mac_time_zone.unwrap_or_default().is_empty(), "and which that is");

    let set = |zone: Option<&str>| Settings { time_zone: zone.map(String::from), ..Default::default() };
    let tokyo = c.set_settings(set(Some(" Asia/Tokyo "))).await.unwrap();
    assert_eq!(tokyo.time_zone.as_deref(), Some("Asia/Tokyo"));
    // A change that doesn't say (an older iPhone) leaves it.
    c.set_settings(set(None)).await.unwrap();
    assert_eq!(c.settings().await.unwrap().time_zone.as_deref(), Some("Asia/Tokyo"));
    // Only a real zone.
    assert!(matches!(c.set_settings(set(Some("Mars/Olympus_Mons"))).await, Err(ClientError::Api { status: 400, .. })));
    assert_eq!(c.settings().await.unwrap().time_zone.as_deref(), Some("Asia/Tokyo"));
    // Empty: the Mac's again.
    c.set_settings(set(Some(""))).await.unwrap();
    assert_eq!(c.settings().await.unwrap().time_zone.as_deref(), Some(""));

    // Auto-resume after usage runs out: on until turned off, and a change that doesn't say leaves it.
    assert_eq!(c.settings().await.unwrap().auto_resume, Some(true));
    c.set_settings(Settings { auto_resume: Some(false), ..Default::default() }).await.unwrap();
    c.set_settings(set(None)).await.unwrap();
    assert_eq!(c.settings().await.unwrap().auto_resume, Some(false));
    assert!(!pico_core::usage::auto_resume(&d.store).await.unwrap());

    // Reserved usage: none until set; kept in bounds and tidied; a change that doesn't say leaves it.
    assert_eq!(c.settings().await.unwrap().reserve, Some(Reserve::default()));
    let reserve = Reserve {
        percent: 90,
        priority: Priority::P1,
        projects: vec![" pico ".into(), "Pico".into(), String::new()],
        contexts: vec!["work".into()],
    };
    let kept = vec![
        AgentProjects { agent: "codex".into(), projects: vec!["monorepo".into()] },
        AgentProjects { agent: "claude".into(), projects: vec![] },
    ];
    c.set_settings(Settings { reserve: Some(reserve), agent_projects: Some(kept), ..Default::default() })
        .await
        .unwrap();
    c.set_settings(set(None)).await.unwrap();
    let now = c.settings().await.unwrap();
    let r = now.reserve.unwrap();
    assert_eq!(
        (r.percent, r.priority, r.projects, r.contexts),
        (50, Priority::P1, vec!["pico".into()], vec!["work".into()])
    );
    assert_eq!(
        now.agent_projects,
        Some(vec![AgentProjects { agent: "codex".into(), projects: vec!["monorepo".into()] }]),
        "an agent with no projects works on any"
    );

    // What the lead and workers run on: defaults until set; tidied; a change that doesn't say
    // leaves it.
    assert_eq!(now.models, Some(Models::default()));
    // What they run on now, the defaults worked out (said once the daemon knows its config).
    assert_eq!(now.models_in_use, None);
    let mut cfg = pico_core::Config::default();
    cfg.worker.model = Some("sonnet".into());
    let _ = d.state.config.set(cfg);
    *d.state.lead_in_use.write().unwrap() =
        Some(ModelChoice { harness: Some("claude-code".into()), model: Some("opus".into()), effort: None });
    let used = c.settings().await.unwrap().models_in_use.unwrap();
    assert_eq!(used.lead.harness.as_deref(), Some("claude-code"));
    assert_eq!(
        used.workers,
        ModelChoice { harness: Some("claude".into()), model: Some("sonnet".into()), effort: None }
    );
    let models = Models {
        lead: ModelChoice {
            harness: Some("api".into()),
            model: Some(" claude-opus-5-5 ".into()),
            effort: Some(Effort::Max),
        },
        workers: ModelChoice { harness: Some("codex".into()), model: Some(String::new()), effort: Some(Effort::Low) },
    };
    c.set_settings(Settings { models: Some(models), ..Default::default() }).await.unwrap();
    c.set_settings(set(None)).await.unwrap();
    let m = c.settings().await.unwrap().models.unwrap();
    assert_eq!((m.lead.model.as_deref(), m.lead.effort), (Some("claude-opus-5-5"), Some(Effort::Max)));
    assert_eq!(
        (m.workers.harness.as_deref(), m.workers.model.as_deref(), m.workers.effort),
        (Some("codex"), None, Some(Effort::Low))
    );
    let used = c.settings().await.unwrap().models_in_use.unwrap();
    assert_eq!(
        (used.workers.harness.as_deref(), used.workers.effort),
        (Some("claude"), Some(Effort::Low)),
        "no codex here: the default"
    );
    let wrong = ModelChoice { harness: Some("telepathy".into()), ..ModelChoice::default() };
    c.set_settings(Settings { models: Some(Models { lead: wrong, ..m }), ..Default::default() }).await.unwrap();
    assert_eq!(c.settings().await.unwrap().models.unwrap().lead.harness, None, "not a harness the lead has");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn people_are_listed_and_what_you_change_is_kept() {
    let d = daemon().await;
    let seen = pico_core::people::Seen {
        name: "Nadir Akhmetov".into(),
        slack_id: "U0NADIR".into(),
        handle: Some("nadir".into()),
        title: None,
        avatar: None,
        display: None,
    };
    pico_core::people::seen(&d.store, &[seen]).await.unwrap();
    let http = reqwest::Client::new();
    let all: Vec<pico_protocol::Person> =
        http.get(format!("{}/v1/people", d.url)).bearer_auth(&d.token).send().await.unwrap().json().await.unwrap();
    assert_eq!(all.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Nadir Akhmetov"]);
    let mut nadir = all[0].clone();
    nadir.github = Some("nakhmetov".into());
    nadir.name = "Someone else".into(); // Slack's, not yours to change
    let saved: pico_protocol::Person = http
        .put(format!("{}/v1/people/{}", d.url, nadir.id))
        .bearer_auth(&d.token)
        .json(&nadir)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!((saved.name.as_str(), saved.github.as_deref()), ("Nadir Akhmetov", Some("nakhmetov")));
    let missing = http.put(format!("{}/v1/people/99", d.url)).bearer_auth(&d.token).json(&nadir).send().await.unwrap();
    assert_eq!(missing.status(), 400);
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn projects_looks_are_settings() {
    use pico_protocol::ProjectLook;
    use pico_protocol::api::Settings;
    let d = daemon().await;
    let c = d.client();
    assert_eq!(c.settings().await.unwrap().project_looks, Some(vec![]));
    let look = |p: &str, color: Option<&str>, icon: Option<&str>| ProjectLook {
        project: p.into(),
        color: color.map(Into::into),
        icon: icon.map(Into::into),
    };
    let looks = vec![look(" pico ", Some("blue"), Some("rocket")), look("lenstica", None, None)];
    c.set_settings(Settings { project_looks: Some(looks), ..Default::default() }).await.unwrap();
    // A change that doesn't say leaves them.
    c.set_settings(Settings::default()).await.unwrap();
    assert_eq!(c.settings().await.unwrap().project_looks, Some(vec![look("pico", Some("blue"), Some("rocket"))]));
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn projects_setups_are_settings_and_worktrees_can_be_listed_and_removed() {
    use pico_protocol::api::Settings;
    use pico_protocol::{ProjectSetup, TaskStatus};
    let d = daemon().await;
    let c = d.client();

    // A project's setup: kept tidied; a change that doesn't say leaves it.
    assert_eq!(c.settings().await.unwrap().project_setups, Some(vec![]));
    let setup = ProjectSetup {
        project: " app ".into(),
        worktrees: true,
        copy: vec![".env".into()],
        script: "bun install".into(),
        landing: pico_protocol::Landing::Merge,
    };
    c.set_settings(Settings { project_setups: Some(vec![setup]), ..Default::default() }).await.unwrap();
    c.set_settings(Settings::default()).await.unwrap();
    let kept = c.settings().await.unwrap().project_setups.unwrap();
    assert_eq!((kept[0].project.as_str(), kept[0].script.as_str()), ("app", "bun install"));

    // A task with a worktree on disk, one file not committed.
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("app");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        assert!(std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap().success())
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["-c", "user.email=t@example.com", "-c", "user.name=T", "commit", "-q", "--allow-empty", "-m", "first"]);
    let w = pico_core::worktree::plan(&tmp.path().join("worktrees"), &repo, "t1-fix", None).unwrap();
    pico_core::worktree::create(&w).unwrap();
    std::fs::write(std::path::Path::new(&w.path).join("wip.txt"), "x").unwrap();
    let situation = d.store.insert_situation("Fix", Priority::P2, chrono::Utc::now()).await.unwrap();
    let new = pico_store::NewTask {
        situation_id: situation.id,
        title: "Fix".into(),
        repo: repo.display().to_string(),
        instructions: "Fix".into(),
        backend: "scripted".into(),
        signal_id: None,
        context: None,
    };
    let mut task = d.store.insert_task(&new, chrono::Utc::now()).await.unwrap();
    task.worktree = Some(w.clone());
    d.store.update_task(&task).await.unwrap();

    let listed = c.worktrees().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].project.as_str(), listed[0].exists, listed[0].uncommitted), ("app", true, 1));
    // Not while its work is going, nor with work not committed unless you say so.
    assert!(matches!(c.remove_worktree(task.id, false).await, Err(ClientError::Api { status: 409, .. })));
    task.status = TaskStatus::Done;
    d.store.update_task(&task).await.unwrap();
    assert!(matches!(c.remove_worktree(task.id, false).await, Err(ClientError::Api { status: 409, .. })));
    assert!(c.remove_worktree(task.id, true).await.unwrap().is_empty());
    assert!(!std::path::Path::new(&w.path).exists());
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn feedback_on_a_card_is_kept_with_it_and_the_card_stays_up() {
    let d = daemon().await;
    let card = pico_store::NewCard {
        key: None,
        title: "Bump serde".into(),
        body: Some("All crates build.".into()),
        tone: pico_protocol::CardTone::Info,
        task_id: None,
        situation_id: None,
        priority: Priority::P1,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: None,
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: pico_protocol::CardBy::Lead,
    };
    let shown = d.store.show_card(&card, SystemClock.now()).await.unwrap();
    let http = reqwest::Client::new();
    let call =
        |method: reqwest::Method, path: &str| http.request(method, format!("{}{path}", d.url)).bearer_auth(&d.token);
    let about = format!("c{}", shown.id.0);
    let body = serde_json::json!({"about": about, "said": "  say which crate  "});
    let saved: pico_protocol::CardFeedback =
        call(reqwest::Method::POST, "/v1/feedback").json(&body).send().await.unwrap().json().await.unwrap();
    assert_eq!((saved.title.as_str(), saved.said.as_str()), ("Bump serde", "say which crate"));
    assert!(saved.snapshot.as_deref().unwrap_or("").contains("All crates build."));
    let empty = serde_json::json!({"about": about, "said": " "});
    assert_eq!(call(reqwest::Method::POST, "/v1/feedback").json(&empty).send().await.unwrap().status(), 400);

    let done: pico_protocol::CardFeedback = call(reqwest::Method::PUT, &format!("/v1/feedback/{}", saved.id))
        .json(&serde_json::json!({"addressed": "names the crate now"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(done.addressed.as_deref(), Some("names the crate now"));
    let all: Vec<pico_protocol::CardFeedback> =
        call(reqwest::Method::GET, "/v1/feedback").send().await.unwrap().json().await.unwrap();
    assert_eq!(all.len(), 1);
    let brief: Brief = call(reqwest::Method::GET, "/v1/brief").send().await.unwrap().json().await.unwrap();
    assert!(brief.cards.iter().any(|c| c.id == shown.id), "it stays up");
    assert_eq!(
        call(reqwest::Method::PUT, "/v1/feedback/99").json(&serde_json::json!({})).send().await.unwrap().status(),
        404
    );
    d.shut_down().await.unwrap();
}
