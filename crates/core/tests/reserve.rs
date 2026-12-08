//! Usage kept back for critical work, and agents kept to some projects (Settings → Agents).

use chrono::TimeDelta;
use pico_agents::scripted::Script;
use pico_core::model::{ToolCall, tools};
use pico_core::testkit::*;
use pico_protocol::*;
use serde_json::json;

/// Unix seconds, `hours` after the test world starts.
fn in_hours(hours: i64) -> u64 {
    u64::try_from((t0() + TimeDelta::hours(hours)).timestamp()).unwrap()
}

fn done(what: &str) -> Script {
    Script::new().turn(|t| t.end(report(Report::done(what, Some("cargo test: ok")))))
}

#[tokio::test]
async fn an_agent_kept_to_projects_only_takes_their_work() {
    let mut w = World::with_config(with_spare_agent()).await;
    let kept = vec![AgentProjects { agent: "scripted".into(), projects: vec!["monorepo".into()] }];
    pico_core::reserve::save_agent_projects(&w.store, &kept).await.unwrap();
    w.spare.push(done("Fixed the app"));
    w.agents.push(done("Fixed the monorepo"));

    w.model.will(vec![start_worker("Fix the app", "/code/app", "Fix it")]);
    w.say("fix the app").await;
    w.model.will(vec![start_worker("Fix the monorepo", "/code/monorepo", "Fix it")]);
    w.say("fix the monorepo").await;

    let (app, mono) = (w.task(1).await, w.task(2).await);
    assert_eq!((app.backend.as_str(), app.status), ("spare", TaskStatus::Done), "the default isn't for the app");
    assert_eq!((mono.backend.as_str(), mono.status), ("scripted", TaskStatus::Done));
    // The lead knows.
    let prompt = w.model.last_request().unwrap().context;
    assert!(prompt.contains("scripted (scripted) — only for monorepo"), "{prompt}");
}

#[tokio::test]
async fn down_to_its_reserve_an_agent_runs_only_critical_work_until_it_resets() {
    let mut w = World::new().await;
    let reserve =
        Reserve { percent: 20, priority: Priority::P0, projects: vec!["urgent".into()], contexts: vec!["work".into()] };
    pico_core::reserve::save(&w.store, &reserve).await.unwrap();
    // 90% of its 5-hour window used, so it's down to the last 20%.
    let event = json!({"rate_limit_info": {"unifiedWindows": {
        "five_hour": {"utilization": 0.9, "resetsAt": in_hours(2)},
        "seven_day": {"utilization": 0.3, "resetsAt": in_hours(100)}
    }}});
    pico_agents::limits::observe("default", &event);

    w.agents.push(done("Fixed the urgent bug"));
    w.agents.push(done("Answered the work thread"));
    w.agents.push(done("Tidied the app"));

    w.model.will(vec![start_worker("Tidy the app", "/code/app", "Tidy it")]);
    w.say("tidy the app").await;
    let b = w.brief().await;
    assert_eq!(w.task(1).await.status, TaskStatus::Queued, "not critical: it waits");
    let card = b.cards.iter().find(|c| c.title == "scripted is down to its reserve").expect("a card says so");
    // The time is this Mac's.
    let body = card.body.as_deref().unwrap();
    assert!(body.starts_with("t1 wait: it keeps its last 20% for critical work. They resume when it resets at "));
    assert!(body.ends_with(":00 AM.") || body.ends_with(":00 PM."), "{body}");
    assert_eq!(card.actions.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(), ["Run now"]);

    // Critical work goes: a project you named, and a context you named.
    w.model.will(vec![start_worker("Fix the urgent bug", "/code/urgent", "Fix it")]);
    w.say("fix the urgent bug").await;
    w.model.will(vec![ToolCall::new(
        tools::START_WORKER,
        json!({"title": "Answer the work thread", "repo": "/code/app", "instructions": "Answer", "context": "work"}),
    )]);
    w.say("answer the work thread").await;
    assert_eq!(w.task(2).await.status, TaskStatus::Done);
    let work = w.task(3).await;
    assert_eq!((work.status, work.context.as_deref()), (TaskStatus::Done, Some("work")));
    assert_eq!(w.task(1).await.status, TaskStatus::Queued, "still waiting");

    // The window resets: what waited goes.
    w.advance_minutes(2 * 60 + 1).await;
    assert_eq!(w.task(1).await.status, TaskStatus::Done, "{}", w.brief_text().await);
    assert!(!w.brief().await.cards.iter().any(|c| c.title.ends_with("down to its reserve")));
}

#[tokio::test]
async fn work_goes_to_an_agent_with_more_than_its_reserve() {
    let mut cfg = with_spare_agent();
    // Its own account, which hasn't said how much is used.
    cfg.agents[0].home = Some("/tmp/pico-test-reserve-spare".into());
    let mut w = World::with_config(cfg).await;
    pico_core::reserve::save(&w.store, &Reserve { percent: 20, ..Reserve::default() }).await.unwrap();
    // The same as the other test says of the default account (they may run at once).
    let event = json!({"rate_limit_info": {"unifiedWindows": {
        "five_hour": {"utilization": 0.9, "resetsAt": in_hours(2)},
        "seven_day": {"utilization": 0.3, "resetsAt": in_hours(100)}
    }}});
    pico_agents::limits::observe("default", &event);
    w.spare.push(done("Tidied on the spare"));

    w.model.will(vec![start_worker("Tidy the app", "/code/app", "Tidy it")]);
    w.say("tidy the app").await;
    let t = w.task(1).await;
    assert_eq!((t.backend.as_str(), t.status), ("spare", TaskStatus::Done));
}

#[tokio::test]
async fn work_runs_on_the_agent_model_and_effort_chosen_in_settings() {
    let mut w = World::with_config(with_spare_agent()).await;
    let chosen = Models {
        workers: ModelChoice { harness: Some("spare".into()), model: Some("opus".into()), effort: Some(Effort::High) },
        ..Models::default()
    };
    pico_core::models::save(&w.store, &chosen).await.unwrap();
    w.spare.push(done("Tidied on the spare"));

    w.model.will(vec![start_worker("Tidy the app", "/code/app", "Tidy it")]);
    w.say("tidy the app").await;
    let t = w.task(1).await;
    assert_eq!((t.backend.as_str(), t.status), ("spare", TaskStatus::Done));
    let started = w.spare.calls().into_iter().find_map(|c| match c {
        pico_agents::scripted::Call::Start { model, effort, .. } => Some((model, effort)),
        _ => None,
    });
    assert_eq!(started, Some((Some("opus".into()), Some("high".into()))));
    // The lead knows where work goes.
    let prompt = w.model.last_request().unwrap().context;
    let agents = prompt.split("AGENTS").nth(1).unwrap();
    assert!(agents.trim_start().lines().nth(1).unwrap().starts_with("spare"), "{agents}");
}
