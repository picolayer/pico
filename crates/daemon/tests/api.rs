//! The daemon end to end over HTTP: real router, real lead loop, real store; scripted model and
//! agents. Also runs the `monism` CLI binary against it, and checks shutdown and supervision.

use async_trait::async_trait;
use monism_agents::scripted::{Call, Script, ScriptedBackend};
use monism_core::model::{LeadModel, LeadRequest, LeadResponse, ModelError};
use monism_core::testkit::{reply, report, scripted_core, start_worker, test_config};
use monism_core::{Clock, RecordingNotifier, ScriptedModel, SystemClock};
use monism_daemon::AppState;
use monism_daemon::client::{Client, ClientError};
use monism_protocol::api::StreamEvent;
use monism_protocol::{Brief, DecisionId, Report, TaskId};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct Daemon {
    url: String,
    token: String,
    agents: ScriptedBackend,
    model: ScriptedModel,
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
    let store = monism_store::Store::in_memory().await.unwrap();
    let agents = ScriptedBackend::new();
    let scripted = ScriptedModel::new();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let core = match model {
        Some(model) => core_with_model(&store, clock.clone(), &agents, model),
        None => scripted_core(&store, clock.clone(), &agents, &scripted, &RecordingNotifier::default(), test_config()),
    };
    let pool = core.pool().clone();
    let token = "test-token".to_string();
    let state = AppState::new(store, pool, clock, token.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = oneshot::channel::<()>();
    let running = tokio::spawn(monism_daemon::serve(listener, state, core, Duration::from_millis(50), async {
        let _ = rx.await;
    }));
    Daemon { url, token, agents, model: scripted, shutdown: Some(tx), running }
}

fn core_with_model(
    store: &monism_store::Store,
    clock: Arc<dyn Clock>,
    agents: &ScriptedBackend,
    model: Arc<dyn LeadModel>,
) -> monism_core::Core {
    let pool = monism_core::WorkerPool::new(vec![Arc::new(agents.clone()) as Arc<dyn monism_agents::Backend>]);
    let services = monism_core::Services { clock, model, notifier: Arc::new(RecordingNotifier::default()) };
    monism_core::Core::new(store.clone(), pool, services, test_config())
}

async fn daemon() -> Daemon {
    daemon_with(None).await
}

async fn eventually<T>(what: &str, mut f: impl AsyncFnMut() -> Option<T>) -> T {
    for _ in 0..100 {
        if let Some(v) = f().await {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("timed out waiting for {what}");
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
    assert_eq!(status(c.answer(card.decision_id, "maybe", None, None).await.unwrap_err()), 400);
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
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_monism"))
            .args(&args)
            .env("MONISM_URL", &url)
            .env("MONISM_TOKEN", &token)
            .output()
            .unwrap();
        assert!(out.status.success(), "monism {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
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
    assert_eq!(answered.trim(), "d1: spaces");
    d.shut_down().await.unwrap();
}

/// A client of `GET /v1/events`, reading server-sent events into protocol types.
struct Live {
    resp: reqwest::Response,
    buf: String,
}

impl Live {
    async fn open(d: &Daemon) -> Live {
        let resp =
            reqwest::Client::new().get(format!("{}/v1/events", d.url)).bearer_auth(&d.token).send().await.unwrap();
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
    let card = loop {
        match live.next().await {
            StreamEvent::Message(m) => replied = Some(m),
            StreamEvent::Brief(b) if !b.needs_you.is_empty() => break b.needs_you[0].clone(),
            StreamEvent::Brief(_) => {}
        }
    };
    let replied = replied.expect("the lead's reply came before the card");
    assert_eq!(replied.text, "Starting on the flaky test.");
    assert_eq!(replied.signal_id, Some(ack.signal_id), "replies say which message they answer");
    assert_eq!(card.task_title.as_deref(), Some("Fix flaky test"));
    assert_eq!(card.kind, monism_protocol::DecisionKind::WorkerQuestion);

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

/// The desktop app's webview may read API responses; other web pages may not.
#[tokio::test(flavor = "multi_thread")]
async fn only_monisms_own_pages_may_call_the_api_from_a_browser() {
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
