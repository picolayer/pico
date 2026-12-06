//! Reminders: what still waits on you is notified again until it's handled. An active incident
//! or another P0 every `remind_p0_minutes`, a P1 (a person waiting on your reply, a decision
//! blocking work) every `remind_p1_minutes`. P2 and P3 only ever show in the brief. What you said
//! you're on ("I'm on it", [`crate::ack`]) isn't brought up again: on a phone that rings for it,
//! each reminder rings again until then.

use super::{Core, Result};
use chrono::TimeDelta;
use pico_protocol::{Card, CardTone, Decision, Priority, Time};
use std::collections::BTreeMap;

/// When each waiting thing was last brought up, kept across restarts (so a restart doesn't
/// remind about everything at once).
const KEY: &str = "reminded";

/// Something that waits on you.
struct Waiting {
    key: String,
    priority: Priority,
    since: Time,
    title: String,
    what: &'static str,
}

/// Whether card `c` waits on you: a reply you haven't sent, or a problem that's still critical.
fn waits(c: &Card) -> bool {
    let unsent = c.reply.as_ref().is_some_and(|r| r.sent_at.is_none());
    unsent || (c.tone == CardTone::Alert && (c.keep || c.priority == Priority::P0))
}

fn ago(since: Time, now: Time) -> String {
    let m = (now - since).num_minutes().max(1);
    if m < 120 { format!("{m} min") } else { format!("{} h", m / 60) }
}

impl Core {
    fn remind_every(&self, p: Priority) -> Option<TimeDelta> {
        let minutes = match p {
            Priority::P0 => self.cfg.remind_p0_minutes,
            Priority::P1 => self.cfg.remind_p1_minutes,
            Priority::P2 | Priority::P3 => 0,
        };
        (minutes > 0).then(|| TimeDelta::minutes(minutes.into()))
    }

    /// Bring up again what has waited on you past its interval since it came up (or was last
    /// brought up).
    pub(super) async fn remind(&mut self, now: Time) -> Result<()> {
        let decisions: Vec<Decision> = self.store.open_decisions().await?;
        let cards: Vec<Card> = self.store.open_cards().await?;
        let mut waiting: Vec<Waiting> = decisions
            .iter()
            .map(|d| Waiting {
                key: format!("d{}", d.id.get()),
                priority: d.priority,
                since: d.created_at,
                title: d.question.lines().next().unwrap_or_default().to_string(),
                what: "decide",
            })
            .collect();
        waiting.extend(cards.iter().filter(|c| waits(c)).map(|c| Waiting {
            key: format!("c{}", c.id.get()),
            priority: c.priority,
            since: c.created_at,
            title: c.title.clone(),
            what: if c.reply.is_some() { "reply" } else { "look" },
        }));

        // What you're on is let be; once it's closed (done, answered), that's forgotten.
        let mut acked = crate::ack::Acknowledged::load(&self.store).await?;
        let open = |k: &str| {
            decisions.iter().any(|d| format!("d{}", d.id.get()) == k)
                || cards.iter().any(|c| format!("c{}", c.id.get()) == k)
        };
        if acked.keep_only(open) {
            acked.save(&self.store).await?;
        }
        // What you put off isn't brought up until it comes back.
        let later = crate::later::Later::load(&self.store).await?;
        waiting.retain(|w| !later.hides(&w.key) && !acked.has(&w.key));
        let mut reminded: BTreeMap<String, Time> =
            self.store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        let before = reminded.clone();
        // Handled ones are forgotten.
        reminded.retain(|k, _| waiting.iter().any(|w| &w.key == k));
        for w in &waiting {
            let Some(every) = self.remind_every(w.priority) else { continue };
            let last = reminded.get(&w.key).copied().unwrap_or(w.since);
            if now - last < every {
                continue;
            }
            reminded.insert(w.key.clone(), now);
            let title = match (w.priority, w.what) {
                (Priority::P0, "look") => format!("Still open: {}", w.title),
                (_, "reply") => format!("Still waiting for your reply: {}", w.title),
                _ => format!("Still waiting on you: {}", w.title),
            };
            let body = format!("{} ago · open pico to {}", ago(w.since, now), w.what);
            self.notify_about(w.priority, Some(w.key.clone()), title, body);
        }
        if reminded != before {
            self.store.set_meta(KEY, &serde_json::to_string(&reminded).unwrap_or_else(|_| "{}".into())).await?;
        }
        Ok(())
    }

    /// What was for later and is due: cards you put off come back (with a notification, which
    /// counts as their reminder), and scheduled work goes to the lead.
    pub(super) async fn later(&mut self, now: Time) -> Result<()> {
        let mut later = crate::later::Later::load(&self.store).await?;
        let (back, work) = later.due(now);
        if back.is_empty() && work.is_empty() {
            return Ok(());
        }
        later.save(&self.store).await?;
        if !back.is_empty() {
            let mut reminded: BTreeMap<String, Time> =
                self.store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
            for (key, title) in back {
                reminded.insert(key.clone(), now);
                self.notify_about(
                    Priority::P1,
                    Some(key),
                    format!("Back: {title}"),
                    "You asked to see it again now".into(),
                );
            }
            self.store.set_meta(KEY, &serde_json::to_string(&reminded).unwrap_or_else(|_| "{}".into())).await?;
        }
        for d in work {
            crate::intake::scheduled(&self.store, now, &d.what, d.because.as_deref()).await?;
        }
        Ok(())
    }
}
