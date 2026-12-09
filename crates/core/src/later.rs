//! Later: what comes back at a time, or when something arrives. A card you put off ("remind me
//! tomorrow at 9") stays out of sight until then and comes back with a notification; work the
//! lead scheduled ("look at the deploy again in an hour", "when Anass replies, tell me what he
//! said") becomes a signal when it's due, so the lead picks it up.

use pico_protocol::{LaterItem, SlackMessage, Time};
use pico_store::Store;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const KEY: &str = "later";
/// How long a wait lasts when the lead doesn't say.
const WAIT_DAYS: i64 = 7;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Later {
    /// Cards and decisions you put off, by key (`c5`, `d12`).
    #[serde(default)]
    pub snoozed: BTreeMap<String, Snoozed>,
    #[serde(default)]
    pub scheduled: Vec<Scheduled>,
    #[serde(default)]
    pub next_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snoozed {
    pub title: String,
    pub until: Time,
}

/// Work for later: at a time, or when a Slack message like `wait` arrives (until `until`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scheduled {
    pub id: u64,
    /// What the lead should do then, self-contained.
    pub what: String,
    pub at: Option<Time>,
    pub wait: Option<Wait>,
    /// When waiting gives up (and the lead hears that nothing came).
    pub until: Option<Time>,
    pub created_at: Time,
}

/// A Slack message to wait for: from someone, in a place, saying something (all that are given).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Wait {
    /// Who it's from: their name or handle ("Anass").
    pub from: Option<String>,
    /// Where: "#on-call", or "DM".
    pub place: Option<String>,
    /// Words it contains ("deployed").
    pub contains: Option<String>,
}

impl Wait {
    fn matches(&self, m: &SlackMessage) -> bool {
        let has = |hay: &str, needle: &str| {
            hay.to_lowercase().contains(&needle.trim().trim_start_matches('@').to_lowercase())
        };
        let any = self.from.is_some() || self.place.is_some() || self.contains.is_some();
        any && self.from.as_deref().is_none_or(|f| has(&m.from, f) || has(&m.from_id, f))
            && self.place.as_deref().is_none_or(|p| m.place.eq_ignore_ascii_case(p.trim()))
            && self.contains.as_deref().is_none_or(|c| has(&m.text, c))
    }

    /// "a Slack message from Anass in #on-call saying “deployed”".
    pub fn describe(&self) -> String {
        let mut out = String::from("a Slack message");
        if let Some(f) = &self.from {
            out.push_str(&format!(" from {}", f.trim()));
        }
        if let Some(p) = &self.place {
            out.push_str(&format!(" in {}", p.trim()));
        }
        if let Some(c) = &self.contains {
            out.push_str(&format!(" saying “{}”", c.trim()));
        }
        out
    }
}

/// Work that's due now: what to do, and why now (someone's message, or that nothing came).
#[derive(Debug, Clone, PartialEq)]
pub struct Due {
    pub what: String,
    pub because: Option<String>,
}

impl Later {
    pub async fn load(store: &Store) -> pico_store::Result<Later> {
        Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub async fn save(&self, store: &Store) -> pico_store::Result<()> {
        store.set_meta(KEY, &serde_json::to_string(self).unwrap_or_else(|_| "{}".into())).await
    }

    /// Whether `key` (`c5`, `d12`) is out of sight for now.
    pub fn hides(&self, key: &str) -> bool {
        self.snoozed.contains_key(key)
    }

    /// For the brief: soonest first, waits last.
    pub fn items(&self) -> Vec<LaterItem> {
        let mut out: Vec<LaterItem> = self
            .snoozed
            .iter()
            .map(|(k, s)| LaterItem { key: k.clone(), title: s.title.clone(), at: Some(s.until), waiting_for: None })
            .chain(self.scheduled.iter().map(|s| LaterItem {
                key: format!("s{}", s.id),
                title: s.what.lines().next().unwrap_or_default().to_string(),
                at: s.at,
                waiting_for: s.wait.as_ref().map(Wait::describe),
            }))
            .collect();
        out.sort_by_key(|i| (i.at.is_none(), i.at));
        out
    }

    /// Put `key` out of sight until `until`.
    pub fn snooze(&mut self, key: &str, title: &str, until: Time) {
        self.snoozed.insert(key.to_string(), Snoozed { title: title.to_string(), until });
    }

    /// Schedule `what` for `at`, or for when a message like `wait` arrives (until `until`, a
    /// week by default). Its id.
    pub fn schedule(
        &mut self,
        now: Time,
        what: &str,
        at: Option<Time>,
        wait: Option<Wait>,
        until: Option<Time>,
    ) -> u64 {
        self.next_id += 1;
        let until = wait.as_ref().map(|_| until.unwrap_or(now + chrono::TimeDelta::days(WAIT_DAYS)));
        self.scheduled.push(Scheduled {
            id: self.next_id,
            what: what.trim().to_string(),
            at,
            wait,
            until,
            created_at: now,
        });
        self.next_id
    }

    /// Take `key` off the list: a card comes back now, scheduled work won't happen. Whether it
    /// was there.
    pub fn cancel(&mut self, key: &str) -> bool {
        if self.snoozed.remove(key).is_some() {
            return true;
        }
        let before = self.scheduled.len();
        self.scheduled.retain(|s| format!("s{}", s.id) != key);
        self.scheduled.len() != before
    }

    /// What's due at `now`, taken off the list: cards to bring back (key, title), and work.
    pub fn due(&mut self, now: Time) -> (Vec<(String, String)>, Vec<Due>) {
        let back: Vec<(String, String)> =
            self.snoozed.iter().filter(|(_, s)| s.until <= now).map(|(k, s)| (k.clone(), s.title.clone())).collect();
        for (k, _) in &back {
            self.snoozed.remove(k);
        }
        let mut work = vec![];
        self.scheduled.retain(|s| {
            if s.wait.is_none() && s.at.is_some_and(|at| at <= now) {
                work.push(Due { what: s.what.clone(), because: None });
                return false;
            }
            if let (Some(wait), Some(until)) = (&s.wait, s.until)
                && until <= now
            {
                work.push(Due {
                    what: s.what.clone(),
                    because: Some(format!("Nothing came: you waited for {} until now.", wait.describe())),
                });
                return false;
            }
            true
        });
        (back, work)
    }

    /// The waits `m` ends, taken off the list.
    pub fn arrived(&mut self, m: &SlackMessage) -> Vec<Due> {
        let mut work = vec![];
        self.scheduled.retain(|s| match &s.wait {
            Some(wait) if wait.matches(m) => {
                work.push(Due {
                    what: s.what.clone(),
                    because: Some(format!("{} wrote in {}: {}", m.from, m.place, m.text)),
                });
                false
            }
            _ => true,
        });
        work
    }
}

/// For the lead: what's scheduled, so it doesn't schedule it twice. None when nothing is.
pub fn for_prompt(later: &Later, zone: &crate::zone::Zone) -> Option<String> {
    if later.scheduled.is_empty() {
        return None;
    }
    let mut out = String::from("SCHEDULED (work you set up for later; cancel_scheduled takes one off)\n");
    for s in &later.scheduled {
        let when = match (&s.at, &s.wait) {
            (_, Some(w)) => format!("when {} arrives", w.describe()),
            (Some(at), None) => format!("at {}", zone.time(*at)),
            (None, None) => "now".into(),
        };
        out.push_str(&format!("s{} {when}: {}\n", s.id, s.what.lines().next().unwrap_or_default()));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

    fn t0() -> Time {
        "2026-12-03T09:00:00Z".parse().unwrap()
    }

    #[test]
    fn put_off_cards_come_back_and_scheduled_work_comes_due() {
        let mut l = Later::default();
        l.snooze("c5", "Adil: flowrate issue", t0() + TimeDelta::hours(1));
        let at = l.schedule(t0(), "Check the deploy went out", Some(t0() + TimeDelta::minutes(30)), None, None);
        let wait = Wait { from: Some("Anass".into()), place: Some("#on-call".into()), contains: None };
        l.schedule(t0(), "Tell me what Anass said", None, Some(wait), None);
        assert!(l.hides("c5") && !l.hides("c6"));
        let items = l.items();
        assert_eq!(items.iter().map(|i| i.key.as_str()).collect::<Vec<_>>(), ["s1", "c5", "s2"]);
        assert_eq!(items[2].waiting_for.as_deref(), Some("a Slack message from Anass in #on-call"));

        assert_eq!(l.due(t0() + TimeDelta::minutes(10)), (vec![], vec![]));
        let (back, work) = l.due(t0() + TimeDelta::minutes(31));
        assert!(back.is_empty());
        assert_eq!(work, [Due { what: "Check the deploy went out".into(), because: None }]);
        assert!(!l.cancel(&format!("s{at}")), "done already");
        let (back, _) = l.due(t0() + TimeDelta::hours(2));
        assert_eq!(back, [("c5".to_string(), "Adil: flowrate issue".to_string())]);

        // Someone else in #on-call doesn't end the wait; Anass does.
        let msg = |from: &str, place: &str| SlackMessage {
            team: "Acme".into(),
            channel: "C1".into(),
            place: place.into(),
            from: from.into(),
            from_id: "U1".into(),
            text: "promoted it".into(),
            ts: "1.1".into(),
            thread_ts: None,
            why: pico_protocol::SlackWhy::Channel,
            group: None,
            url: None,
            earlier: vec![],
            files: vec![],
            people: vec![],
        };
        assert!(l.arrived(&msg("Bob", "#on-call")).is_empty());
        assert!(l.arrived(&msg("Anass Belfatmi", "#general")).is_empty());
        let due = l.arrived(&msg("Anass Belfatmi", "#on-call"));
        assert_eq!(due[0].because.as_deref(), Some("Anass Belfatmi wrote in #on-call: promoted it"));
        assert!(l.scheduled.is_empty());

        // A wait runs out after a week, and the lead hears nothing came.
        l.schedule(t0(), "Chase Anass", None, Some(Wait { from: Some("Anass".into()), ..Wait::default() }), None);
        assert!(l.due(t0() + TimeDelta::days(6)).1.is_empty());
        let (_, work) = l.due(t0() + TimeDelta::days(7));
        assert!(work[0].because.as_deref().unwrap().starts_with("Nothing came"), "{work:?}");
        assert!(!l.cancel("c9") && l.scheduled.is_empty());
    }
}
