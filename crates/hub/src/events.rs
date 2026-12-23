//! The event log: every fact, in order, appended and never changed. Everything else is built
//! from it, so it can be built again as of any moment.

use crate::report::Report;
use crate::worktree::Worktree;
use anyhow::{Context as _, Result, bail};
use pico_protocol::{
    AgentId, AgentSettings, Answer, Attachment, Attention, CardContent, Entity, EntityKey, FieldValue, Heard, Key,
    Priority, Problem, Seen, Text, Waits, Window,
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Who did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    /// The person using Pico.
    You,
    /// Pico itself: its code and rules, and whatever puts cards up through the API.
    Pico,
}

impl Actor {
    fn as_str(self) -> &'static str {
        match self {
            Actor::You => "you",
            Actor::Pico => "pico",
        }
    }

    fn parse(s: &str) -> Result<Actor> {
        match s {
            "you" => Ok(Actor::You),
            "pico" => Ok(Actor::Pico),
            other => bail!("unknown actor {other:?}"),
        }
    }
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    /// You told Pico something (long, kept as a file: its start, and its hash), with the files you
    /// attached and the people and things you mentioned.
    Said {
        text: Text,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        files: Vec<Attachment>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        about: Vec<EntityKey>,
        /// How long you were writing it, in ms.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wrote_ms: Option<u64>,
    },
    /// Someone said something elsewhere (Slack, GitHub): a message, `m` and this event's number.
    Heard { message: Heard },
    /// What's known of an entity now, all of it: it replaces what was said before.
    Claimed { entity: Entity },
    /// A card went up: its key is `c` and this event's sequence number.
    CardUp {
        card: CardContent,
        /// The work it's from, and what each of its options does (none: only what the log keeps).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asks: Option<Asks>,
    },
    // The events about a card name it by the sequence number of the event that put it up, kept
    // in the log as its key (`"card":"c34"`).
    /// You opened the card, on some device: it's no longer new anywhere.
    CardOpened {
        #[serde(with = "card_key")]
        card: u64,
    },
    /// You answered the card; it's held until `until`, when it closes unless you take it back.
    CardAnswered {
        #[serde(with = "card_key")]
        card: u64,
        answer: Answer,
        until: i64,
    },
    /// You took an answer back before it counted: the card is up again.
    CardUnheld {
        #[serde(with = "card_key")]
        card: u64,
    },
    /// The card closed with this answer, its hold over.
    CardClosed {
        #[serde(with = "card_key")]
        card: u64,
        answer: Answer,
    },
    /// You snoozed the card: out of sight until `until`, or with none until you bring it back.
    CardSnoozed {
        #[serde(with = "card_key")]
        card: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until: Option<i64>,
    },
    /// The card's snooze was over: it's up again, and new.
    CardWoke {
        #[serde(with = "card_key")]
        card: u64,
    },
    /// You brought the card back before its snooze was over: it's up again.
    CardUnsnoozed {
        #[serde(with = "card_key")]
        card: u64,
    },
    /// Someone was reported: something they said, that a card came from, was a threat.
    Reported {
        person: EntityKey,
        #[serde(with = "card_key")]
        card: u64,
    },
    /// An extension set one of its fields on the card (or, with no value, cleared it).
    CardField {
        #[serde(with = "card_key")]
        card: u64,
        extension: EntityKey,
        field: Arc<str>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        value: Option<FieldValue>,
    },
    /// The card is gone with no answer: what it was about has moved on (its run ended, its task
    /// was stopped or carries on, a newer card takes its place).
    CardExpired {
        #[serde(with = "card_key")]
        card: u64,
    },
    /// From here on Pico acts on what you say, or (off) only keeps it.
    Acting { on: bool },
    /// Something you said was dealt with: what Pico said back, if anything. (The work it started,
    /// told or stopped has events of its own, kept with this one.)
    Handled {
        #[serde(with = "message_key")]
        request: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reply: Option<Text>,
    },
    /// Something you said couldn't be dealt with.
    NotHandled {
        #[serde(with = "message_key")]
        request: u64,
        why: Problem,
    },
    /// You asked Pico to try again with something you said.
    Retried {
        #[serde(with = "message_key")]
        request: u64,
    },
    /// Work was handed off: its key is `t` and this event's number.
    TaskStarted {
        title: Arc<str>,
        /// What to do, for whoever does it.
        instructions: Arc<str>,
        /// What you said that started it.
        #[serde(with = "message_key")]
        request: u64,
        /// The repo it's in (none: a folder of its own).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repo: Option<PathBuf>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project: Option<EntityKey>,
        /// How soon it's needed, when you said it's more or less so than most.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        priority: Option<Priority>,
    },
    /// The task's next run has this to go on: your answer, a next step you took, more you said.
    TaskTold {
        #[serde(with = "task_key")]
        task: u64,
        text: Arc<str>,
    },
    /// The task was stopped: a run on it ends, and none follows.
    TaskStopped {
        #[serde(with = "task_key")]
        task: u64,
    },
    /// The task has a worktree of its own to work in, from here on.
    TaskPlaced {
        #[serde(with = "task_key")]
        task: u64,
        worktree: Worktree,
    },
    /// An agent started on the task: its run's key is `r` and this event's number.
    RunStarted {
        #[serde(with = "task_key")]
        task: u64,
        /// What runs it, and as whom (none: Claude Code, before there were others).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<By>,
    },
    /// The run is over: how it ended.
    RunEnded {
        #[serde(with = "run_key")]
        run: u64,
        end: RunEnd,
        /// What it used, as far as its agent said.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        used: Vec<Used>,
    },
    /// The lead ran on something you said: with what, for how long, and what that used.
    LeadRan {
        #[serde(with = "message_key")]
        request: u64,
        by: By,
        ms: u64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        used: Vec<Used>,
    },
    /// A task, or something you said, could go on but for an agent: why it waits, or (none) that
    /// it no longer does.
    Waiting {
        what: Key,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<Waits>,
    },
    /// You had the task go on with what's kept for critical work.
    TaskNow {
        #[serde(with = "task_key")]
        task: u64,
    },
    /// What an agent's program says of itself now, all of it.
    AgentSeen { agent: AgentId, seen: Seen },
    /// Where an agent's plan stands now, all of it.
    UsageSeen { agent: AgentId, windows: Vec<Window> },
    /// An agent's account is out of usage; it's tried again at `until`, when it's back (`known`) or
    /// may be.
    OutOfUsage { agent: AgentId, until: i64, known: bool },
    /// An agent's usage starts over: a window's time came, or (by you) it's to be tried again
    /// whatever was known.
    UsageBack { agent: AgentId },
    /// You asked to sign in to an agent again.
    SignInAsked { agent: AgentId },
    /// Its sign-in is over: why it didn't work, or none.
    SignInEnded {
        agent: AgentId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        problem: Option<Problem>,
    },
    /// Which agent does what, from here on, all of it.
    AgentsSet { settings: AgentSettings },
    /// You spent time on something: a card, a task, something you said.
    Attended { on: Key, how: Attention, ms: u64 },
    /// What a run asked to do was allowed or not, by your answer to its card.
    PermissionAnswered {
        #[serde(with = "run_key")]
        run: u64,
        /// The run's own name for what it asked.
        ask: String,
        allow: bool,
        /// Allowed again for as long as the task goes on: any more of this kind (`cargo test`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<String>,
    },
}

/// What ran something: which agent, on what, and whose account it used.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct By {
    pub agent: AgentId,
    /// The model and effort it was told to use (none: its own default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Arc<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Arc<str>>,
    /// The account, when its agent said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<Arc<str>>,
}

/// What something used of one model, as its agent said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Used {
    pub model: Arc<str>,
    /// Tokens read, not from the cache, and written.
    pub input: u64,
    pub output: u64,
    /// Tokens read from the cache, and put in it.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cache_read: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cache_write: u64,
    /// What the agent said it cost, in millionths of a dollar (none: it didn't).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<u64>,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes a reference")]
fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// The work a card is from, and what its options do once your answer counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asks {
    #[serde(with = "task_key")]
    pub task: u64,
    /// The run waiting on it, if it asks permission.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<Wanted>,
    /// What each option does, by its id.
    #[serde(default)]
    pub options: BTreeMap<String, Does>,
}

/// What a run asked permission for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wanted {
    #[serde(with = "run_key")]
    pub run: u64,
    /// The run's own name for it.
    pub ask: String,
    /// What allowing it for the whole task would allow (`cargo test`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// What an option on a task's card does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Does {
    /// The task goes on, its next run told this.
    Tell { text: Arc<str> },
    /// The run may do what it asked, this once.
    Allow,
    /// It may, and so may any more of the kind for as long as the task goes on.
    AllowKind,
    /// It may not.
    Deny,
    /// The task stops here.
    Stop,
}

/// How a run ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "how", rename_all = "snake_case")]
pub enum RunEnd {
    /// With its report, as every run should.
    Reported { report: Box<Report> },
    /// Without one: it couldn't start, went wrong, ran out of usage, or said nothing usable.
    Failed { why: Problem },
    /// The hub stopped while it was going.
    CutOff,
    /// You stopped its task.
    Stopped,
    /// Its agent could do no more for now (out of usage, signed out): its task goes on when one
    /// can.
    Paused,
}

/// What the log names by its key (`"card":"c34"`), held here by its event's number: written and
/// read as [`Key`] writes that kind of key.
macro_rules! named_by_key {
    ($module:ident, $kind:ident, $what:literal) => {
        mod $module {
            use pico_protocol::Key;
            use serde::de::Error as _;
            use serde::{Deserialize as _, Deserializer, Serialize as _, Serializer};

            pub fn serialize<S: Serializer>(seq: &u64, s: S) -> Result<S::Ok, S::Error> {
                Key::$kind(*seq).serialize(s)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
                match Key::deserialize(d)? {
                    Key::$kind(seq) => Ok(seq),
                    other => Err(D::Error::custom(format!(concat!("{} isn't ", $what), other))),
                }
            }
        }
    };
}

named_by_key!(card_key, Card, "a card");
named_by_key!(message_key, Message, "a message");
named_by_key!(task_key, Task, "a task");
named_by_key!(run_key, Run, "a run");

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Said { .. } => "said",
            Kind::Heard { .. } => "heard",
            Kind::Claimed { .. } => "claimed",
            Kind::CardUp { .. } => "card_up",
            Kind::CardOpened { .. } => "card_opened",
            Kind::CardAnswered { .. } => "card_answered",
            Kind::CardUnheld { .. } => "card_unheld",
            Kind::CardClosed { .. } => "card_closed",
            Kind::CardSnoozed { .. } => "card_snoozed",
            Kind::CardWoke { .. } => "card_woke",
            Kind::CardUnsnoozed { .. } => "card_unsnoozed",
            Kind::CardField { .. } => "card_field",
            Kind::Reported { .. } => "reported",
            Kind::CardExpired { .. } => "card_expired",
            Kind::Acting { .. } => "acting",
            Kind::Handled { .. } => "handled",
            Kind::NotHandled { .. } => "not_handled",
            Kind::Retried { .. } => "retried",
            Kind::TaskStarted { .. } => "task_started",
            Kind::TaskTold { .. } => "task_told",
            Kind::TaskStopped { .. } => "task_stopped",
            Kind::TaskPlaced { .. } => "task_placed",
            Kind::RunStarted { .. } => "run_started",
            Kind::RunEnded { .. } => "run_ended",
            Kind::PermissionAnswered { .. } => "permission_answered",
            Kind::LeadRan { .. } => "lead_ran",
            Kind::Waiting { .. } => "waiting",
            Kind::TaskNow { .. } => "task_now",
            Kind::AgentSeen { .. } => "agent_seen",
            Kind::UsageSeen { .. } => "usage_seen",
            Kind::OutOfUsage { .. } => "out_of_usage",
            Kind::UsageBack { .. } => "usage_back",
            Kind::SignInAsked { .. } => "sign_in_asked",
            Kind::SignInEnded { .. } => "sign_in_ended",
            Kind::AgentsSet { .. } => "agents_set",
            Kind::Attended { .. } => "attended",
        }
    }
}

/// One fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Its place in the log: 1, 2, 3, … with no gaps.
    pub seq: u64,
    /// A unique id of its own (UUID v7), for referring to it from elsewhere.
    pub id: String,
    /// When, in milliseconds since the Unix epoch.
    pub at: i64,
    pub actor: Actor,
    pub kind: Kind,
}

pub struct Log {
    conn: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS events (
    seq   INTEGER PRIMARY KEY,
    id    TEXT NOT NULL UNIQUE,
    at    INTEGER NOT NULL,
    actor TEXT NOT NULL,
    kind  TEXT NOT NULL,
    body  TEXT NOT NULL
);
-- Append-only, kept by the database itself: whatever writes to the file, a fact is never
-- changed or deleted.
CREATE TRIGGER IF NOT EXISTS events_are_never_changed BEFORE UPDATE ON events
BEGIN SELECT RAISE(ABORT, 'events are never changed: the log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS events_are_never_deleted BEFORE DELETE ON events
BEGIN SELECT RAISE(ABORT, 'events are never deleted: the log is append-only'); END;
";

impl Log {
    /// The log in the file at `path`, made if it isn't there.
    pub fn open(path: &Path) -> Result<Log> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        }
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Log::with(conn)
    }

    /// A log kept only in memory (tests).
    pub fn in_memory() -> Result<Log> {
        Log::with(Connection::open_in_memory()?)
    }

    fn with(conn: Connection) -> Result<Log> {
        conn.execute_batch(SCHEMA)?;
        Ok(Log { conn })
    }

    /// Add a fact at the end of the log.
    pub fn append(&mut self, actor: Actor, kind: Kind, at: i64) -> Result<Event> {
        insert(&self.conn, actor, kind, at)
    }

    /// Add facts at the end of the log, all of them or (if one fails) none.
    pub fn append_all(&mut self, facts: Vec<(Actor, Kind)>, at: i64) -> Result<Vec<Event>> {
        let tx = self.conn.transaction()?;
        let events = facts.into_iter().map(|(actor, kind)| insert(&tx, actor, kind, at)).collect::<Result<_>>()?;
        tx.commit()?;
        Ok(events)
    }

    /// Every fact after `seq`, oldest first.
    pub fn after(&self, seq: u64) -> Result<Vec<Event>> {
        let mut stmt =
            self.conn.prepare_cached("SELECT seq, id, at, actor, body FROM events WHERE seq > ?1 ORDER BY seq")?;
        let rows = stmt.query_map(params![i64::try_from(seq)?], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        rows.map(|row| {
            let (seq, id, at, actor, body) = row?;
            let kind = serde_json::from_str(&body).with_context(|| format!("event {seq}"))?;
            Ok(Event { seq: u64::try_from(seq)?, id, at, actor: Actor::parse(&actor)?, kind })
        })
        .collect()
    }
}

fn insert(conn: &Connection, actor: Actor, kind: Kind, at: i64) -> Result<Event> {
    let id = uuid::Uuid::now_v7().to_string();
    let seq: i64 = conn.query_row(
        "INSERT INTO events (id, at, actor, kind, body) VALUES (?1, ?2, ?3, ?4, ?5) RETURNING seq",
        params![id, at, actor.as_str(), kind.name(), serde_json::to_string(&kind)?],
        |r| r.get(0),
    )?;
    Ok(Event { seq: u64::try_from(seq)?, id, at, actor, kind })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    #[test]
    fn a_card_event_is_kept_naming_its_card_as_logs_already_on_disk_do() {
        let kind = Kind::CardOpened { card: 7 };
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(json, r#"{"type":"card_opened","card":"c7"}"#);
        assert_eq!(serde_json::from_str::<Kind>(&json).unwrap(), kind);
        let answered = r#"{"type":"card_answered","card":"c12","answer":{"type":"done"},"until":5}"#;
        let kind = serde_json::from_str::<Kind>(answered).unwrap();
        assert_eq!(kind, Kind::CardAnswered { card: 12, answer: Answer::Done, until: 5 });
        assert_eq!(serde_json::to_string(&kind).unwrap(), answered);
    }

    #[test]
    fn what_you_said_before_files_and_mentions_loads_as_it_was_and_is_written_so_again() {
        let old = r#"{"type":"said","text":"fix the flaky test"}"#;
        let kind = serde_json::from_str::<Kind>(old).unwrap();
        assert_eq!(
            kind,
            Kind::Said { text: "fix the flaky test".into(), files: vec![], about: vec![], wrote_ms: None }
        );
        assert_eq!(serde_json::to_string(&kind).unwrap(), old);
    }

    #[test]
    fn work_done_before_its_usage_was_kept_loads_as_it_was_and_is_written_so_again() {
        for old in [
            r#"{"type":"task_started","title":"Fix it","instructions":"Do it well.","request":"m1"}"#,
            r#"{"type":"run_started","task":"t2"}"#,
            r#"{"type":"run_ended","run":"r3","end":{"how":"cut_off"}}"#,
        ] {
            let kind = serde_json::from_str::<Kind>(old).unwrap();
            assert_eq!(serde_json::to_string(&kind).unwrap(), old);
        }
    }

    #[test]
    fn a_card_event_naming_something_that_isn_t_a_card_is_refused() {
        for body in [r#"{"type":"card_woke","card":"m7"}"#, r#"{"type":"card_woke","card":"7"}"#] {
            assert!(serde_json::from_str::<Kind>(body).is_err(), "{body}");
        }
    }
}
