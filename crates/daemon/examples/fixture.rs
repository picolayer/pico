//! A daemon with scripted workers and a busy day already in progress, for the UI's end-to-end
//! tests (`ui/e2e`) and for trying the UI without real agents:
//!
//! ```sh
//! cargo run -p pico-daemon --example fixture        # prints: READY http://127.0.0.1:<port>
//! ```
//!
//! The lead runs offline: `in <path>: <instructions>` starts a worker, which keeps working until
//! stopped. The store is in memory, so every run starts from the same state. The token is
//! `e2e-token`; `PORT` picks the port (default: any free one).

use pico_agents::Backend;
use pico_agents::scripted::{Script, ScriptedBackend};
use pico_core::model::{DiscussRequest, DiscussResponse, LeadModel, LeadRequest, LeadResponse, ModelError};
use pico_core::testkit::{report, test_config};
use pico_core::{Clock, Core, OfflineModel, RecordingNotifier, Services, SystemClock, WorkerPool};
use pico_daemon::AppState;
use pico_daemon::client::Client;
use pico_protocol::{Check, CheckStatus, Choice, Fact, FactTone, NextStep, Report};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

const TOKEN: &str = "e2e-token";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let store = pico_store::Store::in_memory().await?;
    let agents = ScriptedBackend::new();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let pool = WorkerPool::new(vec![Arc::new(agents.clone()) as Arc<dyn Backend>]);
    let services = Services {
        clock: clock.clone(),
        model: Arc::new(FixtureLead),
        notifier: Arc::new(RecordingNotifier::default()),
        activity: pico_core::Activity::default(),
        developer: pico_core::developer::Developer::default(),
    };
    let core = Core::new(store.clone(), pool, services, test_config());
    let state = AppState::new(
        store,
        core.pool().clone(),
        clock,
        core.activity(),
        TOKEN.into(),
        Default::default(),
        core.developer(),
    );
    let _ = state.chat.set(Arc::new(FixtureLead));
    // Files attached in the prompt are kept here while the fixture runs.
    let attached = tempfile::tempdir()?;
    let _ = state.attachments.set(attached.path().to_path_buf());
    // Two accounts for Settings' usage: Claude has reported its plan's windows, Codex hasn't.
    let _ = state.agents.set(vec![
        pico_daemon::usage::Agent { name: "claude".into(), kind: "claude".into(), home: None },
        pico_daemon::usage::Agent { name: "codex".into(), kind: "codex".into(), home: None },
    ]);
    let in_hours = |h: u64| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() + h * 3600
    };
    pico_agents::limits::observe(
        &pico_agents::limits::account_key(None),
        &json!({"type": "rate_limit_event", "rate_limit_info": {"status": "allowed", "unifiedWindows": {
            "five_hour": {"utilization": 0.42, "resetsAt": in_hours(3)},
            "seven_day": {"utilization": 0.18, "resetsAt": in_hours(100)},
        }}}),
    );

    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(0);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let url = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(pico_daemon::serve(listener, state, core, Duration::from_millis(200), async {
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

/// A report the way workers are asked to write them: a headline, checks, facts, next steps.
fn serde_report() -> Report {
    let mut r = Report::done("Bumped serde to 1.0.229", Some("https://github.com/acme/app/pull/43"));
    r.checks = vec![
        Check {
            name: "cargo test --workspace".into(),
            status: CheckStatus::Pass,
            summary: Some("228 passed, 0 failed".into()),
            detail: Some(
                "$ cargo test --workspace\n   Compiling app v0.4.0\ntest result: ok. 228 passed; 0 failed".into(),
            ),
            url: None,
            fix: None,
        },
        Check {
            name: "cargo clippy".into(),
            status: CheckStatus::Pass,
            summary: Some("no warnings".into()),
            detail: None,
            url: None,
            fix: None,
        },
    ];
    r.facts = vec![
        Fact { label: "serde".into(), value: "1.0.228 → 1.0.229".into(), tone: None },
        Fact { label: "breaking changes".into(), value: "none".into(), tone: Some(FactTone::Ok) },
    ];
    r.next = vec![
        NextStep {
            label: "Bump tokio too".into(),
            detail: Some("tokio is 2 minors behind; same kind of bump, tests re-run".into()),
            instructions: Some("Bump tokio to the latest 1.x and run the tests.".into()),
            url: None,
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
        NextStep {
            label: "Open PR #43".into(),
            detail: Some("review the diff on GitHub".into()),
            instructions: None,
            url: Some("https://github.com/acme/app/pull/43".into()),
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
    ];
    r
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
                    t.end(report(Report {
                        context: Some(
                            "PR #42 is approved and CI passed. It has 14 commits, most of them fixups from review."
                                .into(),
                        ),
                        choices: vec![
                            Choice {
                                option: "squash".into(),
                                does: "Merges it as one commit".into(),
                                pros: vec!["main's history stays linear".into()],
                                cons: vec!["the review fixups' detail is lost".into()],
                                one_way: true,
                            },
                            Choice {
                                option: "merge".into(),
                                does: "Merges all 14 commits with a merge commit".into(),
                                pros: vec!["keeps every commit".into()],
                                cons: vec!["noisy history".into()],
                                one_way: true,
                            },
                        ],
                        ..Report::needs_decision("Squash or merge PR #42?", &["squash", "merge"], Some("squash"))
                    }))
                })
                .turn(|t| t.end(report(Report::done("Merged PR #42", Some("https://github.com/acme/app/pull/42"))))),
        ),
        ("in /code/app: Bump serde", Script::new().turn(|t| t.end(report(serde_report())))),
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

/// The offline lead, which also answers questions about decisions (by repeating them back).
struct FixtureLead;

#[async_trait::async_trait]
impl LeadModel for FixtureLead {
    async fn step(&self, req: &LeadRequest) -> Result<LeadResponse, ModelError> {
        OfflineModel.step(req).await
    }

    async fn discuss(&self, req: &DiscussRequest) -> Result<DiscussResponse, ModelError> {
        let question = req.context.rsplit("THE QUESTION\n").next().unwrap_or_default().trim();
        Ok(DiscussResponse { answer: format!("The fixture can't look into \"{question}\"."), ..Default::default() })
    }
}
