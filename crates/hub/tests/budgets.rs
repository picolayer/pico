//! The time budgets (docs/model.md → Fast and steady), as tests that fail when one breaks. They
//! measure, so they run in release on a real-size log: `cargo test -p pico-hub --release --test
//! budgets -- --ignored`.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use pico_hub::Hub;
use std::time::{Duration, Instant};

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

#[test]
#[ignore = "measures; run in release with --ignored"]
fn the_hub_keeps_its_budgets_with_100k_events() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hub.db");
    let hub = Hub::open(&path).unwrap();
    for i in 0..100_000 {
        hub.say(&format!("request number {i}: fix the flaky test in ingest")).unwrap();
    }
    let say = p95(200, || {
        hub.say("check the deploy").unwrap();
    });
    let view = p95(200, || {
        std::hint::black_box(hub.view());
    });
    let cursor = hub.view().cursor - 50;
    let since = p95(200, || {
        std::hint::black_box(hub.since(cursor).unwrap());
    });
    drop(hub);
    let start = Instant::now();
    let reopened = Hub::open(&path).unwrap();
    let open = start.elapsed();
    eprintln!("say p95 {say:?} · view p95 {view:?} · since p95 {since:?} · open {open:?}");
    assert!(say < Duration::from_millis(10), "saying something: {say:?} (budget 10 ms, so it shows within 100 ms)");
    assert!(view < Duration::from_millis(50), "reading the view: {view:?} (budget 50 ms)");
    assert!(since < Duration::from_millis(50), "catching up: {since:?} (budget 50 ms)");
    assert!(open < Duration::from_secs(1), "starting the hub: {open:?} (budget 1 s)");
    assert_eq!(reopened.view().requests.len(), pico_protocol::VIEW_LIMIT);
}
