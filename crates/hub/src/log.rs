//! The event log: every fact, in order, appended and never changed. Everything else is built
//! from it, so it can be built again as of any moment.

use anyhow::{Context as _, Result};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Who did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    /// The person using Pico.
    You,
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    /// You told Pico something.
    Said { text: String },
}

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Said { .. } => "said",
        }
    }
}

/// One fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Its place in the log: 1, 2, 3, … with no gaps.
    pub seq: u64,
    /// A unique id, so a fact sent twice is kept once.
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
        let id = uuid::Uuid::now_v7().to_string();
        let actor_name = serde_json::to_value(actor)?.as_str().unwrap_or_default().to_string();
        self.conn.execute(
            "INSERT INTO events (id, at, actor, kind, body) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, at, actor_name, kind.name(), serde_json::to_string(&kind)?],
        )?;
        let seq = self.conn.last_insert_rowid() as u64;
        Ok(Event { seq, id, at, actor, kind })
    }

    /// Every fact after `seq`, oldest first.
    pub fn after(&self, seq: u64) -> Result<Vec<Event>> {
        let mut stmt =
            self.conn.prepare_cached("SELECT seq, id, at, actor, body FROM events WHERE seq > ?1 ORDER BY seq")?;
        let rows = stmt.query_map(params![seq as i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (seq, id, at, actor, body) = row?;
            let actor: Actor = serde_json::from_value(serde_json::Value::String(actor))?;
            let kind: Kind = serde_json::from_str(&body).with_context(|| format!("event {seq}"))?;
            out.push(Event { seq: seq as u64, id, at, actor, kind });
        }
        Ok(out)
    }
}
