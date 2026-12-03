//! The daemon end to end over HTTP: real router, real lead loop, real store; scripted model and
//! agents. Also runs the `monism` CLI binary against it, and checks shutdown and supervision.

use async_trait::async_trait;
use monism_agents::scripted::{Call, Script, ScriptedBackend};
use monism_core::model::{LeadModel, LeadRequest, LeadResponse, ModelError};
use monism_core::testkit::{reply, report, scripted_core, start_worker, test_config};
use monism_core::{Clock, RecordingNotifier, ScriptedModel, SystemClock};
use monism_daemon::client::{Client, ClientError};
use monism_daemon::{AppState, DesktopNotifier, Notifications};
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
    let notifications = Notifications::default();
    let state = AppState::new(store, pool, clock, core.activity(), token.clone(), notifications.clone());
    let _ = state.chat.set(Arc::new(scripted.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = oneshot::channel::<()>();
    let running = tokio::spawn(monism_daemon::serve(listener, state, core, Duration::from_millis(50), async {
        let _ = rx.await;
    }));
    Daemon { url, token, agents, model: scripted, notifications, shutdown: Some(tx), running }
}

fn core_with_model(
    store: &monism_store::Store,
    clock: Arc<dyn Clock>,
    agents: &ScriptedBackend,
    model: Arc<dyn LeadModel>,
) -> monism_core::Core {
    let pool = monism_core::WorkerPool::new(vec![Arc::new(agents.clone()) as Arc<dyn monism_agents::Backend>]);
    let services = monism_core::Services {
        clock,
        model,
        notifier: Arc::new(RecordingNotifier::default()),
        activity: monism_core::Activity::default(),
    };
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
async fn notifications_go_to_the_desktop_app_when_it_listens() {
    use monism_core::Notifier;
    let d = daemon().await;
    let n = monism_protocol::Notification {
        priority: monism_protocol::Priority::P1,
        title: "t5 blocked: Fix Android bugs".into(),
        body: "needs a login".into(),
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

async fn log_of(d: &Daemon, query: &str) -> Vec<monism_protocol::api::LogEntry> {
    let page: monism_protocol::api::LogPage = reqwest::Client::new()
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
async fn everything_that_happened_is_in_the_log() {
    let d = daemon().await;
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
    let lines: Vec<String> = t.log.iter().map(monism_daemon::logview::summary).collect();
    assert!(lines.iter().any(|l| l == "worker: Looking at the test."), "{lines:#?}");
    assert!(lines.iter().any(|l| l == "tool Bash $ cargo test"), "{lines:#?}");
    assert!(t.log.iter().all(|e| e.task_id == Some(TaskId(1))));
    assert_eq!(t.transcript, None, "scripted workers have no transcript file");

    let missing = d.client().trace(TaskId(99)).await.unwrap_err();
    assert!(matches!(missing, ClientError::Api { status: 404, .. }), "{missing}");
    d.shut_down().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn what_you_do_in_the_panel_is_logged_against_its_task() {
    let d = daemon().await;
    let post = |body: serde_json::Value| {
        reqwest::Client::new().post(format!("{}/v1/ui-events", d.url)).bearer_auth(&d.token).json(&body).send()
    };
    let resp = post(serde_json::json!({"client": "desktop", "events": [
        {"at": "2026-12-02T09:00:00Z", "event": "shown"},
        {"at": "2026-12-02T09:00:02Z", "event": "answered", "detail": {"decision": 1, "task_id": 4, "via": "key"}}
    ]}))
    .await
    .unwrap();
    assert_eq!(resp.status(), 204);
    let ui = log_of(&d, "?kind=ui").await;
    assert_eq!(ui.len(), 2);
    assert_eq!((ui[1].body["event"].as_str(), ui[1].body["client"].as_str()), (Some("answered"), Some("desktop")));
    assert_eq!(ui[1].task_id, Some(TaskId(4)));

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
    assert!(matches!(c.dismiss_card(monism_protocol::CardId(99)).await, Err(ClientError::Api { status: 404, .. })));
    let log: Vec<String> =
        log_of(&d, "?kind=card_shown,card_dismissed").await.iter().map(monism_daemon::logview::summary).collect();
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
async fn tapping_a_cards_next_step_starts_it() {
    let d = daemon().await;
    let mut r = Report::done("Bumped serde", Some("https://github.com/acme/app/pull/43"));
    r.next = vec![
        monism_protocol::NextStep {
            label: "Bump tokio too".into(),
            detail: None,
            instructions: Some("Bump tokio".into()),
            url: None,
            continue_on: None,
            project: None,
            taken: None,
        },
        monism_protocol::NextStep {
            label: "Open PR".into(),
            detail: None,
            instructions: None,
            url: Some("https://x/pr".into()),
            continue_on: None,
            project: None,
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
    assert!(matches!(c.act(monism_protocol::CardId(99), 0).await, Err(ClientError::Api { status: 404, .. })));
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
    assert_eq!(seen.first(), Some(&Some((ack.signal_id, monism_protocol::ActivityKind::Thinking))), "{seen:?}");
    assert_eq!(seen.last(), Some(&None), "idle when done");
    d.shut_down().await.unwrap();
}
