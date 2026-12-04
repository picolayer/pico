//! What arrives over the socket, and which of it needs the user (pure; no I/O except the threads file).

use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{Group, Watch, Why};

/// One Socket Mode frame: `hello`, `disconnect`, or an envelope (`events_api`, `interactive`, …).
#[derive(Debug, Deserialize)]
pub(crate) struct Envelope {
    #[serde(rename = "type")]
    pub kind: String,
    /// Present on envelopes; ack by sending `{"envelope_id": …}` back.
    #[serde(default)]
    pub envelope_id: Option<String>,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
    /// On `disconnect`: `warning`, `refresh_requested`, `link_disabled`, …
    #[serde(default)]
    pub reason: Option<String>,
}

impl Envelope {
    pub fn parse(text: &str) -> Result<Envelope, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// The `reaction_added` event inside an `events_api` envelope, on a message, if that's what
    /// it carries.
    pub fn reaction(&self) -> Option<ReactionEvent> {
        if self.kind != "events_api" {
            return None;
        }
        let event = self.payload.as_ref()?.get("event")?;
        if event.get("type")?.as_str()? != "reaction_added" {
            return None;
        }
        let item = event.get("item")?;
        if item.get("type")?.as_str()? != "message" {
            return None;
        }
        Some(ReactionEvent {
            user: event.get("user")?.as_str()?.to_string(),
            name: event.get("reaction")?.as_str()?.to_string(),
            channel: item.get("channel")?.as_str()?.to_string(),
            ts: item.get("ts")?.as_str()?.to_string(),
        })
    }

    /// The `message` event inside an `events_api` envelope, if that's what it carries.
    pub fn message(&self) -> Option<Event> {
        if self.kind != "events_api" {
            return None;
        }
        let event = self.payload.as_ref()?.get("event")?;
        if event.get("type")?.as_str()? != "message" {
            return None;
        }
        serde_json::from_value(event.clone()).ok()
    }
}

/// Someone reacted to a message (`reaction_added`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReactionEvent {
    pub user: String,
    /// The emoji, without colons (`white_check_mark`).
    pub name: String,
    pub channel: String,
    /// The message reacted to.
    pub ts: String,
}

/// A `message` event, or a message from conversations.replies (same shape, fewer fields).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub(crate) struct Event {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub subtype: Option<String>,
    #[serde(default)]
    pub channel: String,
    /// `im`, `mpim`, `channel`, `group` (and `app_home`).
    #[serde(default)]
    pub channel_type: Option<String>,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub bot_id: Option<String>,
    /// A bot's name on `bot_message`s.
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub bot_profile: Option<BotProfile>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub ts: String,
    #[serde(default)]
    pub thread_ts: Option<String>,
    /// On thread replies: who started the thread.
    #[serde(default)]
    pub parent_user_id: Option<String>,
    /// Files shared with it (a screenshot, a document).
    #[serde(default)]
    pub files: Vec<FileInfo>,
}

/// A file shared with a message, as Slack describes it.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub(crate) struct FileInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub mimetype: String,
    #[serde(default)]
    pub size: u64,
    /// Fetched with the user token (`files:read`).
    #[serde(default)]
    pub url_private: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub(crate) struct BotProfile {
    #[serde(default)]
    pub name: Option<String>,
}

impl Event {
    pub fn text(&self) -> &str {
        self.text.as_deref().unwrap_or("")
    }

    /// A reply in a thread (not the thread's parent).
    pub fn reply_to(&self) -> Option<&str> {
        self.thread_ts.as_deref().filter(|t| *t != self.ts)
    }

    pub fn is_bot(&self) -> bool {
        self.subtype.as_deref() == Some("bot_message") || self.bot_id.is_some()
    }

    /// `im` or `mpim`. Without a `channel_type`, a `D…` id is a DM.
    pub fn is_dm(&self) -> bool {
        match self.channel_type.as_deref() {
            Some(t) => t == "im" || t == "mpim",
            None => self.channel.starts_with('D'),
        }
    }
}

/// Subtypes that are new messages someone wrote; the rest (edits, deletes, joins, topic changes…)
/// are ignored.
const COUNTED_SUBTYPES: [&str; 3] = ["thread_broadcast", "file_share", "bot_message"];

/// A new message (plain, or one of [`COUNTED_SUBTYPES`]) with a channel and ts.
pub(crate) fn counted(ev: &Event) -> bool {
    ev.kind == "message" && !ev.channel.is_empty() && !ev.ts.is_empty() && written(ev)
}

/// Someone wrote it: no subtype, or one of [`COUNTED_SUBTYPES`].
fn written(ev: &Event) -> bool {
    ev.subtype.as_deref().is_none_or(|s| COUNTED_SUBTYPES.contains(&s))
}

/// The last `n` written messages before `ts`, oldest first (from a thread's messages).
pub(crate) fn last_before(messages: Vec<Event>, ts: &str, n: usize) -> Vec<Event> {
    let before = ts_key(ts);
    let mut kept: Vec<Event> = messages.into_iter().filter(|m| written(m) && ts_key(&m.ts) < before).collect();
    kept.sort_by_key(|m| ts_key(&m.ts));
    let skip = kept.len().saturating_sub(n);
    kept.drain(..skip);
    kept
}

/// The last `n` written messages before `ts` and at most `within` seconds older, oldest first
/// (from a conversation's history: what a message like "^" points at).
pub(crate) fn recent_before(messages: Vec<Event>, ts: &str, n: usize, within: u64) -> Vec<Event> {
    let (at, _) = ts_key(ts);
    let mut kept = last_before(messages, ts, usize::MAX);
    kept.retain(|m| ts_key(&m.ts).0 + within >= at);
    let skip = kept.len().saturating_sub(n);
    kept.drain(..skip);
    kept
}

/// A Slack ts ("1733222400.123459") as comparable numbers (seconds, microseconds).
fn ts_key(ts: &str) -> (u64, u64) {
    let (secs, frac) = ts.split_once('.').unwrap_or((ts, ""));
    let frac: String = frac.chars().chain(std::iter::repeat('0')).take(6).collect();
    (secs.parse().unwrap_or(0), frac.parse().unwrap_or(0))
}

/// Written by the user themselves.
pub(crate) fn is_mine(ev: &Event, me: &str) -> bool {
    ev.user.as_deref() == Some(me)
}

/// Why this message needs the user (`me` is their user id), or None. First match wins:
/// Dm > Mention (them, or a group they watch) > Thread > Channel. The user's own messages never
/// count, and bots only in watched channels or when they mention a watched group. `channel_name`
/// is the channel's name if known (for watching by name).
pub(crate) fn why(ev: &Event, me: &str, threads: &Threads, watch: &Watch, channel_name: Option<&str>) -> Option<Why> {
    if !counted(ev) || is_mine(ev, me) {
        return None;
    }
    let watched = watched(watch, &ev.channel, channel_name);
    let group = group(ev.text(), watch).is_some();
    if ev.is_bot() {
        return if group { Some(Why::Mention) } else { watched.then_some(Why::Channel) };
    }
    if ev.is_dm() {
        return Some(Why::Dm);
    }
    if mentions(ev.text(), me) || group {
        return Some(Why::Mention);
    }
    if let Some(parent) = ev.reply_to()
        && (threads.contains(&ev.channel, parent) || ev.parent_user_id.as_deref() == Some(me))
    {
        return Some(Why::Thread);
    }
    watched.then_some(Why::Channel)
}

/// `<@ME>` or `<@ME|label>` in the raw text.
pub(crate) fn mentions(text: &str, me: &str) -> bool {
    text.contains(&format!("<@{me}>")) || text.contains(&format!("<@{me}|"))
}

/// The watched user group the raw text mentions (`<!subteam^S…>`, or with a `|label`), if any.
pub(crate) fn group<'a>(text: &str, watch: &'a Watch) -> Option<&'a Group> {
    watch.groups.iter().find(|g| {
        !g.id.is_empty()
            && (text.contains(&format!("<!subteam^{}>", g.id)) || text.contains(&format!("<!subteam^{}|", g.id)))
    })
}

/// The channel (by id, or by name without `#`, any case) is in `watch`.
pub(crate) fn watched(watch: &Watch, id: &str, name: Option<&str>) -> bool {
    watch
        .channels
        .iter()
        .map(|c| c.trim().trim_start_matches('#'))
        .any(|c| !c.is_empty() && (c == id || name.is_some_and(|n| c.eq_ignore_ascii_case(n.trim_start_matches('#')))))
}

/// Whether [`why`] could depend on the channel's name: a non-DM channel, not already watched by
/// id, while some channels are watched.
pub(crate) fn needs_name(ev: &Event, watch: &Watch) -> bool {
    !watch.channels.is_empty() && !ev.is_dm() && !watched(watch, &ev.channel, None)
}

/// Remembers the last [`Seen::CAP`] (channel, ts) pairs, since Slack retries deliveries.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    order: VecDeque<(String, String)>,
    set: HashSet<(String, String)>,
}

impl Seen {
    pub const CAP: usize = 1000;

    /// True the first time a (channel, ts) is seen.
    pub fn first_time(&mut self, channel: &str, ts: &str) -> bool {
        let key = (channel.to_string(), ts.to_string());
        if self.set.contains(&key) {
            return false;
        }
        self.set.insert(key.clone());
        self.order.push_back(key);
        while self.order.len() > Self::CAP {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
            }
        }
        true
    }
}

/// The threads the user is in, as (channel, thread ts), newest last; kept in a JSON file.
#[derive(Debug)]
pub(crate) struct Threads {
    path: PathBuf,
    list: Vec<Thread>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Thread {
    channel: String,
    ts: String,
}

impl Threads {
    pub const CAP: usize = 1000;

    /// Reads `path`; a missing or unreadable file starts empty.
    pub fn load(path: PathBuf) -> Threads {
        let list = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                tracing::warn!(path = %path.display(), error = %e, "slack threads file unreadable; starting empty");
                Vec::new()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "can't read slack threads file; starting empty");
                Vec::new()
            }
        };
        Threads { path, list }
    }

    pub fn contains(&self, channel: &str, ts: &str) -> bool {
        self.list.iter().any(|t| t.channel == channel && t.ts == ts)
    }

    /// Records (or refreshes) a thread as the newest; drops the oldest past [`Threads::CAP`].
    /// Returns whether anything changed.
    pub fn remember(&mut self, channel: &str, ts: &str) -> bool {
        if self.list.last().is_some_and(|t| t.channel == channel && t.ts == ts) {
            return false;
        }
        self.list.retain(|t| !(t.channel == channel && t.ts == ts));
        self.list.push(Thread { channel: channel.to_string(), ts: ts.to_string() });
        let over = self.list.len().saturating_sub(Self::CAP);
        self.list.drain(..over);
        true
    }

    pub fn save(&self) -> std::io::Result<()> {
        crate::write_private(&self.path, &serde_json::to_vec(&self.list)?)
    }

    #[cfg(test)]
    pub fn empty() -> Threads {
        Threads { path: PathBuf::new(), list: Vec::new() }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "U0ME";

    fn ev(channel_type: &str, user: &str, text: &str) -> Event {
        let channel = if channel_type == "im" { "D1" } else { "C1" };
        Event {
            kind: "message".into(),
            channel: channel.into(),
            channel_type: Some(channel_type.into()),
            user: Some(user.into()),
            text: Some(text.into()),
            ts: "1700000000.000200".into(),
            ..Event::default()
        }
    }

    fn reply(parent: &str) -> Event {
        Event { thread_ts: Some(parent.into()), ..ev("channel", "U2", "agreed") }
    }

    fn none() -> Watch {
        Watch::default()
    }

    fn watching(c: &str) -> Watch {
        Watch { channels: vec![c.into()], ..Watch::default() }
    }

    fn infra() -> Watch {
        let group =
            Group { id: "S0INFRA".into(), handle: "infrastructure-team".into(), name: String::new(), mine: true };
        Watch { groups: vec![group], ..Watch::default() }
    }

    #[test]
    fn dms_and_group_dms_from_others() {
        let threads = Threads::empty();
        assert_eq!(why(&ev("im", "U2", "hey"), ME, &threads, &none(), None), Some(Why::Dm));
        assert_eq!(why(&ev("mpim", "U2", "hey all"), ME, &threads, &none(), None), Some(Why::Dm));
        assert_eq!(why(&ev("im", ME, "hey"), ME, &threads, &none(), None), None, "own message");
        // Dm wins over a mention.
        assert_eq!(why(&ev("im", "U2", "<@U0ME> hey"), ME, &threads, &none(), None), Some(Why::Dm));
    }

    #[test]
    fn mentions_of_me_only() {
        let threads = Threads::empty();
        assert_eq!(why(&ev("channel", "U2", "ping <@U0ME>"), ME, &threads, &none(), None), Some(Why::Mention));
        assert_eq!(why(&ev("group", "U2", "<@U0ME|me> look"), ME, &threads, &none(), None), Some(Why::Mention));
        assert_eq!(why(&ev("channel", "U2", "ping <@U0MEE>"), ME, &threads, &none(), None), None);
        assert_eq!(why(&ev("channel", "U2", "ping <!here>"), ME, &threads, &none(), None), None);
        // Mention wins over watched channel and thread.
        let mut threads = Threads::empty();
        threads.remember("C1", "1.0");
        let e = Event { text: Some("<@U0ME>".into()), ..reply("1.0") };
        assert_eq!(why(&e, ME, &threads, &watching("C1"), None), Some(Why::Mention));
    }

    #[test]
    fn mentions_of_a_group_i_watch() {
        let threads = Threads::empty();
        let e = ev("channel", "U2", "<!subteam^S0INFRA> is staging down?");
        assert_eq!(why(&e, ME, &threads, &infra(), None), Some(Why::Mention));
        assert_eq!(group(e.text(), &infra()).map(|g| g.handle.as_str()), Some("infrastructure-team"));
        assert_eq!(why(&e, ME, &threads, &none(), None), None, "a group not watched");
        let labelled = ev("channel", "U2", "<!subteam^S0INFRA|@infrastructure-team> ping");
        assert_eq!(why(&labelled, ME, &threads, &infra(), None), Some(Why::Mention));
        let other = ev("channel", "U2", "<!subteam^S0INFRAX> ping");
        assert_eq!(why(&other, ME, &threads, &infra(), None), None, "another group");
        // A bot pinging the group counts too (an alert for the team), unlike a bot elsewhere.
        let alert = Event {
            subtype: Some("bot_message".into()),
            user: None,
            bot_id: Some("B1".into()),
            ..ev("channel", "", "<!subteam^S0INFRA> disk at 95%")
        };
        assert_eq!(why(&alert, ME, &threads, &infra(), None), Some(Why::Mention));
    }

    #[test]
    fn replies_in_my_threads() {
        let mut threads = Threads::empty();
        assert_eq!(why(&reply("1.0"), ME, &threads, &none(), None), None);
        threads.remember("C1", "1.0");
        assert_eq!(why(&reply("1.0"), ME, &threads, &none(), None), Some(Why::Thread));
        assert_eq!(why(&reply("2.0"), ME, &threads, &none(), None), None, "another thread");
        // The parent itself (thread_ts == ts) is not a reply.
        let parent = Event { thread_ts: Some("1.0".into()), ts: "1.0".into(), ..ev("channel", "U2", "x") };
        assert_eq!(why(&parent, ME, &threads, &none(), None), None);
        // Same thread ts in another channel isn't mine.
        let elsewhere = Event { channel: "C2".into(), ..reply("1.0") };
        assert_eq!(why(&elsewhere, ME, &threads, &none(), None), None);
        // A thread I started, even if we never saw me start it.
        let started = Event { parent_user_id: Some(ME.into()), ..reply("3.0") };
        assert_eq!(why(&started, ME, &Threads::empty(), &none(), None), Some(Why::Thread));
        // Thread wins over watched channel.
        assert_eq!(why(&reply("1.0"), ME, &threads, &watching("C1"), None), Some(Why::Thread));
    }

    #[test]
    fn watched_channels_by_id_or_name() {
        let threads = Threads::empty();
        let e = ev("channel", "U2", "deploy done");
        assert_eq!(why(&e, ME, &threads, &none(), Some("incidents")), None);
        assert_eq!(why(&e, ME, &threads, &watching("C1"), None), Some(Why::Channel));
        assert_eq!(why(&e, ME, &threads, &watching("#incidents"), Some("incidents")), Some(Why::Channel));
        assert_eq!(why(&e, ME, &threads, &watching("Incidents"), Some("incidents")), Some(Why::Channel));
        assert_eq!(why(&e, ME, &threads, &watching("incidents"), None), None, "name unknown");
        assert_eq!(why(&e, ME, &threads, &watching("ops"), Some("incidents")), None);
        assert!(needs_name(&e, &watching("#incidents")));
        assert!(!needs_name(&e, &watching("C1")));
        assert!(!needs_name(&e, &none()));
        assert!(!needs_name(&ev("im", "U2", "x"), &watching("x")));
    }

    #[test]
    fn subtypes() {
        let threads = Threads::empty();
        for subtype in ["thread_broadcast", "file_share"] {
            let e = Event { subtype: Some(subtype.into()), ..ev("im", "U2", "x") };
            assert_eq!(why(&e, ME, &threads, &none(), None), Some(Why::Dm), "{subtype}");
        }
        for subtype in ["message_changed", "message_deleted", "channel_join", "channel_topic", "me_message"] {
            let e = Event { subtype: Some(subtype.into()), ..ev("im", "U2", "<@U0ME>") };
            assert_eq!(why(&e, ME, &threads, &watching("D1"), None), None, "{subtype}");
        }
        let not_a_message = Event { kind: "reaction_added".into(), ..ev("im", "U2", "x") };
        assert_eq!(why(&not_a_message, ME, &threads, &none(), None), None);
    }

    #[test]
    fn bots_only_in_watched_channels() {
        let threads = Threads::empty();
        let bot = Event {
            subtype: Some("bot_message".into()),
            user: None,
            bot_id: Some("B1".into()),
            username: Some("deploybot".into()),
            ..ev("channel", "", "<@U0ME> deployed")
        };
        assert_eq!(why(&bot, ME, &threads, &none(), None), None);
        assert_eq!(why(&bot, ME, &threads, &watching("C1"), None), Some(Why::Channel));
        let dm_bot = Event { bot_id: Some("B2".into()), ..ev("im", "U9", "reminder") };
        assert_eq!(why(&dm_bot, ME, &threads, &none(), None), None, "a bot user's DM");
    }

    #[test]
    fn last_before_keeps_the_newest_written_ones_in_order() {
        let m = |ts: &str, subtype: Option<&str>| Event {
            kind: "message".into(),
            ts: ts.into(),
            subtype: subtype.map(String::from),
            ..Event::default()
        };
        let thread = vec![
            m("1.000100", None),
            m("9.5", None), // later than the message itself
            m("2.0", Some("channel_join")),
            m("3.0", None),
            m("4.0", Some("thread_broadcast")),
            m("5.0", None),
            m("6.0", None),
            m("7.0", None),
            m("8.000001", None),
            m("8.1", None), // the message itself
        ];
        let kept: Vec<String> = last_before(thread, "8.100000", 5).into_iter().map(|e| e.ts).collect();
        assert_eq!(kept, ["4.0", "5.0", "6.0", "7.0", "8.000001"]);
        assert!(ts_key("1733222400.123459") < ts_key("1733222400.2"));
        assert!(ts_key("999.9") < ts_key("1000.0"));
    }

    #[test]
    fn recent_before_keeps_what_a_caret_points_at() {
        let at = |ts: &str, text: &str| Event { ts: ts.into(), ..ev("channel", "U2", text) };
        let history = vec![
            at("1700000990.000100", "[the screenshot]"),
            at("1700000500.000100", "earlier today"),
            at("1699990000.000100", "yesterday"),
            Event { subtype: Some("channel_join".into()), ..at("1700000995.000100", "joined") },
        ];
        let kept = recent_before(history, "1700001000.000100", 5, 30 * 60);
        assert_eq!(
            kept.iter().map(|m| m.text()).collect::<Vec<_>>(),
            ["earlier today", "[the screenshot]"],
            "oldest first; not a join, not yesterday"
        );
    }

    #[test]
    fn seen_dedupes_and_forgets_the_oldest() {
        let mut seen = Seen::default();
        assert!(seen.first_time("C1", "1.0"));
        assert!(!seen.first_time("C1", "1.0"));
        assert!(seen.first_time("C2", "1.0"));
        for i in 0..Seen::CAP {
            seen.first_time("C3", &i.to_string());
        }
        assert!(seen.first_time("C1", "1.0"), "forgotten after CAP newer ones");
    }

    #[test]
    fn threads_persist_newest_last_and_capped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state/slack-threads.json");
        let mut threads = Threads::load(path.clone());
        assert!(threads.remember("C1", "1.0"));
        assert!(!threads.remember("C1", "1.0"));
        assert!(threads.remember("C2", "2.0"));
        assert!(threads.remember("C1", "1.0"), "moved to newest");
        threads.save().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, r#"[{"channel":"C2","ts":"2.0"},{"channel":"C1","ts":"1.0"}]"#);

        let mut threads = Threads::load(path.clone());
        assert!(threads.contains("C1", "1.0") && threads.contains("C2", "2.0"));
        for i in 0..Threads::CAP {
            threads.remember("C9", &i.to_string());
        }
        assert_eq!(threads.len(), Threads::CAP);
        assert!(!threads.contains("C2", "2.0") && !threads.contains("C1", "1.0"));

        std::fs::write(&path, "not json").unwrap();
        assert_eq!(Threads::load(path).len(), 0);
    }

    #[test]
    fn parses_a_real_events_api_envelope() {
        let env = Envelope::parse(include_str!("../tests/fixtures/events_api_im.json")).unwrap();
        assert_eq!(env.kind, "events_api");
        assert_eq!(env.envelope_id.as_deref(), Some("b6e6f4b0-7a8b-4c7e-9f0a-2d1c3e4f5a6b"));
        let ev = env.message().unwrap();
        assert_eq!(ev.channel, "D0123ABCD");
        assert_eq!(ev.channel_type.as_deref(), Some("im"));
        assert_eq!(ev.user.as_deref(), Some("U0BOB"));
        assert_eq!(ev.ts, "1733222400.123459");
        assert_eq!(ev.thread_ts, None);
        assert!(ev.text().contains("<https://status.example.com|the status page>"));
        assert_eq!(why(&ev, "U0ME", &Threads::empty(), &none(), None), Some(Why::Dm));
    }

    #[test]
    fn parses_thread_reply_bot_and_edit_envelopes() {
        let reply = Envelope::parse(include_str!("../tests/fixtures/events_api_thread_reply.json")).unwrap();
        let ev = reply.message().unwrap();
        assert_eq!(ev.reply_to(), Some("1733220000.000100"));
        assert_eq!(ev.parent_user_id.as_deref(), Some("U0ME"));
        assert_eq!(why(&ev, "U0ME", &Threads::empty(), &none(), None), Some(Why::Thread));

        let bot = Envelope::parse(include_str!("../tests/fixtures/events_api_bot_message.json")).unwrap();
        let ev = bot.message().unwrap();
        assert!(ev.is_bot());
        assert_eq!(ev.bot_profile.as_ref().and_then(|p| p.name.as_deref()), Some("Deploy Bot"));
        assert_eq!(why(&ev, "U0ME", &Threads::empty(), &watching("#deploys"), Some("deploys")), Some(Why::Channel));

        let edit = Envelope::parse(include_str!("../tests/fixtures/events_api_message_changed.json")).unwrap();
        let ev = edit.message().unwrap();
        assert_eq!(ev.subtype.as_deref(), Some("message_changed"));
        assert_eq!(why(&ev, "U0ME", &Threads::empty(), &watching("C0DEPLOYS"), None), None);
    }

    #[test]
    fn parses_hello_and_disconnect() {
        let hello = Envelope::parse(include_str!("../tests/fixtures/hello.json")).unwrap();
        assert_eq!((hello.kind.as_str(), hello.envelope_id.as_deref()), ("hello", None));
        assert!(hello.message().is_none());
        let bye = Envelope::parse(include_str!("../tests/fixtures/disconnect.json")).unwrap();
        assert_eq!(bye.kind, "disconnect");
        assert_eq!(bye.reason.as_deref(), Some("refresh_requested"));
    }
}
