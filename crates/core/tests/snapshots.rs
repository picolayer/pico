//! Snapshot tests of what people and the model actually read: the brief, and the lead's context.
//! Review changes with `cargo insta review`.

use pico_agents::scripted::Script;
use pico_core::testkit::*;
use pico_protocol::*;
use serde_json::json;

/// A day with one of everything.
async fn busy_world() -> World {
    let mut w = World::new().await;
    w.agents.push(Script::new().turn(|t| t.text("reading the test").hang()));
    w.agents.push(Script::new().turn(|t| {
        t.end(report(Report::needs_decision("Squash or merge PR #42?", &["squash", "merge"], Some("squash"))))
    }));
    w.agents.push(
        Script::new().turn(|t| {
            t.end(report(Report::done("Bumped serde to 1.0.229", Some("https://github.com/acme/app/pull/43"))))
        }),
    );
    w.agents.push(Script::new().turn(|t| t.end(report(Report::done("Updated the README", None)))));
    w.agents.push(
        Script::new().turn(|t| {
            t.end(report(Report::blocked("Can't reach staging", "Staging DB is down; infra on-call can fix")))
        }),
    );
    w.agents.push(Script::new().turn(|t| t.permission("Bash", json!({"command": "rm -rf target"})).hang()));
    w.model.will(vec![
        start_worker("Fix flaky ingest test", "/code/ingest", "Make it pass reliably"),
        start_worker("Land PR #42", "/code/app", "Get PR 42 merged"),
        start_worker("Bump serde", "/code/app", "Bump serde"),
        start_worker("README refresh", "/code/app", "Refresh the README"),
        start_worker("Migrate staging", "/code/api", "Run migrations on staging"),
        start_worker("Clean build cache", "/code/app", "Free disk space"),
    ]);
    w.say("morning batch").await;
    w
}

#[tokio::test]
async fn the_brief_reads_well() {
    let w = busy_world().await;
    insta::assert_snapshot!(w.brief_text().await);
}

#[tokio::test]
async fn what_the_lead_sees_for_a_message() {
    let mut w = busy_world().await;
    // On the user's clock (Settings → Time zone).
    pico_core::zone::save(&w.store, Some("Europe/Kyiv")).await.unwrap();
    w.say("what's blocking staging?").await;
    insta::assert_snapshot!(w.model.last_request().unwrap().context);
}

#[tokio::test]
async fn the_brief_as_json_for_clients() {
    let w = busy_world().await;
    insta::assert_json_snapshot!(w.brief().await);
}
