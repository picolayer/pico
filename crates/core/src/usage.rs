//! Running out of usage: when an agent's limit resets, and when to try it again.

use chrono::{Datelike, Local, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use monism_protocol::{Time, UsageLimit};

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

/// When to next try whether `limit` is over: at its reset, and never sooner than [`RETRY`] after
/// the last try.
pub fn next_try(limit: &UsageLimit) -> Time {
    let after_last = limit.tried_at.map(|t| t + RETRY);
    match limit.resets_at {
        Some(r) => after_last.map_or(r, |t| t.max(r)),
        None => after_last.unwrap_or(limit.since + RETRY),
    }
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
    fn tries_wait_for_the_reset_and_space_out() {
        let since = local(0, 22);
        let mut l = UsageLimit {
            agent: "claude".into(),
            resets_at: Some(local(2, 10)),
            since,
            message: String::new(),
            queued: vec![],
            tried_at: None,
        };
        assert_eq!(next_try(&l), local(2, 10));
        l.tried_at = Some(local(2, 10));
        assert_eq!(next_try(&l), local(2, 25), "still out at the reset: again in 15 min");
        l.resets_at = None;
        l.tried_at = None;
        assert_eq!(next_try(&l), local(0, 37), "no reset time: every 15 min");
    }
}
