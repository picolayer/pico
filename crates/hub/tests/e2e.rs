//! End to end: the real `pico-hub` binary, on a free port in a fresh folder, driven only through
//! its HTTP API by the same client the app uses.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_client::Client;
use pico_protocol::{Answer, CardContent, CardKind, CardOption, CardState, Item, Listening, Priority, ProblemCode};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct Running {
    child: Child,
    client: Client,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Start the hub in `dir` and wait until it answers.
fn start(dir: &std::path::Path) -> Running {
    start_holding(dir, 5_000)
}

/// Start the hub in `dir`, holding answers for `hold_ms`, and wait until it answers.
fn start_holding(dir: &std::path::Path, hold_ms: i64) -> Running {
    let mut hub = Command::new(env!("CARGO_BIN_EXE_pico-hub"));
    hub.args(["serve", "--dir", dir.to_str().unwrap(), "--port", "0"]).env("PICO_HOLD_MS", hold_ms.to_string());
    start_with(dir, hub)
}

/// Start the hub `hub` runs, its folder `dir`, and wait until it answers.
fn start_with(dir: &std::path::Path, mut hub: Command) -> Running {
    let _ = std::fs::remove_file(dir.join("hub.json"));
    let child = hub.stderr(Stdio::null()).spawn().unwrap();
    // Owned from here, so it's stopped even if the test fails.
    let mut running = Running { child, client: Client::new("http://127.0.0.1:0", "") };
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(client) = Client::from_dir(dir)
            && client.health().is_ok()
        {
            running.client = client;
            return running;
        }
        assert!(Instant::now() < deadline, "the hub didn't start");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// POST `body` to `path` on the hub in `dir`, with its token, as raw HTTP (so a path the client
/// wouldn't send can be): the status line, and the body.
fn post_raw(dir: &std::path::Path, path: &str, body: &str) -> (String, String) {
    raw(dir, &format!("POST {path}"), body)
}

/// GET `path` on the hub in `dir`, with its token, as raw HTTP: the status line, and the body.
fn get_raw(dir: &std::path::Path, path: &str) -> (String, String) {
    raw(dir, &format!("GET {path}"), "")
}

/// `request` (a method and a path) with `body`, to the hub in `dir`, with its token.
fn raw(dir: &std::path::Path, request: &str, body: &str) -> (String, String) {
    use std::io::{Read as _, Write as _};
    let Listening { port } = serde_json::from_str(&std::fs::read_to_string(dir.join("hub.json")).unwrap()).unwrap();
    let token = std::fs::read_to_string(dir.join("token")).unwrap();
    let mut tcp = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        tcp,
        "{request} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        token.trim(),
        body.len()
    )
    .unwrap();
    let mut answer = String::new();
    tcp.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    (head.lines().next().unwrap().to_owned(), body.to_owned())
}

#[test]
fn what_you_say_over_the_api_reaches_a_listening_client_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());

    // A client listening on the live stream from the start.
    let (tx, rx) = mpsc::channel();
    let listener = hub.client.clone();
    std::thread::spawn(move || {
        let _ = listener.stream(0, |p| tx.send(p).is_ok());
    });

    let r = hub.client.say("fix the flaky test").unwrap();
    let heard = rx.recv_timeout(Duration::from_secs(5)).expect("the stream sends the change");
    assert_eq!(heard.value, Some(Item::Request(r.clone())));
    assert_eq!(hub.client.view().unwrap().requests, vec![r.clone()]);

    drop(hub);
    let hub = start(dir.path());
    assert_eq!(hub.client.view().unwrap().requests, vec![r], "kept across a restart");
}

#[test]
fn without_the_token_nothing_is_said_or_seen() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let Listening { port } =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("hub.json")).unwrap()).unwrap();
    let stranger = Client::new(format!("http://127.0.0.1:{port}"), "wrong");
    assert!(stranger.health().is_ok(), "health needs no token");
    assert!(stranger.say("rm -rf /").is_err());
    assert!(stranger.view().is_err());
    assert!(hub.client.view().unwrap().requests.is_empty());
}

#[test]
fn a_stream_resumed_from_a_cursor_sends_only_what_came_after() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    hub.client.say("one").unwrap();
    let cursor = hub.client.view().unwrap().cursor;
    hub.client.say("two").unwrap();
    let mut got = vec![];
    hub.client
        .stream(cursor, |p| {
            if let Some(Item::Request(r)) = p.value {
                got.push(r.text.preview().to_string());
            }
            false
        })
        .unwrap();
    assert_eq!(got, ["two"]);
}

#[test]
fn asked_to_stop_the_hub_ends_its_streams_and_exits_keeping_what_was_said() {
    let dir = tempfile::tempdir().unwrap();
    let mut hub = start(dir.path());
    hub.client.say("before the update").unwrap();

    // A client still listening must not keep the hub from stopping.
    let (done, ended) = mpsc::channel();
    let (heard, listening) = mpsc::channel();
    let listener = hub.client.clone();
    std::thread::spawn(move || {
        let _ = listener.stream(0, |_| {
            let _ = heard.send(());
            true
        });
        let _ = done.send(());
    });
    listening.recv_timeout(Duration::from_secs(5)).expect("the stream catches up");

    hub.client.stop().unwrap();
    ended.recv_timeout(Duration::from_secs(5)).expect("the stream ends");
    let deadline = Instant::now() + Duration::from_secs(5);
    while hub.child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "the hub didn't exit");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(hub.client.health().is_err(), "nothing answers once it's gone");

    let again = start(dir.path());
    let texts: Vec<_> = again.client.view().unwrap().requests.iter().map(|r| r.text.preview().to_string()).collect();
    assert_eq!(texts, ["before the update"]);
}

#[test]
fn a_card_put_up_is_answered_and_closes_by_itself_once_its_hold_is_over() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start_holding(dir.path(), 300);
    let (tx, rx) = mpsc::channel();
    let listener = hub.client.clone();
    std::thread::spawn(move || {
        let _ = listener.stream(0, |p| tx.send(p).is_ok());
    });
    let content = CardContent {
        kind: CardKind::Choice,
        priority: Priority::P0,
        title: "The deploy stopped".into(),
        summary: None,
        blocks: vec![],
        options: vec![CardOption { id: "retry".into(), label: "Retry".into() }],
        suggested: Some("retry".into()),
        why: None,
        about: vec![],
        from: vec![],
    };
    let card = hub.client.put_up(&content).unwrap();
    assert_eq!(hub.client.view().unwrap().cards, vec![card.clone()]);
    assert!(!hub.client.open_card(&card.key).unwrap().is_new());
    let held = hub.client.answer(&card.key, &Answer::Chose { option: "retry".into() }).unwrap();
    assert!(matches!(held.state, CardState::Held { .. }));
    assert!(hub.client.answer(&card.key, &Answer::Done).is_err(), "answered once");

    // Heard on the stream until it's gone: closed by the hub once the hold was over. (A client
    // that joins late hears the card as it is then, not each step before.)
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let p = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("the card closes");
        assert_eq!(p.key, card.key.clone());
        if p.value.is_none() {
            break;
        }
    }
    assert!(hub.client.view().unwrap().cards.is_empty());

    let bad = CardContent { suggested: Some("nope".into()), ..content };
    assert!(hub.client.put_up(&bad).unwrap_err().to_string().contains("isn't an option"));
}

#[test]
fn pico_hub_demo_puts_example_cards_up_in_the_running_hub() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let status = Command::new(env!("CARGO_BIN_EXE_pico-hub"))
        .args(["demo", "--dir", dir.path().to_str().unwrap()])
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    let view = hub.client.view().unwrap();
    let cards = view.cards;
    assert!(cards.len() >= 5, "{} cards", cards.len());
    assert_eq!(cards[0].content.priority, Priority::P0, "the most urgent first");
    // What they're about, and where they came from, over the API.
    assert!(view.entities.len() >= 10, "{} entities", view.entities.len());
    assert!(cards.iter().all(|c| !c.content.about.is_empty()), "each is about something");
    assert_eq!(&*cards[0].sources[0].heard.source, "slack");
}

#[test]
fn a_call_the_hub_refuses_says_why_as_a_code_clients_can_say_in_their_own_words() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let said = hub.client.say("fix the flaky test").unwrap();
    // Not a key at all, a key spelled another way, and a key that names what you said, not a card.
    for key in ["nope".to_owned(), "c007".to_owned(), said.key.to_string()] {
        let (status, body) = post_raw(dir.path(), &format!("/v1/cards/{key}/answer"), r#"{"type":"done"}"#);
        assert_eq!(status, "HTTP/1.1 404 Not Found", "{key}: {body}");
        let problem: pico_protocol::Problem = serde_json::from_str(&body).unwrap();
        assert_eq!(problem.code, ProblemCode::NotFound);
        assert!(problem.message.contains(&key), "{}", problem.message);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["code"], "not_found");
    }
}

#[test]
fn a_long_text_heard_over_the_api_is_fetched_whole_by_its_hash_and_a_name_too_long_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let whole = "The backfill held the lock. ".repeat(1_000);
    let heard: pico_protocol::Heard = serde_json::from_value(serde_json::json!({
        "source": "slack", "name": "Sam Ortiz", "text": whole,
    }))
    .unwrap();
    let message = hub.client.hear(&heard).unwrap();
    let pico_protocol::Text::Kept { hash, bytes, .. } = &message.heard.text else { panic!("kept whole") };
    assert_eq!(*bytes, whole.len());
    assert_eq!(hub.client.text(hash).unwrap(), whole);
    // Behind the token, and only a text's hash names one.
    let unknown = "0".repeat(64).parse().unwrap();
    assert!(hub.client.text(&unknown).unwrap_err().to_string().contains("no text"));
    let Listening { port } =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("hub.json")).unwrap()).unwrap();
    let no_token = Client::new(format!("http://127.0.0.1:{port}"), "wrong");
    assert!(no_token.text(hash).is_err());
    let (status, _) = get_raw(dir.path(), "/v1/texts/..%2Fhub.db");
    assert_eq!(status, "HTTP/1.1 404 Not Found");
    // A name past 200 characters, refused with the code for what isn't what the call takes.
    let mut long_name = heard;
    long_name.name = "a".repeat(201).into();
    let (status, body) = post_raw(dir.path(), "/v1/heard", &serde_json::to_string(&long_name).unwrap());
    assert_eq!(status, "HTTP/1.1 422 Unprocessable Entity", "{body}");
    let problem: pico_protocol::Problem = serde_json::from_str(&body).unwrap();
    assert_eq!((problem.code, &*problem.message), (ProblemCode::Invalid, "who said a message is 1 to 200 characters"));
    // After a restart, the view still names it and the text is still there.
    drop(hub);
    let again = start(dir.path());
    assert_eq!(again.client.text(hash).unwrap(), whole);
}

#[test]
fn a_card_snoozed_over_the_api_comes_back_by_itself_when_its_time_comes() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let (tx, rx) = mpsc::channel();
    let listener = hub.client.clone();
    std::thread::spawn(move || {
        let _ = listener.stream(0, |p| tx.send(p).is_ok());
    });
    let content = CardContent {
        kind: CardKind::Note,
        priority: Priority::P2,
        title: "CI is green".into(),
        summary: None,
        blocks: vec![],
        options: vec![],
        suggested: None,
        why: None,
        about: vec![],
        from: vec![],
    };
    let card = hub.client.put_up(&content).unwrap();
    let now =
        i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()).unwrap();
    assert!(hub.client.snooze(&card.key, Some(now - 1)).unwrap_err().to_string().contains("passed"));
    let snoozed = hub.client.snooze(&card.key, Some(now + 300)).unwrap();
    assert!(matches!(snoozed.state, CardState::Later { until: Some(_) }));

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let p = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("the card comes back");
        if let Some(Item::Card(c)) = p.value
            && c.state == (CardState::Up { new: true })
            && p.cursor > snoozed.seq + 1
        {
            break;
        }
    }
    hub.client.snooze(&card.key, None).unwrap();
    assert_eq!(hub.client.unsnooze(&card.key).unwrap().state, CardState::Up { new: false });
}

#[test]
fn a_client_resuming_past_the_log_s_end_is_told_so_and_a_body_that_isn_t_json_is_refused_with_a_code() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let ahead = hub.client.stream(1_000, |_| true).unwrap_err().to_string();
    assert!(ahead.contains("log ends at"), "{ahead}");

    let (status, body) = post_raw(dir.path(), "/v1/say", "not json");
    assert!(status.starts_with("HTTP/1.1 422"), "{status}");
    let problem: pico_protocol::Problem = serde_json::from_str(&body).unwrap();
    assert_eq!(problem.code, ProblemCode::Invalid);
}

#[test]
fn a_second_hub_on_the_same_folder_refuses_to_start() {
    let dir = tempfile::tempdir().unwrap();
    let _first = start(dir.path());
    let second = Command::new(env!("CARGO_BIN_EXE_pico-hub"))
        .args(["serve", "--dir", dir.path().to_str().unwrap(), "--port", "0"])
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("already running"));
}

#[test]
fn pico_hub_with_no_command_serves_holding_answers_as_pico_hold_ms_says() {
    let dir = tempfile::tempdir().unwrap();
    let mut alone = Command::new(env!("CARGO_BIN_EXE_pico-hub"));
    alone.args(["--dir", dir.path().to_str().unwrap(), "--port", "0"]).env("PICO_HOLD_MS", "60000");
    let hub = start_with(dir.path(), alone);
    let content = CardContent {
        kind: CardKind::Note,
        priority: Priority::P2,
        title: "CI is green".into(),
        summary: None,
        blocks: vec![],
        options: vec![],
        suggested: None,
        why: None,
        about: vec![],
        from: vec![],
    };
    let card = hub.client.put_up(&content).unwrap();
    let held = hub.client.answer(&card.key, &Answer::Done).unwrap();
    let CardState::Held { until, .. } = held.state else { panic!("{:?}", held.state) };
    assert!(until - card.at >= 59_000, "held for a minute, not the default 5 s: {}", until - card.at);
}

#[test]
fn a_hold_that_isn_t_a_number_is_refused_before_the_hub_starts() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pico-hub"))
        .args(["serve", "--dir", dir.path().to_str().unwrap(), "--port", "0"])
        .env("PICO_HOLD_MS", "soon")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("soon"));
    assert!(!dir.path().join("hub.json").exists(), "it never listened");
}
