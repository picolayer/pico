//! Pico in the iPhone's Dynamic Island, moved from the Mac (`docs/design/mascot.md`).
//!
//! The phone shows Pico in a Live Activity while work runs or something needs you. While the app
//! is open it moves it itself; the rest of the time it's this. When the brief changes, the island
//! it calls for goes to each phone with the island on, through Apple's push service (the same push
//! key as notifications): with no activity running there, the Mac starts one (push-to-start);
//! with nothing to show, it ends it. What it shows is the phone's `IslandState.from`
//! (`phone/Pico/Model/Island.swift`) and the menu bar's `trayPose`, kept the same.

use crate::AppState;
use crate::links::IslandTarget;
use crate::push::Outcome;
use chrono::Duration;
use pico_protocol::{Brief, CardTone, Priority, TaskStatus, Time};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

/// How long Pico shows work just finished.
pub const DONE_FOR: Duration = Duration::minutes(10);
/// A start that hasn't come back with its activity's token yet isn't tried again for this long.
const STARTING_FOR: Duration = Duration::minutes(2);
/// How long the phone trusts what the Mac last sent: past it (the Mac stopped, slept or lost its
/// network), the activity is stale and Pico sleeps there, "Mac disconnected" (the phone's
/// `ContentState.shown(stale:)`).
pub const ALIVE_FOR: Duration = Duration::minutes(15);
/// What it shows is sent again, unchanged, this often, so it doesn't go stale while the Mac's here.
const REFRESH: Duration = Duration::minutes(10);
/// What the island says when the Mac's Pico stops.
pub const DISCONNECTED: &str = "Mac disconnected";
/// The brief is looked at again at least this often, without changes (work done expiring).
const LOOK_AGAIN: std::time::Duration = std::time::Duration::from_secs(60);

/// What the island shows: Pico's pose and a count of what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Island {
    /// `needs`, `blocked`, `working` or `done` (the phone's `PicoPose`).
    pub pose: &'static str,
    /// What the count is of: "need you", "blocked", "running", "thinking", "done".
    pub label: &'static str,
    pub count: usize,
    /// When it changes on its own (work done stops showing).
    pub until: Option<Time>,
    /// What needs you most, for its colour (the Mac island's points): `urgent`, `decision` or
    /// `card`. Only when the pose is `needs`.
    pub ahead: Option<&'static str>,
}

impl Island {
    /// The line it shows: "3 running", "thinking".
    pub fn line(&self) -> String {
        if self.count > 0 { format!("{} {}", self.count, self.label) } else { self.label.to_string() }
    }
}

/// The most pressing first: what needs you, what's blocked, work going on (a worker at it, or the
/// lead thinking about what you said), and work just finished. Nothing while idle.
pub fn from(brief: &Brief, now: Time) -> Option<Island> {
    let island = |pose, label, count| Some(Island { pose, label, count, until: None, ahead: None });
    // Good news (work finished) is worth knowing, but doesn't need you.
    let cards = brief.cards.iter().filter(|c| c.tone != CardTone::Done);
    let needs = brief.needs_you.len() + cards.clone().count();
    if needs > 0 {
        let urgent = brief.needs_you.iter().any(|d| d.priority == Priority::P0)
            || cards.clone().any(|c| c.priority == Priority::P0 || (c.tone == CardTone::Alert && !c.keep));
        let ahead = if urgent {
            "urgent"
        } else if !brief.needs_you.is_empty() {
            "decision"
        } else {
            "card"
        };
        // Only what you haven't opened (on any device) lights up; what you've seen still counts.
        let unseen = brief.needs_you.iter().any(|d| !brief.opened.contains(&format!("d{}", d.decision_id.get())))
            || cards.clone().any(|c| !brief.opened.contains(&format!("c{}", c.id.get())));
        let label = if needs == 1 { "needs you" } else { "need you" };
        return Some(Island { pose: "needs", label, count: needs, until: None, ahead: unseen.then_some(ahead) });
    }
    if !brief.blocked.is_empty() {
        return island("blocked", "blocked", brief.blocked.len());
    }
    let running =
        brief.in_progress.iter().filter(|t| matches!(t.status, TaskStatus::Running | TaskStatus::Starting)).count();
    if running > 0 {
        return island("working", "running", running);
    }
    if !brief.pending.is_empty() {
        return island("working", "thinking", 0);
    }
    let recent: Vec<Time> = brief.done.iter().map(|t| t.last_activity_at).filter(|at| now - *at < DONE_FOR).collect();
    let last = recent.iter().max()?;
    Some(Island { pose: "done", label: "done", count: recent.len(), until: Some(*last + DONE_FOR), ahead: None })
}

/// What a push does to the activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Starts one (push-to-start), and asks for its own token to move it with.
    Start,
    Update,
    /// Ends it and takes it away now.
    End,
}

/// The push for `event`: the activity's state as the phone's `PicoActivityAttributes.ContentState`
/// decodes it (its field names; `spin` turns the working arc a step).
pub fn payload(event: Event, island: &Island, colour: u32, spin: f64, now: Time) -> Value {
    let mut aps = json!({
        "timestamp": now.timestamp(),
        "event": match event { Event::Start => "start", Event::Update => "update", Event::End => "end" },
        "content-state": {
            "pose": island.pose,
            "label": island.label,
            "count": island.count,
            "spin": spin,
            "colour": colour,
        },
    });
    aps["stale-date"] = json!((now + ALIVE_FOR).timestamp());
    if let Some(ahead) = island.ahead {
        aps["content-state"]["ahead"] = json!(ahead);
    }
    match event {
        Event::Start => {
            aps["attributes-type"] = json!("PicoActivityAttributes");
            aps["attributes"] = json!({});
            aps["input-push-token"] = json!(1);
            // Apple wants an alert with a start: it shows the island opened, silently.
            aps["alert"] = json!({ "title": "Pico", "body": island.line() });
        }
        Event::Update => {}
        Event::End => aps["dismissal-date"] = json!(now.timestamp()),
    }
    json!({ "aps": aps })
}

/// What the Mac last did to one phone's island.
#[derive(Debug, Default, Clone)]
struct Sent {
    /// What it shows, the activity token it went to, and the colour it was in.
    shown: Option<(Island, String, u32)>,
    /// When it last started one, still waiting for its token.
    started: Option<Time>,
    /// When it last sent what it shows.
    at: Option<Time>,
}

/// What to send a phone now, if anything: `(event, token, urgent)`.
fn next(island: Option<&Island>, target: &IslandTarget, sent: &Sent, now: Time) -> Option<(Event, String, bool)> {
    // The same island, to the same activity, in the same colour (a new accent goes at once).
    // Sent a while ago, it's sent again before the phone takes the Mac for gone.
    let same = |token: &str| {
        sent.shown
            .as_ref()
            .is_some_and(|(shown, to, colour)| to == token && Some(shown) == island && *colour == target.colour)
            && sent.at.is_some_and(|at| now - at < REFRESH)
    };
    match (island, &target.activity, &target.start) {
        (Some(i), Some(token), _) if !same(token) => {
            // Something newly needing you breaks through; the rest moves quietly.
            let was = sent.shown.as_ref().map(|(s, _, _)| s.pose);
            Some((Event::Update, token.clone(), i.pose == "needs" && was != Some("needs")))
        }
        (Some(_), None, Some(start)) if sent.started.is_none_or(|at| now - at > STARTING_FOR) => {
            Some((Event::Start, start.clone(), true))
        }
        (None, Some(token), _) => Some((Event::End, token.clone(), false)),
        _ => None,
    }
}

/// Moves the island on every phone that has it on, as the brief changes (see the module doc).
pub async fn run(state: Arc<AppState>) {
    let mut changed = state.changed.subscribe();
    let mut sent: HashMap<String, Sent> = HashMap::new();
    let mut spin = 0.0;
    loop {
        let _ = tokio::time::timeout(LOOK_AGAIN, changed.changed()).await;
        if *state.closing.borrow() {
            return;
        }
        // Let a burst of changes settle.
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        changed.mark_unchanged();
        let targets = state.links.island_targets();
        let Some(apns) = state.push.get() else { continue };
        if targets.is_empty() {
            sent.clear();
            continue;
        }
        let brief = match pico_core::brief::build(&state.store).await {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(error = %e, "couldn't read the brief for the island");
                continue;
            }
        };
        let now = state.clock.now();
        let island = from(&brief, now);
        sent.retain(|phone, _| targets.iter().any(|(p, _)| p == phone));
        for (phone, target) in targets {
            let was = sent.entry(phone.clone()).or_default();
            let Some((event, token, urgent)) = next(island.as_ref(), &target, was, now) else { continue };
            let shown = match (&island, &was.shown) {
                (Some(i), _) => i.clone(),
                // Ending: the last it showed, or Pico idle.
                (None, Some((s, _, _))) => s.clone(),
                (None, None) => Island { pose: "idle", label: "", count: 0, until: None, ahead: None },
            };
            if shown.pose == "working" {
                spin = (spin + 45.0) % 360.0;
            }
            let body = payload(event, &shown, target.colour, spin, now);
            let outcome = apns.send_island(&target, &token, &body, urgent).await;
            match (&outcome, event) {
                (Outcome::Sent, Event::Start) => was.started = Some(now),
                (Outcome::Sent, Event::Update) => {
                    was.shown = Some((shown.clone(), token.clone(), target.colour));
                    was.at = Some(now);
                }
                (Outcome::Sent, Event::End) => {
                    *was = Sent::default();
                    state.links.drop_island_token(&token);
                }
                (Outcome::Gone(_), _) => state.links.drop_island_token(&token),
                (Outcome::Failed(_), _) => {}
            }
            let entry = json!({
                "phone": phone,
                "event": format!("{event:?}").to_lowercase(),
                "shows": shown.line(),
                "sent": outcome == Outcome::Sent,
                "problem": match &outcome { Outcome::Sent => None, Outcome::Gone(w) | Outcome::Failed(w) => Some(w) },
            });
            tracing::info!(%entry, "island");
            if let Err(e) = state.store.append_log(now, "island", None, &entry).await {
                tracing::warn!(error = %e, "couldn't log an island push");
            }
        }
    }
}

/// The Mac's Pico is stopping: each phone's island says so at once (Pico asleep, "Mac
/// disconnected"), rather than when what it last sent goes stale.
pub async fn goodbye(state: &AppState) {
    let Some(apns) = state.push.get() else { return };
    let now = state.clock.now();
    let gone = Island { pose: "asleep", label: DISCONNECTED, count: 0, until: None, ahead: None };
    for (phone, target) in state.links.island_targets() {
        let Some(token) = &target.activity else { continue };
        let outcome =
            apns.send_island(&target, token, &payload(Event::Update, &gone, target.colour, 0.0, now), false).await;
        tracing::info!(%phone, sent = outcome == Outcome::Sent, "island: Mac disconnected");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;
    use pico_protocol::api::PushEnv;

    fn at(min: i64) -> Time {
        chrono::Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap() + Duration::minutes(min)
    }

    fn brief(json: Value) -> Brief {
        let mut b =
            json!({ "needs_you": [], "cards": [], "in_progress": [], "done": [], "blocked": [], "pending": [] });
        let Value::Object(with) = json else { panic!("an object") };
        b.as_object_mut().unwrap().extend(with);
        serde_json::from_value(b).unwrap()
    }

    fn task(status: &str, minutes: i64) -> Value {
        json!({
            "task_id": 1, "situation_id": 1, "title": "t", "status": status, "summary": null, "repo": "r",
            "last_activity_at": at(minutes), "signal_id": null, "line": "t",
        })
    }

    #[test]
    fn it_shows_the_most_pressing_as_the_phone_and_the_menu_bar_do() {
        assert_eq!(from(&brief(json!({})), at(0)), None);
        let running = brief(json!({ "in_progress": [task("running", 0), task("starting", 0), task("idle", 0)] }));
        assert_eq!(from(&running, at(0)).unwrap().line(), "2 running");
        assert_eq!(from(&brief(json!({ "pending": [4] })), at(0)).unwrap().line(), "thinking");
        let blocked = brief(json!({ "blocked": [task("blocked", 0)], "in_progress": [task("running", 0)] }));
        assert_eq!(from(&blocked, at(0)).unwrap().pose, "blocked");
        let done = brief(json!({ "done": [task("done", -3), task("done", -20)] }));
        let d = from(&done, at(0)).unwrap();
        assert_eq!((d.pose, d.count, d.until), ("done", 1, Some(at(7))));
        assert_eq!(d.line(), "1 done");
        assert_eq!(from(&done, at(8)), None, "done shows ten minutes");
    }

    fn card(tone: &str, priority: &str) -> Value {
        json!({
            "id": 1, "title": "c", "body": null, "tone": tone, "task_id": null, "situation_id": null,
            "priority": priority, "links": [], "by": "rule", "created_at": at(0),
            "updated_at": at(0),
        })
    }

    #[test]
    fn work_finished_doesnt_need_you_and_the_most_pressing_gives_the_colour() {
        let finished = brief(json!({ "cards": [card("done", "P2")] }));
        assert_eq!(from(&finished, at(0)), None, "good news alone: nothing needs you");
        let news = from(&brief(json!({ "cards": [card("done", "P2"), card("info", "P2")] })), at(0)).unwrap();
        assert_eq!((news.pose, news.count, news.ahead), ("needs", 1, Some("card")));
        let urgent = from(&brief(json!({ "cards": [card("info", "P0")] })), at(0)).unwrap();
        assert_eq!(urgent.ahead, Some("urgent"));
        let payload = payload(Event::Update, &urgent, 0x00f0c8, 0.0, at(0));
        assert_eq!(payload["aps"]["content-state"]["ahead"], "urgent");
        let seen = brief(json!({ "cards": [card("info", "P0")], "opened": ["c1"] }));
        let seen = from(&seen, at(0)).unwrap();
        assert_eq!((seen.count, seen.ahead), (1, None), "seen: still counted, not lit");
    }

    #[test]
    fn the_push_is_what_the_phones_activity_decodes() {
        let i = Island { pose: "needs", label: "need you", count: 2, until: None, ahead: None };
        let p = payload(Event::Start, &i, 0x2f_d4_bf, 0.0, at(0));
        assert_eq!(p["aps"]["event"], "start");
        assert_eq!(p["aps"]["timestamp"], at(0).timestamp());
        assert_eq!(
            p["aps"]["content-state"],
            json!({ "pose": "needs", "label": "need you", "count": 2, "spin": 0.0, "colour": 0x2f_d4_bf })
        );
        assert_eq!(p["aps"]["attributes-type"], "PicoActivityAttributes");
        assert_eq!(p["aps"]["attributes"], json!({}));
        assert_eq!(p["aps"]["input-push-token"], 1);
        assert_eq!(p["aps"]["alert"]["body"], "2 need you");
        let done = Island { pose: "done", label: "done", count: 1, until: Some(at(10)), ahead: None };
        let p = payload(Event::Update, &done, 1, 0.0, at(0));
        assert_eq!(
            p["aps"]["stale-date"],
            at(15).timestamp(),
            "the phone takes the Mac for gone without a word for 15 minutes"
        );
        assert!(p["aps"].get("alert").is_none() && p["aps"].get("attributes").is_none());
        let p = payload(Event::End, &done, 1, 0.0, at(0));
        assert_eq!(p["aps"]["dismissal-date"], at(0).timestamp());
    }

    #[test]
    fn it_starts_moves_and_ends_and_doesnt_start_twice() {
        let target = |start: Option<&str>, activity: Option<&str>| IslandTarget {
            start: start.map(String::from),
            activity: activity.map(String::from),
            env: PushEnv::Production,
            colour: 1,
            topic: None,
        };
        let running = Island { pose: "working", label: "running", count: 1, until: None, ahead: None };
        let needs = Island { pose: "needs", label: "needs you", count: 1, until: None, ahead: None };
        let none = Sent::default();

        // Nothing running there: start one, loudly; not again while its token is on its way.
        let to = target(Some("s"), None);
        assert_eq!(next(Some(&running), &to, &none, at(0)), Some((Event::Start, "s".into(), true)));
        let starting = Sent { started: Some(at(0)), ..Sent::default() };
        assert_eq!(next(Some(&running), &to, &starting, at(1)), None);
        assert_eq!(next(Some(&running), &to, &starting, at(3)).map(|n| n.0), Some(Event::Start));
        assert_eq!(next(None, &to, &none, at(0)), None, "nothing to show, nothing running");
        assert_eq!(next(Some(&running), &target(None, None), &none, at(0)), None, "no start token");

        // Running: moved when it changes, quietly unless something newly needs you.
        let to = target(Some("s"), Some("a"));
        assert_eq!(next(Some(&running), &to, &none, at(0)), Some((Event::Update, "a".into(), false)));
        let shown = Sent { shown: Some((running.clone(), "a".into(), 1)), started: None, at: Some(at(0)) };
        assert_eq!(next(Some(&running), &to, &shown, at(0)), None, "the same again");
        assert_eq!(next(Some(&running), &to, &shown, at(9)), None);
        assert_eq!(
            next(Some(&running), &to, &shown, at(10)),
            Some((Event::Update, "a".into(), false)),
            "the same, quietly, before it goes stale"
        );
        let recoloured = IslandTarget { colour: 2, ..to.clone() };
        assert_eq!(next(Some(&running), &recoloured, &shown, at(0)).map(|n| n.0), Some(Event::Update), "a new accent");
        assert_eq!(next(Some(&needs), &to, &shown, at(0)), Some((Event::Update, "a".into(), true)));
        let other = target(Some("s"), Some("b"));
        assert_eq!(next(Some(&running), &other, &shown, at(0)).map(|n| n.1), Some("b".into()), "a new activity");

        // Nothing to show: ended.
        assert_eq!(next(None, &to, &shown, at(0)), Some((Event::End, "a".into(), false)));
    }
}
