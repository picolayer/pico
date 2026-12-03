//! A daemon with scripted workers and a busy day already in progress, for the UI's end-to-end
//! tests (`ui/e2e`) and for trying the UI without real agents:
//!
//! ```sh
//! cargo run -p monism-daemon --example fixture        # prints: READY http://127.0.0.1:<port>
//! ```
//!
//! The lead runs offline: `in <path>: <instructions>` starts a worker, which keeps working until
//! stopped. The store is in memory, so every run starts from the same state. The token is
//! `e2e-token`; `PORT` picks the port (default: any free one).

use monism_agents::Backend;
use monism_agents::scripted::{Script, ScriptedBackend};
use monism_core::testkit::{report, test_config};
use monism_core::{Clock, Core, OfflineModel, RecordingNotifier, Services, SystemClock, WorkerPool};
use monism_daemon::AppState;
use monism_daemon::client::Client;
use monism_protocol::Report;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

const TOKEN: &str = "e2e-token";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let store = monism_store::Store::in_memory().await?;
    let agents = ScriptedBackend::new();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let pool = WorkerPool::new(vec![Arc::new(agents.clone()) as Arc<dyn Backend>]);
    let services = Services {
        clock: clock.clone(),
        model: Arc::new(OfflineModel),
        notifier: Arc::new(RecordingNotifier::default()),
    };
    let core = Core::new(store.clone(), pool, services, test_config());
    let state = AppState::new(store, core.pool().clone(), clock, TOKEN.into());

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(0);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let url = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(monism_daemon::serve(listener, state, core, Duration::from_millis(200), async {
        let _ = tokio::signal::ctrl_c().await;
    }));

    seed(&agents, &Client::new(&url, TOKEN)).await?;
    // Anything started from the UI keeps working until it's stopped.
    for _ in 0..20 {
        agents.push(Script::new().turn(|t| t.text("working on it").hang()));
    }
    println!("READY {url}");
    server.await?
}

/// One of everything: a running task, a question, a permission request, done (with and without
/// proof) and blocked.
async fn seed(agents: &ScriptedBackend, c: &Client) -> anyhow::Result<()> {
    let day: Vec<(&str, Script)> = vec![
        ("in /code/ingest: Fix flaky ingest test", Script::new().turn(|t| t.text("reading the test").hang())),
        (
            "in /code/app: Land PR #42",
            Script::new()
                .turn(|t| {
                    t.end(report(Report::needs_decision(
                        "Squash or merge PR #42?",
                        &["squash", "merge"],
                        Some("squash"),
                    )))
                })
                .turn(|t| t.end(report(Report::done("Merged PR #42", Some("https://github.com/acme/app/pull/42"))))),
        ),
        (
            "in /code/app: Bump serde",
            Script::new().turn(|t| {
                t.end(report(Report::done("Bumped serde to 1.0.229", Some("https://github.com/acme/app/pull/43"))))
            }),
        ),
        (
            "in /code/app: README refresh",
            Script::new().turn(|t| t.end(report(Report::done("Updated the README", None)))),
        ),
        (
            "in /code/api: Migrate staging",
            Script::new().turn(|t| {
                t.end(report(Report::blocked("Can't reach staging", "Staging DB is down; infra on-call can fix")))
            }),
        ),
        (
            "in /code/app: Clean build cache",
            Script::new().turn(|t| {
                t.permission("Bash", json!({"command": "rm -rf target", "description": "Delete build output"}))
                    .end(report(Report::done("Freed 2.1 GB", Some("du -sh target: 0B"))))
            }),
        ),
    ];
    for (message, script) in day {
        agents.push(script);
        c.say(message).await?;
    }
    for _ in 0..200 {
        let b = c.brief().await?;
        if b.needs_you.len() == 2 && b.done.len() == 2 && b.blocked.len() == 1 && b.in_progress.len() == 3 {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    anyhow::bail!("the fixture's day didn't settle: {}", c.brief().await?)
}
