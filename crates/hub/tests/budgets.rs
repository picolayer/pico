//! The time budgets (docs/model.md → Fast and steady), as tests that fail when one breaks. They
//! measure, so they run in release on a real-size log: `cargo test -p pico-hub --release --test
//! budgets -- --ignored --test-threads=1` (one at a time, so neither slows the other).

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_agents::scripted::{Script, ScriptedBackend};
use pico_hub::{Engine, Hub, Places};
use pico_protocol::{Answer, Block, CardContent, CardKind, CardOption, Key, Priority, TaskState};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// The 95th percentile of `n` runs of `f`.
fn p95(n: usize, mut f: impl FnMut()) -> Duration {
    let mut times: Vec<Duration> = (0..n)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed()
        })
        .collect();
    times.sort();
    times[n * 95 / 100]
}

/// A card as big as a real one: a title, a line, two blocks and three options.
fn card(i: usize) -> CardContent {
    CardContent {
        kind: if i.is_multiple_of(2) { CardKind::Choice } else { CardKind::Note },
        priority: [Priority::P0, Priority::P1, Priority::P2, Priority::P3][i % 4],
        title: format!("card {i}: the ingest-api deploy stopped at a migration").into(),
        summary: Some("lock timeout on migration 0042; nothing was applied".into()),
        blocks: vec![
            Block::Text { text: "The migration waited on a lock held by last night's backfill.".into() },
            Block::Facts { facts: vec![] },
        ],
        options: ["retry", "rollback", "leave"]
            .iter()
            .map(|id| CardOption { id: (*id).into(), label: format!("{id} it").into(), detail: None })
            .collect(),
        suggested: (i.is_multiple_of(2)).then(|| "retry".into()),
        why: None,
        about: vec![],
        from: vec![],
    }
}

#[test]
#[ignore = "measures; run in release with --ignored"]
fn the_hub_keeps_its_budgets_with_100k_events() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    let hub = Hub::open(&path).unwrap();
    for i in 0..100_000 {
        hub.say(&format!("request number {i}: fix the flaky test in ingest")).unwrap();
    }
    // A thousand cards waiting: far more than anyone should have.
    let keys: Vec<Key> = (0..1_000).map(|i| hub.put_up(card(i)).unwrap().key).collect();
    let say = p95(200, || {
        hub.say("check the deploy").unwrap();
    });
    let mut i = 1_000;
    let put_up = p95(200, || {
        i += 1;
        hub.put_up(card(i)).unwrap();
    });
    let mut next = keys.iter().cloned();
    let answer = p95(200, || {
        hub.answer(&next.next().unwrap(), Answer::Done).unwrap();
    });
    let view = p95(200, || {
        std::hint::black_box(hub.view());
    });
    let cursor = hub.view().cursor - 50;
    let since = p95(200, || {
        std::hint::black_box(hub.since(cursor).unwrap());
    });
    // A client catching up from the start: every item there is, with no read of the log.
    let since_start = p95(50, || {
        std::hint::black_box(hub.since(0).unwrap());
    });
    drop(hub);
    let start = Instant::now();
    let reopened = Hub::open(&path).unwrap();
    let open = start.elapsed();
    eprintln!(
        "say p95 {say:?} · card p95 {put_up:?} · answer p95 {answer:?} · view p95 {view:?} · since p95 {since:?} · since(0) p95 {since_start:?} · open {open:?}"
    );
    assert!(say < Duration::from_millis(10), "saying something: {say:?} (budget 10 ms, so it shows within 100 ms)");
    assert!(put_up < Duration::from_millis(10), "putting a card up: {put_up:?} (budget 10 ms)");
    assert!(answer < Duration::from_millis(10), "answering a card: {answer:?} (budget 10 ms)");
    assert!(view < Duration::from_millis(50), "reading the view: {view:?} (budget 50 ms)");
    assert!(since < Duration::from_millis(50), "catching up: {since:?} (budget 50 ms)");
    // Every one of the 101,000 items, each as it is now: measured at a 12–14 ms p95 (from 140 ms
    // when it read the log under the hub's lock).
    assert!(since_start < Duration::from_millis(50), "catching up from the start: {since_start:?} (budget 50 ms)");
    assert!(open < Duration::from_secs(1), "starting the hub: {open:?} (budget 1 s)");
    assert_eq!(reopened.view().requests.len(), pico_protocol::VIEW_LIMIT);
    assert_eq!(reopened.view().cards.len(), 1_200, "every card, held ones too");
}

/// Pico's own part of the work, its agents answering at once: from saying it to its card, with a
/// log as long as a real one and hundreds of pieces of work behind it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "measures; run in release with --ignored"]
async fn pico_adds_little_to_the_time_its_agents_take() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::open(&dir.path().join("hub.db")).unwrap().with_hold(0));
    for i in 0..50_000 {
        hub.say(&format!("request number {i}: fix the flaky test in ingest")).unwrap();
    }
    hub.act(true).unwrap();
    let (lead, agent) = (ScriptedBackend::named("lead"), ScriptedBackend::new());
    let root = dir.path().canonicalize().unwrap();
    let places = Places { work: root.join("work"), data: root.join("data"), home: None, code: vec![] };
    let engine = Engine::new(Arc::clone(&hub), Arc::new(lead.clone()), Arc::new(agent.clone()), places);
    let (stopping, stopped) = watch::channel(false);
    let engine = tokio::spawn(engine.run(stopped));
    let step = |n: usize| {
        let work = json!({"title": "Fix the flaky test in ingest", "instructions": "Do it well."});
        lead.push(Script::new().turn(|t| t.end(json!({"reply": "On it.", "start": vec![work; n]}))));
        for _ in 0..n {
            let report =
                json!({"status": "done", "summary": "Fixed", "handover": "Nothing is left.", "proof": "12 passed"});
            agent.push(Script::new().turn(|t| t.end(report)));
        }
    };
    let all_done = async |n: u64| {
        let deadline = Instant::now() + Duration::from_secs(30);
        while {
            let tasks = hub.view().tasks;
            tasks.first().is_none_or(|t| t.seq <= n) || tasks.iter().any(|t| t.state != TaskState::Done)
        } {
            assert!(Instant::now() < deadline, "the work isn't done");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    let newest = || hub.view().tasks.first().map_or(0, |t| t.seq);
    for _ in 0..40 {
        let before = newest();
        step(8);
        hub.say("fix the flaky tests").unwrap();
        all_done(before).await;
    }
    let mut times = vec![];
    for _ in 0..100 {
        let before = newest();
        step(1);
        let start = Instant::now();
        hub.say("fix the flaky test").unwrap();
        all_done(before).await;
        times.push(start.elapsed());
    }
    times.sort();
    let through = times[95];
    let view = p95(200, || {
        std::hint::black_box(hub.view());
    });
    eprintln!("say to done p95 {through:?} · view with work p95 {view:?}");
    assert!(through < Duration::from_millis(100), "from saying it to its card: {through:?} (budget 100 ms)");
    assert!(view < Duration::from_millis(50), "reading the view: {view:?} (budget 50 ms)");
    stopping.send_replace(true);
    engine.await.unwrap();
}
