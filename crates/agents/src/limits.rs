//! How much of each Claude account's plan is used: its 5-hour and weekly windows, as Claude Code
//! last reported them (it sends them with responses, from the API's rate-limit headers). Kept per
//! account (its Claude Code folder), for Settings and the gear to show; the lead's runs and the
//! workers' both report here. The daemon keeps them across restarts ([`restore`]).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::SystemTime;

/// One window of an account's plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Window {
    /// How much of it is used: 0.0 to 1.0 (past 1.0 when usage runs past the cap).
    pub used: f64,
    /// When it resets (Unix seconds), if Claude Code said.
    pub resets_at: Option<u64>,
}

/// An account's plan windows, as last seen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountLimits {
    pub five_hour: Option<Window>,
    pub seven_day: Option<Window>,
    /// The weekly window of models billed past the plan (on accounts that have one).
    pub seven_day_overage: Option<Window>,
    pub seen_at: SystemTime,
}

/// What an account is kept under: its Claude Code folder, or `default` for your usual login.
pub fn account_key(dir: Option<&Path>) -> String {
    dir.map_or_else(|| "default".to_string(), |d| d.display().to_string())
}

static LATEST: LazyLock<Mutex<BTreeMap<String, AccountLimits>>> = LazyLock::new(Mutex::default);

/// What a `rate_limit_event` (as JSON) says about `account`'s windows; kept when it says any.
pub fn observe(account: &str, event: &Value) {
    let Some(info) = event.get("rate_limit_info") else { return };
    let window = |w: &Value| {
        Some(Window { used: w.get("utilization")?.as_f64()?, resets_at: w.get("resetsAt").and_then(Value::as_u64) })
    };
    let unified = info.get("unifiedWindows");
    let at = |key: &str| unified.and_then(|u| u.get(key)).and_then(window);
    let (mut five_hour, mut seven_day, seven_day_overage) =
        (at("five_hour"), at("seven_day"), at("seven_day_overage_included"));
    // Older Claude Code: only the window that's limiting now.
    if five_hour.is_none() && seven_day.is_none() {
        let now = window(info);
        match info.get("rateLimitType").and_then(Value::as_str) {
            Some("five_hour") => five_hour = now,
            Some("seven_day") => seven_day = now,
            _ => {}
        }
    }
    if five_hour.is_none() && seven_day.is_none() && seven_day_overage.is_none() {
        return;
    }
    let limits = AccountLimits { five_hour, seven_day, seven_day_overage, seen_at: SystemTime::now() };
    LATEST.lock().unwrap_or_else(PoisonError::into_inner).insert(account.to_string(), limits);
}

/// Each account's windows, as last seen, by account (its Claude Code folder, or `default`).
pub fn latest() -> BTreeMap<String, AccountLimits> {
    LATEST.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// What was seen before a restart: kept for each account unless it has been seen since.
pub fn restore(saved: BTreeMap<String, AccountLimits>) {
    let mut latest = LATEST.lock().unwrap_or_else(PoisonError::into_inner);
    for (account, limits) in saved {
        let newer = latest.get(&account).is_some_and(|now| now.seen_at >= limits.seen_at);
        if !newer {
            latest.insert(account, limits);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_are_kept_per_account_from_what_claude_code_reports() {
        observe(
            "test-a",
            &serde_json::json!({"type": "rate_limit_event", "rate_limit_info": {
                "status": "allowed", "unifiedWindows": {
                    "five_hour": {"utilization": 0.42, "resetsAt": 1796430000},
                    "seven_day": {"utilization": 0.18, "resetsAt": 1796900000}
                }
            }}),
        );
        observe(
            "test-b",
            &serde_json::json!({"rate_limit_info": {"status": "allowed_warning", "rateLimitType": "seven_day", "utilization": 0.9}}),
        );
        observe("test-c", &serde_json::json!({"rate_limit_info": {"status": "allowed"}}));
        let all = latest();
        let a = &all["test-a"];
        assert_eq!(a.five_hour, Some(Window { used: 0.42, resets_at: Some(1_796_430_000) }));
        assert_eq!(a.seven_day.as_ref().map(|w| w.used), Some(0.18));
        assert_eq!(all["test-b"].seven_day, Some(Window { used: 0.9, resets_at: None }), "only the limiting one");
        assert!(!all.contains_key("test-c"), "nothing to keep");
    }

    #[test]
    fn what_was_seen_comes_back_after_a_restart_unless_newer_was_seen_since() {
        observe(
            "test-restore-new",
            &serde_json::json!({"rate_limit_info": {"unifiedWindows": {"five_hour": {"utilization": 0.5}}}}),
        );
        let saved: BTreeMap<String, AccountLimits> = serde_json::from_str(
            &serde_json::to_string(&BTreeMap::from([
                (
                    "test-restore-old".to_string(),
                    AccountLimits {
                        five_hour: Some(Window { used: 0.27, resets_at: Some(1_796_430_000) }),
                        seven_day: None,
                        seven_day_overage: None,
                        seen_at: SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_796_000_000),
                    },
                ),
                (
                    "test-restore-new".to_string(),
                    AccountLimits {
                        five_hour: Some(Window { used: 0.9, resets_at: None }),
                        seven_day: None,
                        seven_day_overage: None,
                        seen_at: SystemTime::UNIX_EPOCH,
                    },
                ),
            ]))
            .unwrap(),
        )
        .unwrap();
        restore(saved);
        let now = latest();
        assert_eq!(now["test-restore-old"].five_hour.as_ref().map(|w| w.used), Some(0.27));
        assert_eq!(now["test-restore-new"].five_hour.as_ref().map(|w| w.used), Some(0.5), "seen since: kept");
    }
}
