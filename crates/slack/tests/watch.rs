//! `watch`, `me` and `post` against a fake Slack: an axum server for the Web API and a
//! tokio-tungstenite server for Socket Mode, fed the fixtures in `tests/fixtures/`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use futures_util::{SinkExt, StreamExt};
use pico_slack::{Client, Error, Me, Message, Status, Tokens, Watch, Why};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message as Frame;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response as WsResponse};

const TIMEOUT: Duration = Duration::from_secs(10);

fn tokens() -> Tokens {
    Tokens { user: "xoxp-test".into(), app: "xapp-test".into() }
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// A fixture envelope with a new envelope id and its event changed by `edit`.
fn edited(name: &str, envelope_id: &str, edit: impl FnOnce(&mut serde_json::Map<String, Value>)) -> String {
    let mut envelope: Value = serde_json::from_str(&fixture(name)).unwrap();
    envelope["envelope_id"] = json!(envelope_id);
    edit(envelope["payload"]["event"].as_object_mut().unwrap());
    envelope.to_string()
}

fn envelope_id(fixture_text: &str) -> String {
    serde_json::from_str::<Value>(fixture_text).unwrap()["envelope_id"].as_str().unwrap().to_string()
}

// --- The fake Web API ---

/// A call the fake Web API got: method, Authorization header, and arguments (query and JSON body).
#[derive(Debug, Clone)]
struct Call {
    method: String,
    auth: String,
    args: Value,
}

#[derive(Clone, Default)]
struct Api {
    calls: Arc<Mutex<Vec<Call>>>,
    socket_url: Arc<Mutex<String>>,
    /// How many apps.connections.open calls to refuse with invalid_auth first.
    refuse_opens: Arc<Mutex<usize>>,
    /// How many auth.test calls to answer with 429 first.
    throttle_auth: Arc<Mutex<usize>>,
}

impl Api {
    fn calls(&self, method: &str) -> Vec<Call> {
        self.calls.lock().unwrap().iter().filter(|c| c.method == method).cloned().collect()
    }

    async fn serve(&self) -> String {
        let app = Router::new().route("/api/{method}", any(answer)).with_state(self.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://{addr}/api")
    }
}

/// Decrements the counter if it's above zero; true if it was.
fn take(counter: &Mutex<usize>) -> bool {
    let mut n = counter.lock().unwrap();
    let was = *n > 0;
    *n = n.saturating_sub(1);
    was
}

fn user(id: &str, name: &str, real_name: &str, display_name: &str) -> Value {
    json!({
        "ok": true,
        "user": {
            "id": id, "team_id": "T0TEAM", "name": name, "deleted": false, "real_name": real_name,
            "tz": "Europe/Kyiv", "is_bot": false,
            "profile": {
                "real_name": real_name, "real_name_normalized": real_name,
                "display_name": display_name, "display_name_normalized": display_name,
            },
        },
    })
}

fn channel(id: &str, name: &str) -> Value {
    json!({
        "ok": true,
        "channel": {
            "id": id, "name": name, "is_channel": true, "is_group": false, "is_im": false, "is_mpim": false,
            "is_private": false, "is_member": true, "created": 1700000000,
        },
    })
}

async fn answer(
    State(api): State<Api>,
    Path(method): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let mut args = json!(query);
    if let Ok(Value::Object(body)) = serde_json::from_slice::<Value>(&body) {
        for (k, v) in body {
            args[k] = v;
        }
    }
    let auth = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    api.calls.lock().unwrap().push(Call { method: method.clone(), auth: auth.clone(), args: args.clone() });
    let arg = |k: &str| args.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let wrong_token = json!({ "ok": false, "error": "not_allowed_token_type" });
    let answer = match method.as_str() {
        "apps.connections.open" if auth != "Bearer xapp-test" => wrong_token,
        "apps.connections.open" if take(&api.refuse_opens) => json!({ "ok": false, "error": "invalid_auth" }),
        "apps.connections.open" => json!({ "ok": true, "url": *api.socket_url.lock().unwrap() }),
        _ if auth != "Bearer xoxp-test" => wrong_token,
        "auth.test" if take(&api.throttle_auth) => {
            return (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, "0")], "").into_response();
        }
        "auth.test" => json!({
            "ok": true, "url": "https://acme.slack.com/", "team": "Acme", "user": "oleks",
            "team_id": "T0TEAM", "user_id": "U0ME",
        }),
        "users.info" => match arg("user").as_str() {
            "U0ME" => user("U0ME", "oleks", "Oleks Pavlenko", "Oleks"),
            "U0BOB" => user("U0BOB", "bob", "Bob Builder", ""),
            "U0CAROL" => user("U0CAROL", "carol", "", ""),
            _ => json!({ "ok": false, "error": "user_not_found" }),
        },
        "conversations.info" => match arg("channel").as_str() {
            "D0123ABCD" => json!({
                "ok": true,
                "channel": { "id": "D0123ABCD", "created": 1700000000, "is_im": true, "user": "U0BOB" },
            }),
            "C0INC" => channel("C0INC", "incidents"),
            "C0RANDOM" => channel("C0RANDOM", "random"),
            "C0GENERAL" => channel("C0GENERAL", "general"),
            _ => json!({ "ok": false, "error": "channel_not_found" }),
        },
        "chat.getPermalink" => {
            let (channel, ts) = (arg("channel"), arg("message_ts"));
            let permalink = format!("https://acme.slack.com/archives/{channel}/p{}", ts.replace('.', ""));
            json!({ "ok": true, "channel": channel, "permalink": permalink })
        }
        "conversations.replies" => json!({
            "ok": true,
            "has_more": false,
            "messages": [
                {
                    "type": "message", "user": "U0ME", "text": "should we ship the fix today?",
                    "ts": "1733220000.000100", "thread_ts": "1733220000.000100", "reply_count": 2,
                },
                {
                    "type": "message", "user": "U0BOB", "text": "tests are green &amp; <@U0ME> approved",
                    "ts": "1733221000.000100", "thread_ts": "1733220000.000100", "parent_user_id": "U0ME",
                },
                {
                    "type": "message", "user": "U0CAROL", "text": "Done, shipped in <https://github.com/acme/app/pull/42>",
                    "ts": "1733222500.000200", "thread_ts": "1733220000.000100", "parent_user_id": "U0ME",
                },
            ],
            "response_metadata": { "next_cursor": "" },
        }),
        "chat.postMessage" if arg("channel") == "C404" => json!({ "ok": false, "error": "channel_not_found" }),
        "chat.postMessage" => json!({
            "ok": true,
            "channel": arg("channel"),
            "ts": "1733222999.000100",
            "message": { "type": "message", "user": "U0ME", "text": arg("text"), "ts": "1733222999.000100" },
        }),
        _ => json!({ "ok": false, "error": "unknown_method" }),
    };
    axum::Json(answer).into_response()
}

// --- The fake Socket Mode server ---

enum Step {
    Send(String),
    /// Wait until this connection has received this many acks in all.
    AwaitAcks(usize),
}

/// What the fake socket saw: the acked envelope ids and the URIs clients connected to.
#[derive(Clone, Default)]
struct Socket {
    acks: Arc<Mutex<Vec<String>>>,
    uris: Arc<Mutex<Vec<String>>>,
}

impl Socket {
    /// Serves one script per connection, in order; returns the ws:// base URL.
    async fn serve(&self, scripts: Vec<Vec<Step>>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let socket = self.clone();
        tokio::spawn(async move {
            for script in scripts {
                let (stream, _) = listener.accept().await.unwrap();
                tokio::spawn(socket.clone().run(stream, script));
            }
        });
        format!("ws://{addr}")
    }

    async fn run(self, stream: TcpStream, script: Vec<Step>) {
        let uris = self.uris.clone();
        let ws = tokio_tungstenite::accept_hdr_async(stream, move |req: &Request, res: WsResponse| {
            uris.lock().unwrap().push(req.uri().to_string());
            Ok(res)
        })
        .await
        .unwrap();
        let (mut sink, mut stream) = ws.split();
        let mut acked = 0;
        for step in script {
            match step {
                Step::Send(text) => sink.send(Frame::text(text)).await.unwrap(),
                Step::AwaitAcks(n) => {
                    while acked < n {
                        match stream.next().await {
                            Some(Ok(Frame::Text(text))) => {
                                self.ack(&text);
                                acked += 1;
                            }
                            Some(Ok(_)) => {}
                            _ => return,
                        }
                    }
                }
            }
        }
        while let Some(Ok(frame)) = stream.next().await {
            if let Frame::Text(text) = frame {
                self.ack(&text);
            }
        }
    }

    fn ack(&self, text: &str) {
        let ack: Value = serde_json::from_str(text).unwrap();
        assert_eq!(ack.as_object().unwrap().len(), 1, "an ack is just the envelope id: {text}");
        self.acks.lock().unwrap().push(ack["envelope_id"].as_str().unwrap().to_string());
    }

    fn acks(&self) -> Vec<String> {
        let mut acks = self.acks.lock().unwrap().clone();
        acks.sort();
        acks
    }
}

// --- Running `watch` ---

struct Running {
    asks: mpsc::Receiver<pico_slack::Ask>,
    reactions: mpsc::Receiver<pico_slack::Reacted>,
    rx: mpsc::Receiver<Message>,
    status: watch::Receiver<Status>,
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

fn start(base: String, threads: PathBuf, channels: &[&str]) -> Running {
    let client = Client::new(tokens()).with_base_url(base);
    let (tx, rx) = mpsc::channel(16);
    let (asks_tx, asks) = mpsc::channel(16);
    let (reactions_tx, reactions) = mpsc::channel(16);
    let (status_tx, status) = watch::channel(Status::default());
    let (stop, stop_rx) = watch::channel(false);
    let channels = Watch { channels: channels.iter().map(|c| c.to_string()).collect(), ..Watch::default() };
    let out = pico_slack::Out { messages: tx, asks: asks_tx, reactions: reactions_tx };
    let task = tokio::spawn(pico_slack::watch(client, channels, threads, out, status_tx, stop_rx));
    Running { rx, asks, reactions, status, stop, task }
}

impl Running {
    async fn next(&mut self) -> Message {
        tokio::time::timeout(TIMEOUT, self.rx.recv()).await.expect("no message in time").expect("channel closed")
    }

    async fn stop(mut self) -> mpsc::Receiver<Message> {
        self.stop.send(true).unwrap();
        tokio::time::timeout(TIMEOUT, self.task).await.expect("watch didn't stop").unwrap();
        assert!(!self.status.borrow_and_update().connected);
        self.rx
    }
}

/// The next request for Pico from Slack.
async fn asked(r: &mut mpsc::Receiver<pico_slack::Ask>) -> pico_slack::Ask {
    tokio::time::timeout(TIMEOUT, r.recv()).await.expect("no request in time").expect("channel closed")
}

async fn eventually(what: &str, done: impl Fn() -> bool) {
    let deadline = tokio::time::Instant::now() + TIMEOUT;
    while !done() {
        assert!(tokio::time::Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn watch_brings_dms_and_my_threads_acks_everything_and_reconnects_on_disconnect() {
    let dm = fixture("events_api_im.json");
    let lunch = fixture("events_api_channel.json");
    // My own top-level message: brought as mine (it may settle something), and it makes its
    // thread mine.
    let mine = edited("events_api_channel.json", "env-mine", |e| {
        e.insert("user".into(), json!("U0ME"));
        e.insert("channel".into(), json!("C0GENERAL"));
        e.insert("ts".into(), json!("1733220000.000100"));
        e.insert("event_ts".into(), json!("1733220000.000100"));
        e.insert("text".into(), json!("should we ship the fix today?"));
    });
    // Carol's reply in it; without parent_user_id, only the threads memory makes it mine.
    let reply = edited("events_api_thread_reply.json", "env-reply", |e| {
        e.remove("parent_user_id");
    });
    let socket = Socket::default();
    let ws = socket
        .serve(vec![
            vec![
                Step::Send(fixture("hello.json")),
                Step::Send(dm.clone()),
                Step::Send(lunch.clone()),
                Step::AwaitAcks(2),
                Step::Send(fixture("disconnect.json")),
            ],
            vec![
                Step::Send(fixture("hello.json")),
                Step::Send(mine),
                // Slack retrying a delivery: must not come out twice.
                Step::Send(reply.clone()),
                Step::Send(reply),
                Step::AwaitAcks(3),
            ],
        ])
        .await;
    let api = Api::default();
    let socket_url = format!("{ws}/link/?ticket=t-123&app_id=A0APP");
    *api.socket_url.lock().unwrap() = socket_url.clone();
    let base = api.serve().await;
    let dir = tempfile::tempdir().unwrap();
    let threads = dir.path().join("slack/threads.json");
    let mut running = start(base, threads.clone(), &[]);

    let got = running.next().await;
    assert_eq!(
        got,
        Message {
            team: "Acme".into(),
            channel: "D0123ABCD".into(),
            place: "DM".into(),
            from: "Bob Builder".into(),
            from_id: "U0BOB".into(),
            text:
                "hey @Oleks, is [the status page](https://status.example.com) right? it says <degraded> in #incidents"
                    .into(),
            ts: "1733222400.123459".into(),
            thread_ts: None,
            why: Why::Dm,
            group: None,
            files: vec![],
            people: vec![],
            url: Some("https://acme.slack.com/archives/D0123ABCD/p1733222400123459".into()),
            earlier: vec![],
        }
    );

    // Then my own message, as mine.
    let got = running.next().await;
    assert_eq!(
        (got.why, got.from_id.as_str(), got.text.as_str()),
        (Why::Mine, "U0ME", "should we ship the fix today?")
    );

    // Next comes the reply (after the reconnect), so the lunch message was skipped.
    let got = running.next().await;
    assert_eq!(
        got,
        Message {
            team: "Acme".into(),
            channel: "C0GENERAL".into(),
            place: "#general".into(),
            from: "carol".into(),
            from_id: "U0CAROL".into(),
            text: "Done, shipped in https://github.com/acme/app/pull/42".into(),
            ts: "1733222500.000200".into(),
            thread_ts: Some("1733220000.000100".into()),
            why: Why::Thread,
            group: None,
            files: vec![],
            people: vec![],
            url: Some("https://acme.slack.com/archives/C0GENERAL/p1733222500000200".into()),
            earlier: vec![
                "Oleks: should we ship the fix today?".into(),
                "Bob Builder: tests are green & @Oleks approved".into(),
            ],
        }
    );
    let replies = api.calls("conversations.replies");
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].args["ts"], "1733220000.000100");
    assert_eq!(replies[0].args["latest"], "1733222500.000200");

    // Every envelope acked, the retry too; the Socket Mode URL used as given, twice.
    eventually("all acks", || socket.acks.lock().unwrap().len() == 5).await;
    let mut want =
        vec![envelope_id(&dm), envelope_id(&lunch), "env-mine".into(), "env-reply".into(), "env-reply".into()];
    want.sort();
    assert_eq!(socket.acks(), want);
    assert_eq!(*socket.uris.lock().unwrap(), vec!["/link/?ticket=t-123&app_id=A0APP".to_string(); 2]);
    let opens = api.calls("apps.connections.open");
    assert_eq!(opens.len(), 2, "reconnected after disconnect");
    assert!(opens.iter().all(|c| c.auth == "Bearer xapp-test"));
    // The irrelevant message wasn't even looked at.
    assert!(api.calls("chat.getPermalink").iter().all(|c| c.args["channel"] != "C0RANDOM"));

    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&threads).unwrap()).unwrap();
    assert_eq!(saved, json!([{ "channel": "C0GENERAL", "ts": "1733220000.000100" }]));

    let status = running.status.borrow().clone();
    assert!(status.connected);
    assert_eq!(status.error, None);
    assert!(status.last_event.is_some());
    assert_eq!(status.me.map(|m| (m.user_id, m.team)), Some(("U0ME".into(), "Acme".into())));

    let mut rx = running.stop().await;
    assert!(rx.try_recv().is_err(), "nothing else came out");
}

#[tokio::test]
async fn your_reactions_come_through_and_others_do_not() {
    let socket = Socket::default();
    let reaction = |id: &str, user: &str, name: &str| {
        json!({
            "envelope_id": id, "type": "events_api", "accepts_response_payload": false,
            "payload": {
                "type": "event_callback", "team_id": "T0TEAM",
                "event": {
                    "type": "reaction_added", "user": user, "reaction": name, "item_user": "U0BOB",
                    "item": { "type": "message", "channel": "C0PRS", "ts": "1733220000.000100" },
                    "event_ts": "1733220500.000100",
                },
            },
        })
        .to_string()
    };
    let ws = socket
        .serve(vec![vec![
            Step::Send(fixture("hello.json")),
            Step::Send(reaction("env-bob", "U0BOB", "eyes")),
            Step::Send(reaction("env-me", "U0ME", "white_check_mark")),
        ]])
        .await;
    let api = Api::default();
    *api.socket_url.lock().unwrap() = format!("{ws}/link/?ticket=t-react");
    let dir = tempfile::tempdir().unwrap();
    let mut running = start(api.serve().await, dir.path().join("threads.json"), &[]);
    let got = tokio::time::timeout(TIMEOUT, running.reactions.recv()).await.expect("no reaction in time").unwrap();
    assert_eq!(
        got,
        pico_slack::Reacted {
            channel: "C0PRS".into(),
            ts: "1733220000.000100".into(),
            name: "white_check_mark".into()
        },
        "yours, not Bob's"
    );
    running.stop().await;
}

#[tokio::test]
async fn watch_brings_watched_channels_by_name() {
    let socket = Socket::default();
    let lunch = fixture("events_api_channel.json");
    let ws = socket.serve(vec![vec![Step::Send(fixture("hello.json")), Step::Send(lunch)]]).await;
    let api = Api::default();
    *api.socket_url.lock().unwrap() = format!("{ws}/link/?ticket=t-1");
    let dir = tempfile::tempdir().unwrap();
    let mut running = start(api.serve().await, dir.path().join("threads.json"), &["#random"]);
    let got = running.next().await;
    assert_eq!((got.why, got.place.as_str(), got.from.as_str()), (Why::Channel, "#random", "U0DAVE"));
    assert_eq!(got.text, "anyone up for lunch?");
    running.stop().await;
}

#[tokio::test]
async fn asking_pico_from_slack_is_yours_and_nobody_elses() {
    let socket = Socket::default();
    // /pico in #random, from you; then from someone else; then the shortcut's box, sent.
    let command = |id: &str, user: &str| {
        json!({
            "envelope_id": id, "type": "slash_commands", "accepts_response_payload": true,
            "payload": {
                "command": "/pico", "text": "what was decided here this week?", "user_id": user,
                "channel_id": "C0RANDOM", "channel_name": "random", "team_domain": "acme",
                "response_url": "https://example.com/not-slack", "trigger_id": "1.2.3",
            },
        })
        .to_string()
    };
    let submitted = json!({
        "envelope_id": "env-box", "type": "interactive",
        "payload": {
            "type": "view_submission", "user": { "id": "U0ME" },
            "view": {
                "callback_id": "ask_pico",
                "private_metadata": json!({
                    "about": "https://acme.slack.com/archives/C0RANDOM/p1733220001000200?thread_ts=1733220000.000100&cid=C0RANDOM",
                    "place": "#random",
                }).to_string(),
                "state": { "values": { "ask": { "text": { "type": "plain_text_input", "value": " summarise this thread " } } } },
            },
        },
    })
    .to_string();
    let ws = socket
        .serve(vec![vec![
            Step::Send(fixture("hello.json")),
            Step::Send(command("env-cmd", "U0ME")),
            Step::Send(command("env-bob", "U0BOB")),
            Step::Send(submitted),
        ]])
        .await;
    let api = Api::default();
    *api.socket_url.lock().unwrap() = format!("{ws}/link/?ticket=t-ask");
    let dir = tempfile::tempdir().unwrap();
    let mut running = start(api.serve().await, dir.path().join("threads.json"), &[]);

    let mut got = [asked(&mut running.asks).await, asked(&mut running.asks).await];
    got.sort_by(|a, b| a.text.cmp(&b.text));
    assert_eq!(got[0].text, "summarise this thread");
    assert_eq!(got[0].place, "#random");
    assert_eq!(
        got[0].about.as_deref(),
        Some("https://acme.slack.com/archives/C0RANDOM/p1733220001000200?thread_ts=1733220000.000100&cid=C0RANDOM")
    );
    assert_eq!(got[1].text, "what was decided here this week?");
    assert_eq!(got[1].channel.as_deref(), Some("https://acme.slack.com/archives/C0RANDOM"));
    // Bob's /pico isn't yours: it never reaches Pico.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(running.asks.try_recv().is_err());
    eventually("every envelope acked", || socket.acks.lock().unwrap().len() >= 3).await;
    running.stop().await;
}

#[tokio::test]
async fn watch_reports_a_failed_connection_then_recovers() {
    let socket = Socket::default();
    let ws = socket.serve(vec![vec![Step::Send(fixture("hello.json"))]]).await;
    let api = Api::default();
    *api.socket_url.lock().unwrap() = format!("{ws}/link/?ticket=t-9");
    *api.refuse_opens.lock().unwrap() = 1;
    let dir = tempfile::tempdir().unwrap();
    let mut running = start(api.serve().await, dir.path().join("threads.json"), &[]);

    let failed =
        tokio::time::timeout(TIMEOUT, running.status.wait_for(|s| s.error.is_some())).await.unwrap().unwrap().clone();
    assert_eq!(failed.error.as_deref(), Some("Slack rejected the app token (invalid_auth)"));
    assert!(!failed.connected);
    assert_eq!(failed.me.map(|m| m.user_id), Some("U0ME".into()));

    let recovered =
        tokio::time::timeout(TIMEOUT, running.status.wait_for(|s| s.connected)).await.unwrap().unwrap().clone();
    assert_eq!(recovered.error, None);
    assert_eq!(api.calls("apps.connections.open").len(), 2);
    running.stop().await;
}

#[tokio::test]
async fn post_sends_channel_thread_and_text_and_returns_ts() {
    let api = Api::default();
    let client = Client::new(tokens()).with_base_url(api.serve().await);

    let ts = client.post("C0GENERAL", Some("1733220000.000100"), "on it, <@U0BOB>").await.unwrap();
    assert_eq!(ts, "1733222999.000100");
    client.post("D0123ABCD", None, "thanks").await.unwrap();
    let calls = api.calls("chat.postMessage");
    assert_eq!(calls[0].auth, "Bearer xoxp-test");
    assert_eq!(
        calls[0].args,
        json!({ "channel": "C0GENERAL", "thread_ts": "1733220000.000100", "text": "on it, <@U0BOB>" })
    );
    assert_eq!(calls[1].args, json!({ "channel": "D0123ABCD", "text": "thanks" }));

    let err = client.post("C404", None, "hello?").await.unwrap_err();
    assert!(matches!(&err, Error::Slack(code) if code == "channel_not_found"), "{err:?}");
}

#[tokio::test]
async fn me_waits_out_a_short_rate_limit() {
    let api = Api::default();
    *api.throttle_auth.lock().unwrap() = 1;
    let client = Client::new(tokens()).with_base_url(api.serve().await);
    let me = client.me().await.unwrap();
    assert_eq!(
        me,
        Me {
            user_id: "U0ME".into(),
            user_name: "oleks".into(),
            team: "Acme".into(),
            team_id: "T0TEAM".into(),
            url: "https://acme.slack.com/".into(),
        }
    );
    assert_eq!(api.calls("auth.test").len(), 2);
}

/// rustls needs exactly one crypto provider for wss:// (tokio-tungstenite builds its config with
/// the process default); a TLS handshake against a plain TCP server must fail, not panic.
#[tokio::test]
async fn wss_has_a_tls_provider() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            drop(stream);
        }
    });
    assert!(tokio_tungstenite::connect_async(format!("wss://{addr}/link")).await.is_err());
}
