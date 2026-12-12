//! Behaviour: what you can count on, written as what you'd do and what you'd see. Each test is a
//! story; its name says the behaviour.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_hub::{Hub, SayError};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

/// A hub whose clock starts at 1000 and moves one second each time it's read.
fn hub() -> Hub {
    let t = Arc::new(AtomicI64::new(1_000));
    Hub::in_memory().unwrap().with_clock(move || t.fetch_add(1_000, Ordering::SeqCst))
}

fn texts(hub: &Hub) -> Vec<String> {
    hub.view().requests.into_iter().map(|r| r.text.preview().to_string()).collect()
}

#[test]
fn what_you_say_is_kept_and_shown_newest_first() {
    let hub = hub();
    hub.say("fix the flaky test").unwrap();
    hub.say("check the deploy").unwrap();
    assert_eq!(texts(&hub), ["check the deploy", "fix the flaky test"]);
}

#[test]
fn each_request_has_a_key_that_names_it() {
    let hub = hub();
    let r = hub.say("fix the flaky test").unwrap();
    assert_eq!(r.key.clone(), pico_protocol::Key::Message(r.seq));
    assert_eq!(serde_json::to_value(&r).unwrap()["key"], format!("m{}", r.seq));
    assert_eq!(hub.view().requests[0], r);
}

#[test]
fn spaces_around_what_you_say_are_dropped_and_blank_says_nothing() {
    let hub = hub();
    assert_eq!(hub.say("  fix it \n").unwrap().text.preview(), "fix it");
    assert!(matches!(hub.say("   \n "), Err(SayError::Blank)));
    assert_eq!(texts(&hub), ["fix it"]);
}

#[test]
fn everything_is_still_there_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    {
        let hub = Hub::open(&path).unwrap();
        hub.say("fix the flaky test").unwrap();
        hub.say("check the deploy").unwrap();
    }
    let hub = Hub::open(&path).unwrap();
    assert_eq!(texts(&hub), ["check the deploy", "fix the flaky test"]);
    hub.say("and the docs").unwrap();
    assert_eq!(hub.view().requests[0].text.preview(), "and the docs");
}

#[test]
fn the_log_refuses_to_change_or_lose_what_was_said_whatever_writes_to_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    Hub::open(&path).unwrap().say("fix the flaky test").unwrap();
    // Anything else with the file open, as another program would.
    let other = rusqlite::Connection::open(&path).unwrap();
    let changed = other.execute("UPDATE events SET body = '{}'", []).unwrap_err();
    assert!(changed.to_string().contains("never changed"), "{changed}");
    let deleted = other.execute("DELETE FROM events", []).unwrap_err();
    assert!(deleted.to_string().contains("never deleted"), "{deleted}");
    drop(other);
    assert_eq!(texts(&Hub::open(&path).unwrap()), ["fix the flaky test"]);
}

#[test]
fn built_again_from_the_log_the_view_is_the_same() {
    let hub = hub();
    for t in ["one", "two", "three"] {
        hub.say(t).unwrap();
    }
    assert_eq!(hub.rebuilt().unwrap(), hub.view());
}

#[test]
fn a_client_that_was_away_gets_exactly_what_it_missed() {
    let hub = hub();
    hub.say("one").unwrap();
    let cursor = hub.view().cursor;
    hub.say("two").unwrap();
    hub.say("three").unwrap();
    let mut copy = pico_protocol::View { cursor, ..Default::default() };
    for p in hub.since(cursor).unwrap() {
        copy.apply(&p);
    }
    assert_eq!(copy.requests.iter().map(|r| r.text.preview()).collect::<Vec<_>>(), ["three", "two"]);
    assert_eq!(copy.cursor, hub.view().cursor);
}

#[test]
fn every_client_hears_every_change_as_it_happens() {
    let hub = hub();
    let (mut a, mut b) = (hub.subscribe(), hub.subscribe());
    let r = hub.say("fix the flaky test").unwrap();
    for rx in [&mut a, &mut b] {
        let p = rx.try_recv().unwrap();
        assert_eq!((p.key.clone(), p.value), (r.key.clone(), Some(pico_protocol::Item::Request(r.clone()))));
    }
}

#[test]
fn a_copy_kept_from_patches_matches_the_hub() {
    let hub = hub();
    let mut copy = hub.view();
    let mut rx = hub.subscribe();
    for i in 0..250 {
        hub.say(&format!("request {i}")).unwrap();
    }
    while let Ok(p) = rx.try_recv() {
        copy.apply(&p);
    }
    assert_eq!(copy, hub.view(), "the newest 200, in the same order, at the same cursor");
}
