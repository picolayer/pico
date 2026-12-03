//! What the lead and the workers use is recorded, step by step, to find where tokens go.

use chrono::TimeDelta;
use monism_agents::scripted::Script;
use monism_core::testkit::*;
use monism_protocol::*;

#[tokio::test]
async fn every_lead_step_and_worker_turn_records_what_it_used() {
    let mut w = World::new().await;
    w.agents.push(
        Script::new()
            .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], Some("retry")))))
            .turn(|t| t.end(report(Report::done("Fixed", Some("cargo test: ok"))))),
    );
    w.model.will(vec![start_worker("Fix flaky test", "/code/app", "Fix it")]);
    w.say("fix the flaky test").await;
    w.answer(1, "retry").await;

    let r = w.store.usage_report(t0() - TimeDelta::hours(1), 10).await.unwrap();
    let lead = r.totals.iter().find(|t| t.who == "lead").expect("the lead's step");
    assert_eq!((lead.model.as_str(), lead.steps, lead.cache_read_tokens), ("scripted-lead", 1, 2500));
    let worker = r.totals.iter().find(|t| t.who == "worker").expect("the worker's turns");
    assert_eq!(
        (worker.agent.as_deref(), worker.steps, worker.input_tokens, worker.output_tokens, worker.cache_read_tokens),
        (Some("scripted"), 2, 400, 200, 1600)
    );
    assert!((worker.cost_usd - 0.02).abs() < 1e-9);
    assert_eq!(worker.unpriced_steps, 0);
    assert_eq!(r.tasks.len(), 1);
    assert_eq!((r.tasks[0].task_id, r.tasks[0].title.as_str(), r.tasks[0].tokens), (TaskId(1), "Fix flaky test", 2200));

    // Only what happened since.
    let later = w.store.usage_report(t0() + TimeDelta::hours(1), 10).await.unwrap();
    assert!(later.totals.is_empty() && later.tasks.is_empty());
}
