//! `GET /v1/agents/usage`, for Settings: each agent account's plan windows (as the agent last
//! reported them) and what Pico used of it.

use crate::{ApiResult, Shared};
use axum::Json;
use axum::extract::State;
use pico_agents::limits::{self, AccountLimits, Window};
use pico_protocol::{AgentUsage, AgentsUsage, PlanWindow, Spent, Time, UsageReport};
use std::path::PathBuf;

/// An agent account Pico runs on: the workers' and the lead's.
#[derive(Debug, Clone, PartialEq)]
pub struct Agent {
    /// What cards and tasks call it: `claude`, `claude-work`, `codex`.
    pub name: String,
    /// `claude` or `codex`.
    pub kind: String,
    /// Its folder (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`); `None`: the usual one.
    pub home: Option<PathBuf>,
}

/// `GET /v1/agents/usage`.
pub(crate) async fn agents_usage(State(s): Shared) -> ApiResult<AgentsUsage> {
    let now = s.clock.now();
    let day = s.store.usage_report(now - chrono::TimeDelta::hours(24), 0).await?;
    let week = s.store.usage_report(now - chrono::TimeDelta::days(7), 0).await?;
    let out = s.store.usage_limits().await?;
    let reported = limits::latest();
    let agents = s.agents.get().map(Vec::as_slice).unwrap_or_default();
    Ok(Json(AgentsUsage {
        agents: agents
            .iter()
            .map(|a| {
                // Codex's windows aren't read yet; a Claude account's are kept by its folder.
                let windows = (a.kind == "claude").then(|| reported.get(&limits::account_key(a.home.as_deref())));
                usage_of(a, windows.flatten(), &day, &week, out.iter().find(|l| l.agent == a.name).cloned(), now)
            })
            .collect(),
    }))
}

fn usage_of(
    agent: &Agent,
    windows: Option<&AccountLimits>,
    day: &UsageReport,
    week: &UsageReport,
    limit: Option<pico_protocol::UsageLimit>,
    now: Time,
) -> AgentUsage {
    let window = |w: Option<&Window>| w.map(|w| plan_window(w, now));
    AgentUsage {
        name: agent.name.clone(),
        kind: agent.kind.clone(),
        account: (agent.kind == "claude")
            .then(|| pico_core::config::claude_account_name(agent.home.as_deref()))
            .flatten(),
        five_hour: window(windows.and_then(|w| w.five_hour.as_ref())),
        seven_day: window(windows.and_then(|w| w.seven_day.as_ref())),
        seven_day_overage: window(windows.and_then(|w| w.seven_day_overage.as_ref())),
        seen_at: windows.map(|w| Time::from(w.seen_at)),
        day: spent(day, &agent.name),
        week: spent(week, &agent.name),
        limit,
    }
}

/// A window as reported; one that has reset since starts again from nothing.
fn plan_window(w: &Window, now: Time) -> PlanWindow {
    let resets_at = w.resets_at.and_then(|t| Time::from_timestamp(i64::try_from(t).ok()?, 0));
    match resets_at {
        Some(at) if at <= now => PlanWindow { used: 0.0, resets_at: None },
        _ => PlanWindow { used: w.used, resets_at },
    }
}

/// What the lead and the workers used of `agent`.
fn spent(report: &UsageReport, agent: &str) -> Spent {
    report.totals.iter().filter(|t| t.agent.as_deref() == Some(agent)).fold(Spent::default(), |mut s, t| {
        s.steps += t.steps;
        s.tokens += t.input_tokens + t.output_tokens + t.cache_read_tokens + t.cache_write_tokens;
        s.cached_tokens += t.cache_read_tokens;
        s.cost_usd += t.cost_usd;
        s
    })
}

/// Where what Claude Code last said of each plan is kept (store meta), across restarts.
const READINGS: &str = "plan_readings";

/// What Claude Code said of each plan before the restart: back, so Settings and the gear show it
/// before the next answer.
pub(crate) async fn restore_readings(store: &pico_store::Store) {
    match store.meta(READINGS).await {
        Ok(Some(json)) => match serde_json::from_str(&json) {
            Ok(saved) => limits::restore(saved),
            Err(e) => tracing::warn!(error = %e, "couldn't read the kept plan readings"),
        },
        Ok(None) => {}
        Err(e) => tracing::warn!(error = %e, "couldn't read the kept plan readings"),
    }
}

/// Keeps what Claude Code says of each plan, as it changes (every 30 seconds at most).
pub(crate) async fn keep_readings(store: pico_store::Store) {
    let mut kept = String::new();
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        let Ok(now) = serde_json::to_string(&limits::latest()) else { continue };
        if now != kept && store.set_meta(READINGS, &now).await.is_ok() {
            kept = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pico_protocol::UsageTotal;
    use std::time::{Duration, SystemTime};

    fn total(who: &str, agent: &str, steps: u64, cost: f64) -> UsageTotal {
        UsageTotal {
            who: who.into(),
            agent: Some(agent.into()),
            model: "m".into(),
            steps,
            input_tokens: 10,
            output_tokens: 5,
            cache_read_tokens: 100,
            cache_write_tokens: 1,
            reasoning_tokens: 0,
            cost_usd: cost,
            unpriced_steps: 0,
        }
    }

    #[test]
    fn an_agent_gets_its_windows_and_what_the_lead_and_workers_used() {
        let now = Time::from_timestamp(1_800_000_000, 0).unwrap();
        let report = UsageReport {
            since: now,
            totals: vec![
                total("lead", "claude", 3, 0.5),
                total("worker", "claude", 2, 1.0),
                total("worker", "codex", 9, 0.0),
            ],
            tasks: vec![],
        };
        let windows = AccountLimits {
            five_hour: Some(Window { used: 0.4, resets_at: Some(1_800_003_600) }),
            // Reset an hour ago: nothing used of the new one yet.
            seven_day: Some(Window { used: 0.9, resets_at: Some(1_799_996_400) }),
            seven_day_overage: None,
            seen_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1_799_999_000),
        };
        let agent = Agent { name: "claude".into(), kind: "claude".into(), home: None };
        let u = usage_of(&agent, Some(&windows), &report, &report, None, now);
        assert_eq!(u.five_hour, Some(PlanWindow { used: 0.4, resets_at: Time::from_timestamp(1_800_003_600, 0) }));
        assert_eq!(u.seven_day, Some(PlanWindow { used: 0.0, resets_at: None }));
        assert_eq!(u.seen_at, Time::from_timestamp(1_799_999_000, 0));
        assert_eq!(u.day, Spent { steps: 5, tokens: 232, cached_tokens: 200, cost_usd: 1.5 });
        // Nothing reported: no windows, only what Pico used.
        let codex = Agent { name: "codex".into(), kind: "codex".into(), home: None };
        let u = usage_of(&codex, None, &report, &report, None, now);
        assert_eq!((u.five_hour, u.seen_at, u.week.steps), (None, None, 9));
    }
}
