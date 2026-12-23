//! The log: every fact, in SQLite, only ever added to.

use crate::events::{Actor, Event, Kind};
use anyhow::{Context as _, Result};
use rusqlite::{Connection, params};
use std::path::Path;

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
