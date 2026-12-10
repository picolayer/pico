//! End to end: the real `pico-hub` binary, on a free port in a fresh folder, driven only through
//! its HTTP API by the same client the app uses.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_client::Client;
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
    let _ = std::fs::remove_file(dir.join("hub.json"));
    let child = Command::new(env!("CARGO_BIN_EXE_pico-hub"))
        .args(["serve", "--dir", dir.to_str().unwrap(), "--port", "0"])
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // Owned from here, so it's stopped even if the test fails.
    let mut running = Running { child, client: Client::new("http://127.0.0.1:0", "") };
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(client) = Client::from_dir(dir)
            && client.health().is_ok_and(|h| h.ok)
        {
            running.client = client;
            return running;
        }
        assert!(Instant::now() < deadline, "the hub didn't start");
        std::thread::sleep(Duration::from_millis(20));
    }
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
    assert_eq!(heard.value.as_ref(), Some(&r));
    assert_eq!(hub.client.view().unwrap().requests, vec![r.clone()]);

    drop(hub);
    let hub = start(dir.path());
    assert_eq!(hub.client.view().unwrap().requests, vec![r], "kept across a restart");
}

#[test]
fn without_the_token_nothing_is_said_or_seen() {
    let dir = tempfile::tempdir().unwrap();
    let hub = start(dir.path());
    let port: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("hub.json")).unwrap()).unwrap();
    let stranger = Client::new(format!("http://127.0.0.1:{}", port["port"]), "wrong");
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
            got.push(p.value.unwrap().text.to_string());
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
    let listener = hub.client.clone();
    std::thread::spawn(move || {
        let _ = listener.stream(0, |_| true);
        let _ = done.send(());
    });
    std::thread::sleep(Duration::from_millis(100));

    hub.client.stop().unwrap();
    ended.recv_timeout(Duration::from_secs(5)).expect("the stream ends");
    let deadline = Instant::now() + Duration::from_secs(5);
    while hub.child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline, "the hub didn't exit");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(hub.client.health().is_err(), "nothing answers once it's gone");

    let again = start(dir.path());
    let texts: Vec<_> = again.client.view().unwrap().requests.iter().map(|r| r.text.to_string()).collect();
    assert_eq!(texts, ["before the update"]);
}
