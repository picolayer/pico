//! A limit that no longer holds is over before its reset: here the lead ran out, then Claude Code
//! said its account has usage (you signed in to another, or the plan reset early). Its own test
//! binary: what Claude Code said is kept process-wide.

use chrono::TimeDelta;
use pico_core::testkit::*;
use serde_json::json;

#[tokio::test]
async fn the_lead_is_back_as_soon_as_claude_code_says_its_account_has_usage() {
    let mut w = World::new().await;
    let in_days = |d: i64| u64::try_from((t0() + TimeDelta::days(d)).timestamp()).unwrap();
    w.model.will_run_out(Some(in_days(3)));
    w.say("what's left on the release?").await;
    w.settle().await;
    let out = w.brief().await.usage;
    assert_eq!(out.len(), 1, "the lead is out until its weekly reset");
    assert_eq!(out[0].agent, "lead");

    // Claude Code says the account (your usual login) has room again: 27% and 6%.
    pico_agents::limits::observe(
        &pico_agents::limits::account_key(None),
        &json!({"type": "rate_limit_event", "rate_limit_info": {"status": "allowed", "unifiedWindows": {
            "five_hour": {"utilization": 0.27, "resetsAt": in_days(1)},
            "seven_day": {"utilization": 0.06, "resetsAt": in_days(5)},
        }}}),
    );
    w.model.will(vec![reply("Two PRs left.")]);
    w.advance_minutes(1).await;
    assert!(w.brief().await.usage.is_empty(), "no longer out");
    assert!(w.messages().await.iter().any(|m| m == "Two PRs left."), "your message was read");
    assert!(w.log_kinds().await.contains(&"usage_stale".to_string()));
}
