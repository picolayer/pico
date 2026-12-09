//! Running out of usage: when an agent's limit resets, and when to try it again.

use chrono::{Datelike, Local, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use pico_agents::limits::{AccountLimits, Window, account_key};
use pico_protocol::{Time, UsageLimit};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// How long to wait between tries when the agent didn't say when its limit resets (or a try
/// found it still out).
pub const RETRY: TimeDelta = TimeDelta::minutes(15);

/// The reset time in a message like "You've hit your 5-hour limit · resets 2:10am
/// (America/New_York)" or "resets Dec 7, 5pm": the next such time after `since`, read in this
/// machine's time zone (the one Claude Code reports in).
pub fn reset_time(message: &str, since: Time) -> Option<Time> {
    let lower = message.to_lowercase();
    let at = lower.find("resets ")? + "resets ".len();
    let when = lower[at..].split(['(', '\n']).next()?.trim().trim_end_matches(['.', ')']).replace(" at ", ", ");
    let (date, time) = match when.rsplit_once(", ") {
        Some((d, t)) => (Some(d.trim().to_string()), t.trim().to_string()),
        None => (None, when.clone()),
    };
    // "5pm" has no minutes, which chrono needs.
    let time = time.replace(' ', "");
    let time = match time.find(|c: char| c.is_ascii_alphabetic()) {
        Some(i) if !time.contains(':') => format!("{}:00{}", &time[..i], &time[i..]),
        _ => time,
    };
    let time = ["%I:%M%p", "%H:%M"].iter().find_map(|f| NaiveTime::parse_from_str(&time, f).ok())?;
    let since_local = since.with_timezone(&Local);
    let day = match date {
        Some(d) => {
            let year = since_local.year();
            let parse = |y: i32| NaiveDate::parse_from_str(&format!("{d} {y}"), "%b %d %Y").ok();
            let day = parse(year)?;
            if day < since_local.date_naive() { parse(year + 1)? } else { day }
        }
        None => since_local.date_naive(),
    };
    let mut at = Local.from_local_datetime(&day.and_time(time)).earliest()?.to_utc();
    while at <= since {
        at += TimeDelta::days(1);
    }
    Some(at)
}

/// Why `limit` no longer holds, if it doesn't. `homes` are the Claude folders behind its agent
/// (the lead's accounts, or a Claude agent's own; none for other agents), `ids` the accounts
/// signed in to them now, `latest` what Claude Code last said of each folder's plan. It's over
/// when a folder is signed in to an account that wasn't the one out (you signed in to another),
/// or when Claude Code said, after it ran out, that one of them has usage (every window under its
/// limit). The lead falls back across its accounts, so one with usage is enough.
pub fn stale(
    limit: &UsageLimit,
    homes: &[Option<PathBuf>],
    ids: &[String],
    latest: &BTreeMap<String, AccountLimits>,
    now: Time,
) -> Option<String> {
    if homes.is_empty() {
        return None;
    }
    if !limit.accounts.is_empty() && ids.iter().any(|id| !limit.accounts.contains(id)) {
        return Some("signed in to another Claude account".into());
    }
    let has_usage = |a: &AccountLimits| {
        let open = |w: &Window| {
            w.used < 1.0 || w.resets_at.is_some_and(|r| i64::try_from(r).is_ok_and(|r| r <= now.timestamp()))
        };
        let windows = [a.five_hour.as_ref(), a.seven_day.as_ref()];
        windows.iter().any(Option::is_some) && windows.iter().flatten().all(|w| open(w))
    };
    let said = homes.iter().filter_map(|h| latest.get(&account_key(h.as_deref())));
    said.into_iter()
        .any(|a| Time::from(a.seen_at) > limit.since && has_usage(a))
        .then(|| "Claude Code says it has usage".into())
}

/// When to next try whether `limit` is over: at its reset, and never sooner than [`RETRY`] after
/// the last try.
pub fn next_try(limit: &UsageLimit) -> Time {
    let after_last = limit.tried_at.map(|t| t + RETRY);
    match limit.resets_at {
        Some(r) => after_last.map_or(r, |t| t.max(r)),
        None => after_last.unwrap_or(limit.since + RETRY),
    }
}

/// Whether `limit` still holds at `now`: until its next try, unless something says it's over
/// early (`stale`, see [`stale`]). Never within [`RETRY`] of the last try, whatever says so: a
/// try that fails at once (every account still out) would otherwise go again and again.
pub fn holds(limit: &UsageLimit, now: Time, stale: bool) -> bool {
    let just_tried = now < limit.tried_at.unwrap_or(limit.since) + RETRY;
    just_tried || (now < next_try(limit) && !stale)
}

/// Whether work that waited for usage resumes on its own when usage is back (Settings → Agents).
/// Off, it waits for you: its card says usage is back and offers to resume it.
pub const AUTO_RESUME: &str = "auto_resume";

/// As you set it; on until you turn it off.
pub async fn auto_resume(store: &pico_store::Store) -> pico_store::Result<bool> {
    Ok(store.meta(AUTO_RESUME).await?.as_deref() != Some("off"))
}

pub async fn save_auto_resume(store: &pico_store::Store, on: bool) -> pico_store::Result<()> {
    store.set_meta(AUTO_RESUME, if on { "on" } else { "off" }).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    fn local(h: u32, m: u32) -> Time {
        Local.with_ymd_and_hms(2026, 12, 3, h, m, 0).earliest().unwrap().to_utc()
    }

    #[test]
    fn the_reset_time_is_the_next_one_after_running_out() {
        let msg = "You've hit your 5-hour limit · resets 2:10am (America/New_York)";
        let at = reset_time(msg, local(0, 22)).unwrap().with_timezone(&Local);
        assert_eq!((at.day(), at.hour(), at.minute()), (3, 2, 10));
        let at = reset_time(msg, local(23, 0)).unwrap().with_timezone(&Local);
        assert_eq!((at.day(), at.hour(), at.minute()), (4, 2, 10), "tomorrow when today's has passed");
        let at = reset_time("You've hit your weekly limit · resets Dec 7, 5pm", local(9, 0)).unwrap();
        let at = at.with_timezone(&Local);
        assert_eq!((at.month(), at.day(), at.hour()), (12, 7, 17));
        assert_eq!(reset_time("You've hit your usage limit", local(9, 0)), None);
    }

    #[test]
    fn a_limit_said_to_be_over_early_still_waits_a_while_after_each_try() {
        let since = local(4, 0);
        let mut limit = UsageLimit {
            agent: "lead".into(),
            resets_at: Some(local(5, 0)),
            since,
            message: "every Claude account is out of usage".into(),
            queued: vec![],
            tried_at: None,
            accounts: vec![],
        };
        assert!(holds(&limit, since, false));
        assert!(holds(&limit, local(4, 1), true), "just ran out: Claude Code saying it has usage waits");
        assert!(!holds(&limit, local(4, 15), true), "a while later it's tried");
        limit.tried_at = Some(local(4, 15));
        assert!(holds(&limit, local(4, 16), true), "and not again right after a try that failed");
        assert!(!holds(&limit, local(5, 0), false), "over at its reset");
    }

    fn window(used: f64) -> Option<Window> {
        Some(Window { used, resets_at: None })
    }

    fn said(five_hour: f64, seven_day: f64, at: Time) -> AccountLimits {
        AccountLimits {
            five_hour: window(five_hour),
            seven_day: window(seven_day),
            seven_day_overage: None,
            seen_at: at.into(),
        }
    }

    #[test]
    fn a_limit_is_over_when_you_sign_in_to_another_account_or_claude_code_says_theres_usage() {
        let since = local(0, 22);
        let limit = UsageLimit {
            agent: "claude".into(),
            resets_at: Some(since + TimeDelta::days(3)),
            since,
            message: "You've hit your weekly limit".into(),
            queued: vec![],
            tried_at: None,
            accounts: vec!["old-account".into()],
        };
        let homes = [None];
        let none = BTreeMap::new();
        let now = since + TimeDelta::hours(1);
        let ids = |id: &str| vec![id.to_string()];

        assert_eq!(stale(&limit, &homes, &ids("old-account"), &none, now), None, "same account, nothing said");
        assert_eq!(
            stale(&limit, &homes, &ids("new-account"), &none, now).as_deref(),
            Some("signed in to another Claude account")
        );
        assert_eq!(stale(&limit, &[], &ids("new-account"), &none, now), None, "not a Claude agent");

        // What Claude Code said of the folder: after it ran out, with room in every window.
        let latest = |a: AccountLimits| BTreeMap::from([(account_key(None), a)]);
        let after = since + TimeDelta::minutes(30);
        let fine = latest(said(0.27, 0.06, after));
        assert_eq!(
            stale(&limit, &homes, &ids("old-account"), &fine, now).as_deref(),
            Some("Claude Code says it has usage")
        );
        let full = latest(said(0.02, 1.0, after));
        assert_eq!(stale(&limit, &homes, &ids("old-account"), &full, now), None, "the week is still used up");
        let before = latest(said(0.27, 0.06, since - TimeDelta::minutes(5)));
        assert_eq!(stale(&limit, &homes, &ids("old-account"), &before, now), None, "said before it ran out");

        // Limits kept before accounts were noted: only what Claude Code says counts.
        let unnoted = UsageLimit { accounts: vec![], ..limit };
        assert_eq!(stale(&unnoted, &homes, &ids("new-account"), &none, now), None);
        assert!(stale(&unnoted, &homes, &ids("new-account"), &fine, now).is_some());
    }

    #[test]
    fn tries_wait_for_the_reset_and_space_out() {
        let since = local(0, 22);
        let mut l = UsageLimit {
            agent: "claude".into(),
            resets_at: Some(local(2, 10)),
            since,
            message: String::new(),
            queued: vec![],
            tried_at: None,
            accounts: vec![],
        };
        assert_eq!(next_try(&l), local(2, 10));
        l.tried_at = Some(local(2, 10));
        assert_eq!(next_try(&l), local(2, 25), "still out at the reset: again in 15 min");
        l.resets_at = None;
        l.tried_at = None;
        assert_eq!(next_try(&l), local(0, 37), "no reset time: every 15 min");
    }
}
