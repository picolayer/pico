//! The hub's hot paths against the time budgets (docs/model.md → Fast and steady), on a log as big
//! as a real one. `cargo bench -p pico-hub`; `tests/budgets.rs` fails the build when one breaks.

#![allow(clippy::unwrap_used, reason = "tests and benchmarks should fail loudly")]

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use pico_hub::Hub;
use std::hint::black_box;

/// A hub whose log already holds `n` things you said, on disk.
fn filled(n: usize) -> (tempfile::TempDir, Hub) {
    let dir = tempfile::tempdir().unwrap();
    let hub = Hub::open(&dir.path().join("hub.db")).unwrap();
    for i in 0..n {
        hub.say(&format!("request number {i}: fix the flaky test in ingest")).unwrap();
    }
    (dir, hub)
}

fn benches(c: &mut Criterion) {
    let (_dir, hub) = filled(100_000);
    c.bench_function("say, 100k in the log", |b| b.iter(|| hub.say(black_box("check the deploy")).unwrap()));
    c.bench_function("view, 100k in the log", |b| b.iter(|| black_box(hub.view())));
    c.bench_function("since: the last 50 changes", |b| {
        let cursor = hub.view().cursor - 50;
        b.iter(|| black_box(hub.since(cursor).unwrap()));
    });
    let path = _dir.path().join("hub.db");
    let mut g = c.benchmark_group("start");
    g.sample_size(10);
    g.bench_function("open: rebuild from 100k events", |b| {
        b.iter_batched(|| (), |_| black_box(Hub::open(&path).unwrap()), BatchSize::PerIteration);
    });
    g.finish();
}

criterion_group!(hub, benches);
criterion_main!(hub);
