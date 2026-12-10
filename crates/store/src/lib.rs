//! Pico's persistent state: the raw log (append-only; old entries are pruned), signals, situations, tasks, the decision
//! log and the lead's messages, on [Turso](https://github.com/tursodatabase/turso).
//!
//! This crate is the only place that knows the database engine; everything here is portable SQL,
//! and Turso keeps SQLite's file format. Swapping engines (say, back to SQLite via `rusqlite`)
//! means rewriting this file's internals, nothing else.
//!
//! Every operation runs in its own task while holding the one connection. A caller that's
//! cancelled (a dropped HTTP request, a timeout) therefore can't leave a statement or a
//! transaction half-done, and writes that belong together are one transaction.

use chrono::{DateTime, SecondsFormat, Utc};
use pico_protocol::api::LogEntry;
use pico_protocol::{
    AnsweredBy, Artifact, Asked, Attention, AttentionKind, Card, CardBy, CardId, CardTone, Check, Choice, Decision,
    DecisionId, DecisionKind, Fact, HeldAnswer, LeadMessage, MergedCard, MessageId, NewSignal, NextStep, Priority,
    ReplyDraft, Scope, Signal, SignalId, Situation, SituationId, SituationStatus, StepUse, Task, TaskId, TaskStatus,
    TaskUse, Time, UsageLimit, UsageReport, UsageTotal, Visual, WorkRef, question_key,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use std::collections::HashMap;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use turso::{Connection, Value, params};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Db(#[from] turso::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("unreadable row: {0}")]
    Decode(String),
    #[error("{0} not found")]
    NotFound(String),
    #[error("{0} was already answered")]
    AlreadyAnswered(DecisionId),
    #[error("the store has schema version {found}; this build knows {expected}")]
    SchemaVersion { found: String, expected: i64 },
    #[error("a database task failed")]
    Task(#[from] tokio::task::JoinError),
}

pub type Result<T> = std::result::Result<T, StoreError>;

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The schema this build writes; older stores are migrated up to it on open.
pub const SCHEMA_VERSION: i64 = 26;

/// The current schema, for a new store. An older store is brought up to date by [`MIGRATIONS`].
const SCHEMA: &str = r"
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS raw_log (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    at TEXT NOT NULL,
    kind TEXT NOT NULL,
    body TEXT NOT NULL,
    task_id INTEGER
);
CREATE TABLE IF NOT EXISTS signals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source TEXT NOT NULL,
    sender TEXT NOT NULL,
    kind TEXT NOT NULL,
    body TEXT NOT NULL,
    priority TEXT NOT NULL,
    received_at TEXT NOT NULL,
    processed_at TEXT,
    task_id INTEGER,
    situation_id INTEGER,
    summary TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS signals_processed ON signals (processed_at);
CREATE TABLE IF NOT EXISTS situations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    status TEXT NOT NULL,
    understanding TEXT NOT NULL,
    priority TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    situation_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    repo TEXT NOT NULL,
    instructions TEXT NOT NULL,
    backend TEXT NOT NULL,
    status TEXT NOT NULL,
    native_session_id TEXT,
    summary TEXT,
    blocker TEXT,
    proof TEXT,
    unverified INTEGER NOT NULL,
    nudged INTEGER NOT NULL,
    silent_flagged INTEGER NOT NULL,
    last_activity_at TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    signal_id INTEGER,
    pending_prompt TEXT,
    context TEXT,
    worktree TEXT
);
CREATE TABLE IF NOT EXISTS decisions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER,
    situation_id INTEGER,
    kind TEXT NOT NULL,
    kind_body TEXT NOT NULL,
    question TEXT NOT NULL,
    question_key TEXT NOT NULL,
    options TEXT NOT NULL,
    recommendation TEXT,
    recommendation_reason TEXT,
    context TEXT,
    choices TEXT NOT NULL DEFAULT '[]',
    asked TEXT NOT NULL DEFAULT '[]',
    answer TEXT,
    answered_by TEXT,
    reason TEXT,
    scope TEXT NOT NULL,
    priority TEXT NOT NULL,
    created_at TEXT NOT NULL,
    answered_at TEXT,
    held TEXT
);
CREATE INDEX IF NOT EXISTS decisions_key ON decisions (question_key);
CREATE TABLE IF NOT EXISTS cards (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    key TEXT UNIQUE,
    title TEXT NOT NULL,
    body TEXT,
    tone TEXT NOT NULL,
    task_id INTEGER,
    situation_id INTEGER,
    priority TEXT NOT NULL,
    links TEXT NOT NULL,
    facts TEXT NOT NULL DEFAULT '[]',
    actions TEXT NOT NULL DEFAULT '[]',
    checks TEXT NOT NULL DEFAULT '[]',
    visual TEXT,
    signal_id INTEGER,
    keep INTEGER NOT NULL DEFAULT 0,
    project TEXT,
    refs TEXT NOT NULL DEFAULT '[]',
    origin TEXT,
    reply TEXT,
    artifacts TEXT NOT NULL DEFAULT '[]',
    merged TEXT NOT NULL DEFAULT '[]',
    merged_into INTEGER,
    danger TEXT,
    made_by TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    dismissed_at TEXT
);
CREATE TABLE IF NOT EXISTS usage (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at TEXT NOT NULL,
    who TEXT NOT NULL,
    agent TEXT,
    task_id INTEGER,
    signal_id INTEGER,
    step TEXT NOT NULL,
    model TEXT NOT NULL,
    input_tokens INTEGER NOT NULL,
    output_tokens INTEGER NOT NULL,
    cache_read_tokens INTEGER NOT NULL,
    cache_write_tokens INTEGER NOT NULL,
    reasoning_tokens INTEGER NOT NULL,
    cost_usd REAL,
    duration_ms INTEGER,
    api_ms INTEGER,
    context_chars INTEGER,
    system1 INTEGER
);
CREATE INDEX IF NOT EXISTS usage_at ON usage (at);
CREATE TABLE IF NOT EXISTS attention (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at TEXT NOT NULL,
    kind TEXT NOT NULL,
    ms INTEGER NOT NULL,
    card_id INTEGER,
    task_id INTEGER,
    signal_id INTEGER,
    decision_id INTEGER,
    device TEXT
);
CREATE INDEX IF NOT EXISTS attention_at ON attention (at);
CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    text TEXT NOT NULL,
    created_at TEXT NOT NULL,
    signal_id INTEGER,
    visual TEXT
);
";

/// `MIGRATIONS[n]` takes a store from schema version `n + 1` to `n + 2` by adding a column
/// `(table, column, type)`. [`SCHEMA`] already has every column, so a table it just created
/// (one the old store didn't have) skips the step.
const MIGRATIONS: [(&str, &str, &str); 25] = [
    // 1 → 2: the raw log says which task an entry is about, so a task's trace is one query.
    ("raw_log", "task_id", "INTEGER"),
    // 2 → 3: a task remembers the message that started it, so the panel can show it under it.
    ("tasks", "signal_id", "INTEGER"),
    // 3 → 4, 4 → 5: cards carry facts to scan and next steps to tap.
    ("cards", "facts", "TEXT NOT NULL DEFAULT '[]'"),
    ("cards", "actions", "TEXT NOT NULL DEFAULT '[]'"),
    // 5 → 6: the lead's replies can show a visual (a tree, facts) instead of describing it.
    ("messages", "visual", "TEXT"),
    // 6 → 7: cards show the checks behind a result.
    ("cards", "checks", "TEXT NOT NULL DEFAULT '[]'"),
    // 7 → 8, 8 → 9: answers are cards: they can show a visual and say which message they answer.
    ("cards", "visual", "TEXT"),
    ("cards", "signal_id", "INTEGER"),
    // 9 → 10: a card can stay up after you act on it, when the lead says it's still critical.
    ("cards", "keep", "INTEGER NOT NULL DEFAULT 0"),
    // 10 → 11: a card says which project (or source) it's about.
    ("cards", "project", "TEXT"),
    // 11 → 12: a task remembers what its worker was asked, to ask again after usage ran out.
    ("tasks", "pending_prompt", "TEXT"),
    // 12 → 13, 13 → 14: a card shows the PRs and issues it's about, and the work it came up in.
    ("cards", "refs", "TEXT NOT NULL DEFAULT '[]'"),
    ("cards", "origin", "TEXT"),
    // 14 → 15 → 16 → 17: a decision says why it's needed and lays out its options, and keeps
    // what you asked about it.
    ("decisions", "context", "TEXT"),
    ("decisions", "choices", "TEXT NOT NULL DEFAULT '[]'"),
    ("decisions", "asked", "TEXT NOT NULL DEFAULT '[]'"),
    // 17 → 18: a card can carry a reply drafted for you to send (a Slack message).
    ("cards", "reply", "TEXT"),
    // 18 → 19: a card keeps what the work made for you to read (its write-up, files, pages).
    ("cards", "artifacts", "TEXT NOT NULL DEFAULT '[]'"),
    // 19 → 20 → 21: cards about the same thing fold into one: it lists them, and each says where
    // it went (shown again under its key, it stays folded).
    ("cards", "merged", "TEXT NOT NULL DEFAULT '[]'"),
    ("cards", "merged_into", "INTEGER"),
    // 21 → 22: a card that looks like an attack says why (it's in quarantine).
    ("cards", "danger", "TEXT"),
    // 22 → 23: a step says whether it only picked or sorted (a System-1 model could do it).
    ("usage", "system1", "INTEGER"),
    // 23 → 24: an answer you gave, held a few seconds so you can take it back.
    ("decisions", "held", "TEXT"),
    // 24 → 25: a task says which context it's in (critical contexts may use reserved usage).
    ("tasks", "context", "TEXT"),
    // 25 → 26: a task can have a git worktree of its own.
    ("tasks", "worktree", "TEXT"),
];

/// Indexes, created after migrations (they may use columns a migration adds).
const INDEXES: &str = r"
CREATE INDEX IF NOT EXISTS raw_log_task ON raw_log (task_id, seq);
CREATE INDEX IF NOT EXISTS raw_log_at ON raw_log (at);
CREATE INDEX IF NOT EXISTS raw_log_kind ON raw_log (kind, seq);
";

/// Timestamps are stored as RFC 3339 text with millisecond precision, always UTC.
pub fn ts(t: Time) -> String {
    t.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Which raw log entries to read.
#[derive(Debug, Clone, Default)]
pub struct LogQuery {
    /// Only entries after this sequence number.
    pub after: i64,
    pub task: Option<TaskId>,
    pub kinds: Vec<String>,
    /// At most this many, oldest first.
    pub limit: Option<u32>,
    /// The last `n` matching entries instead of the first (still oldest first).
    pub tail: Option<u32>,
}

/// A card to show. Rules give theirs a `key` (`task:3:done`), so showing it again updates the
/// one card instead of adding another.
#[derive(Debug, Clone, PartialEq)]
pub struct NewCard {
    pub key: Option<String>,
    pub title: String,
    pub body: Option<String>,
    pub tone: CardTone,
    pub task_id: Option<TaskId>,
    pub situation_id: Option<SituationId>,
    pub priority: Priority,
    pub links: Vec<String>,
    pub checks: Vec<Check>,
    pub facts: Vec<Fact>,
    pub actions: Vec<NextStep>,
    pub visual: Option<Visual>,
    /// The message of yours it answers.
    pub signal_id: Option<SignalId>,
    /// Stays up after you act on it.
    pub keep: bool,
    /// The project (or source) it's about.
    pub project: Option<String>,
    /// The PRs and issues it's about.
    pub refs: Vec<WorkRef>,
    /// The work it came up in, for a finding from that work.
    pub origin: Option<String>,
    /// A reply drafted for you to send.
    pub reply: Option<ReplyDraft>,
    /// What the work made for you to read or review.
    pub artifacts: Vec<Artifact>,
    pub by: CardBy,
}

/// Everything the spend report adds up (see [`Store::spend_data`]).
#[derive(Debug, Clone, Default)]
pub struct SpendData {
    pub steps: Vec<SpentStep>,
    pub attention: Vec<Attention>,
    /// Every task, to find a step's project and title.
    pub tasks: Vec<SpendTask>,
    /// Every card that's about a task or a message (folded ones left out).
    pub cards: Vec<SpendCard>,
    /// Every decision: whose it is, and how long it waited on you.
    pub decisions: Vec<SpendDecision>,
    /// The signals behind the steps: what started them.
    pub signals: Vec<SpendSignal>,
}

/// What started a step: a signal's kind (`slack_message`), and its place for a Slack message.
#[derive(Debug, Clone)]
pub struct SpendSignal {
    pub id: SignalId,
    pub kind: String,
    pub place: Option<String>,
}

/// One tool call a worker made, or its result (see [`Store::worker_tools`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerTool {
    pub task_id: TaskId,
    /// `Read`, `Bash`, `Agent`... (None for a result).
    pub name: Option<String>,
    /// What it was called on: the file, the command, the pattern, the URL or the query.
    pub target: Option<String>,
    /// A result that says the call failed.
    pub failed: bool,
}

/// One step, its models' rows added up.
#[derive(Debug, Clone)]
pub struct SpentStep {
    pub at: Time,
    pub who: String,
    pub task_id: Option<TaskId>,
    pub signal_id: Option<SignalId>,
    pub step: String,
    pub tokens: u64,
    pub cost_usd: f64,
    pub duration_ms: u64,
    pub system1: bool,
}

#[derive(Debug, Clone)]
pub struct SpendTask {
    pub id: TaskId,
    pub title: String,
    pub repo: String,
    pub signal_id: Option<SignalId>,
}

#[derive(Debug, Clone)]
pub struct SpendCard {
    pub id: CardId,
    pub title: String,
    pub task_id: Option<TaskId>,
    pub signal_id: Option<SignalId>,
    pub project: Option<String>,
    pub refs: Vec<WorkRef>,
}

#[derive(Debug, Clone)]
pub struct SpendDecision {
    pub id: DecisionId,
    pub task_id: Option<TaskId>,
    pub created_at: Time,
    pub answered_at: Option<Time>,
}

/// Who used a step's tokens, and for what: see [`Store::record_usage`].
#[derive(Debug, Clone)]
pub struct UsageOf {
    /// `lead` or `worker`.
    pub who: String,
    /// The worker's agent, or the account the lead thought with.
    pub agent: Option<String>,
    pub task_id: Option<TaskId>,
    pub signal_id: Option<SignalId>,
    /// What the step was for: the lead's trigger (`message`, `answer`, `recommend`), or `turn`.
    pub step: String,
    /// For the lead: how big the context it was given was, in characters.
    pub context_chars: Option<u64>,
    /// It only picked or sorted, so a fast classifier (a System-1 model) could have done it; None
    /// when that wasn't judged.
    pub system1: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct NewTask {
    pub situation_id: SituationId,
    pub title: String,
    pub repo: String,
    pub instructions: String,
    pub backend: String,
    /// The signal (usually a message of yours) whose handling started it.
    pub signal_id: Option<SignalId>,
    /// The context (Settings → Contexts) it's in, if the lead said.
    pub context: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewDecision {
    pub task_id: Option<TaskId>,
    pub situation_id: Option<SituationId>,
    pub kind: DecisionKind,
    pub question: String,
    /// Why it needs deciding: what happened, what caused it, what waits on it.
    pub context: Option<String>,
    pub options: Vec<String>,
    /// The options laid out (what each does, pros and cons).
    pub choices: Vec<Choice>,
    pub recommendation: Option<String>,
    pub recommendation_reason: Option<String>,
    pub scope: Scope,
    pub priority: Priority,
}

impl NewDecision {
    /// A P1 card about `task`, answerable once, with no recommendation yet.
    pub fn for_task(task: &Task, kind: DecisionKind, question: impl Into<String>, options: Vec<String>) -> NewDecision {
        NewDecision {
            task_id: Some(task.id),
            situation_id: Some(task.situation_id),
            kind,
            question: question.into(),
            context: None,
            options,
            choices: vec![],
            recommendation: None,
            recommendation_reason: None,
            scope: Scope::Once,
            priority: Priority::P1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DecisionAnswer {
    pub answer: String,
    pub answered_by: AnsweredBy,
    pub reason: Option<String>,
    pub scope: Scope,
}

// ---------- reading rows by column name ----------

/// One result row, read by column name so a reordered SELECT can't misread a field.
struct Record {
    names: Arc<HashMap<String, usize>>,
    values: Vec<Value>,
}

impl Record {
    fn value(&self, col: &str) -> Result<&Value> {
        self.names
            .get(col)
            .and_then(|i| self.values.get(*i))
            .ok_or_else(|| StoreError::Decode(format!("no column {col}")))
    }

    fn int(&self, col: &str) -> Result<i64> {
        match self.value(col)? {
            Value::Integer(v) => Ok(*v),
            other => Err(StoreError::Decode(format!("{col}: expected integer, got {other:?}"))),
        }
    }

    fn opt_int(&self, col: &str) -> Result<Option<i64>> {
        match self.value(col)? {
            Value::Null => Ok(None),
            _ => self.int(col).map(Some),
        }
    }

    fn real(&self, col: &str) -> Result<f64> {
        match self.value(col)? {
            Value::Real(v) => Ok(*v),
            #[expect(clippy::cast_precision_loss, reason = "sums of token counts and cents")]
            Value::Integer(v) => Ok(*v as f64),
            Value::Null => Ok(0.0),
            other => Err(StoreError::Decode(format!("{col}: expected a number, got {other:?}"))),
        }
    }

    fn bool(&self, col: &str) -> Result<bool> {
        Ok(self.int(col)? != 0)
    }

    fn text(&self, col: &str) -> Result<String> {
        match self.value(col)? {
            Value::Text(v) => Ok(v.clone()),
            other => Err(StoreError::Decode(format!("{col}: expected text, got {other:?}"))),
        }
    }

    fn opt_text(&self, col: &str) -> Result<Option<String>> {
        match self.value(col)? {
            Value::Null => Ok(None),
            _ => self.text(col).map(Some),
        }
    }

    fn time(&self, col: &str) -> Result<Time> {
        parse_ts(&self.text(col)?)
    }

    fn opt_time(&self, col: &str) -> Result<Option<Time>> {
        self.opt_text(col)?.map(|s| parse_ts(&s)).transpose()
    }

    fn json<T: DeserializeOwned>(&self, col: &str) -> Result<T> {
        Ok(serde_json::from_str(&self.text(col)?)?)
    }

    /// A column holding an enum's name (`Display`/`FromStr` via strum).
    fn parsed<T: std::str::FromStr>(&self, col: &str) -> Result<T> {
        let s = self.text(col)?;
        s.parse().map_err(|_| StoreError::Decode(format!("{col}: unknown value {s:?}")))
    }
}

fn parse_ts(s: &str) -> Result<Time> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| StoreError::Decode(format!("bad timestamp {s:?}: {e}")))
}

fn json<T: Serialize>(v: &T) -> Result<String> {
    Ok(serde_json::to_string(v)?)
}

async fn query(c: &Connection, sql: &str, params: impl turso::IntoParams) -> Result<Vec<Record>> {
    let mut rows = c.query(sql, params).await?;
    let names: Arc<HashMap<String, usize>> =
        Arc::new(rows.column_names().into_iter().enumerate().map(|(i, n)| (n, i)).collect());
    let mut out = Vec::new();
    while let Some(row) = rows.next().await? {
        let values = (0..row.column_count()).map(|i| row.get_value(i)).collect::<turso::Result<Vec<_>>>()?;
        out.push(Record { names: names.clone(), values });
    }
    Ok(out)
}

async fn query_one(c: &Connection, sql: &str, params: impl turso::IntoParams, what: &str) -> Result<Record> {
    query(c, sql, params).await?.into_iter().next().ok_or_else(|| StoreError::NotFound(what.to_string()))
}

/// Run `body` in a transaction: COMMIT on success, ROLLBACK on error.
async fn transaction<T>(c: &Connection, body: impl AsyncFnOnce(&Connection) -> Result<T>) -> Result<T> {
    c.execute("BEGIN", ()).await?;
    match body(c).await {
        Ok(v) => {
            c.execute("COMMIT", ()).await?;
            Ok(v)
        }
        Err(e) => {
            let _ = c.execute("ROLLBACK", ()).await;
            Err(e)
        }
    }
}

async fn append_log(c: &Connection, at: Time, kind: &str, task: Option<TaskId>, body: &impl Serialize) -> Result<i64> {
    query_one(
        c,
        "INSERT INTO raw_log (at, kind, body, task_id) VALUES (?1, ?2, ?3, ?4) RETURNING seq",
        params![ts(at), kind, json(body)?, task.map(TaskId::get)],
        "raw_log seq",
    )
    .await?
    .int("seq")
}

// ---------- decoding ----------

const SIGNAL_COLS: &str =
    "id, source, sender, body, priority, received_at, processed_at, task_id, situation_id, summary";
const SITUATION_COLS: &str = "id, title, status, understanding, priority, created_at, updated_at";
const TASK_COLS: &str = "id, situation_id, title, repo, instructions, backend, status, native_session_id, summary, \
     blocker, proof, unverified, nudged, silent_flagged, last_activity_at, created_at, updated_at, signal_id, \
     pending_prompt, context, worktree";
const DECISION_COLS: &str = "id, task_id, situation_id, kind_body, question, options, recommendation, \
     recommendation_reason, context, choices, asked, answer, answered_by, reason, scope, priority, created_at, \
     answered_at, held";
const CARD_COLS: &str = "id, title, body, tone, task_id, situation_id, priority, links, checks, facts, actions, visual, \
     signal_id, keep, project, refs, origin, reply, artifacts, merged, danger, made_by, created_at, updated_at";

/// Messages with what they reply to: the summary of the signal from you they were handling.
const MESSAGE_READ: &str = "SELECT m.id AS id, m.text AS text, m.created_at AS created_at, \
     m.signal_id AS signal_id, m.visual AS visual, s.summary AS reply_to \
     FROM messages m LEFT JOIN signals s ON s.id = m.signal_id AND s.source = 'me'";

fn signal_from(r: &Record) -> Result<Signal> {
    Ok(Signal {
        id: SignalId(r.int("id")?),
        source: r.parsed("source")?,
        sender: r.text("sender")?,
        kind: r.json("body")?,
        priority: r.parsed("priority")?,
        received_at: r.time("received_at")?,
        processed_at: r.opt_time("processed_at")?,
        task_id: r.opt_int("task_id")?.map(TaskId),
        situation_id: r.opt_int("situation_id")?.map(SituationId),
        summary: r.text("summary")?,
    })
}

fn situation_from(r: &Record) -> Result<Situation> {
    Ok(Situation {
        id: SituationId(r.int("id")?),
        title: r.text("title")?,
        status: r.parsed("status")?,
        understanding: r.text("understanding")?,
        priority: r.parsed("priority")?,
        created_at: r.time("created_at")?,
        updated_at: r.time("updated_at")?,
    })
}

fn task_from(r: &Record) -> Result<Task> {
    Ok(Task {
        id: TaskId(r.int("id")?),
        situation_id: SituationId(r.int("situation_id")?),
        title: r.text("title")?,
        repo: r.text("repo")?,
        instructions: r.text("instructions")?,
        backend: r.text("backend")?,
        status: r.parsed("status")?,
        native_session_id: r.opt_text("native_session_id")?,
        summary: r.opt_text("summary")?,
        blocker: r.opt_text("blocker")?,
        proof: r.opt_text("proof")?,
        unverified: r.bool("unverified")?,
        nudged: r.bool("nudged")?,
        silent_flagged: r.bool("silent_flagged")?,
        last_activity_at: r.time("last_activity_at")?,
        created_at: r.time("created_at")?,
        updated_at: r.time("updated_at")?,
        signal_id: r.opt_int("signal_id")?.map(SignalId),
        pending_prompt: r.opt_text("pending_prompt")?,
        context: r.opt_text("context")?,
        worktree: r.opt_text("worktree")?.and_then(|v| serde_json::from_str(&v).ok()),
    })
}

/// Write `card` over card `id`, and show it again if it was put away.
async fn rewrite_card(c: &Connection, id: CardId, card: &NewCard, at: Time) -> Result<Card> {
    let sql = format!(
        "UPDATE cards SET title = ?1, body = ?2, tone = ?3, priority = ?4, links = ?5, checks = ?6, \
         facts = ?7, actions = ?8, visual = ?9, keep = ?10, project = ?11, updated_at = ?12, \
         refs = ?14, origin = ?15, artifacts = ?17, task_id = COALESCE(?18, task_id), dismissed_at = NULL, \
         reply = CASE WHEN json_extract(reply, '$.sends_at') IS NOT NULL THEN reply ELSE ?16 END \
         WHERE id = ?13 RETURNING {CARD_COLS}"
    );
    let row = query_one(
        c,
        &sql,
        params![
            card.title.as_str(),
            card.body.clone(),
            card.tone.as_str(),
            card.priority.as_str(),
            json(&card.links)?,
            json(&card.checks)?,
            json(&card.facts)?,
            json(&card.actions)?,
            card.visual.as_ref().map(json).transpose()?,
            i64::from(card.keep),
            card.project.clone(),
            ts(at),
            id.get(),
            json(&card.refs)?,
            card.origin.clone(),
            card.reply.as_ref().map(json).transpose()?,
            json(&card.artifacts)?,
            card.task_id.map(TaskId::get)
        ],
        &id.to_string(),
    )
    .await?;
    card_from(&row)
}

fn card_from(r: &Record) -> Result<Card> {
    Ok(Card {
        id: CardId(r.int("id")?),
        title: r.text("title")?,
        body: r.opt_text("body")?,
        tone: r.parsed("tone")?,
        task_id: r.opt_int("task_id")?.map(TaskId),
        situation_id: r.opt_int("situation_id")?.map(SituationId),
        priority: r.parsed("priority")?,
        links: r.json("links")?,
        checks: r.json("checks")?,
        facts: r.json("facts")?,
        actions: r.json("actions")?,
        visual: r.opt_text("visual")?.map(|v| serde_json::from_str(&v)).transpose()?,
        signal_id: r.opt_int("signal_id")?.map(SignalId),
        keep: r.int("keep")? != 0,
        project: r.opt_text("project")?,
        refs: r.json("refs")?,
        origin: r.opt_text("origin")?,
        reply: r.opt_text("reply")?.map(|v| serde_json::from_str(&v)).transpose()?,
        artifacts: r.json("artifacts")?,
        source: None,
        space: None,
        merged: r.json("merged")?,
        danger: r.opt_text("danger")?,
        by: r.parsed("made_by")?,
        created_at: r.time("created_at")?,
        updated_at: r.time("updated_at")?,
    })
}

fn decision_from(r: &Record) -> Result<Decision> {
    Ok(Decision {
        id: DecisionId(r.int("id")?),
        task_id: r.opt_int("task_id")?.map(TaskId),
        situation_id: r.opt_int("situation_id")?.map(SituationId),
        kind: r.json("kind_body")?,
        question: r.text("question")?,
        context: r.opt_text("context")?,
        options: r.json("options")?,
        choices: r.json("choices")?,
        recommendation: r.opt_text("recommendation")?,
        recommendation_reason: r.opt_text("recommendation_reason")?,
        asked: r.json("asked")?,
        answer: r.opt_text("answer")?,
        answered_by: r.opt_text("answered_by")?.map(|_| r.parsed("answered_by")).transpose()?,
        reason: r.opt_text("reason")?,
        scope: r.parsed("scope")?,
        priority: r.parsed("priority")?,
        created_at: r.time("created_at")?,
        answered_at: r.opt_time("answered_at")?,
        held: r.opt_text("held")?.map(|h| serde_json::from_str(&h)).transpose()?,
    })
}

fn message_from(r: &Record) -> Result<LeadMessage> {
    Ok(LeadMessage {
        id: MessageId(r.int("id")?),
        text: r.text("text")?,
        created_at: r.time("created_at")?,
        signal_id: r.opt_int("signal_id")?.map(SignalId),
        reply_to: r.opt_text("reply_to")?,
        visual: r.opt_text("visual")?.map(|v| serde_json::from_str(&v)).transpose()?,
    })
}

fn all<T>(rows: &[Record], f: impl Fn(&Record) -> Result<T>) -> Result<Vec<T>> {
    rows.iter().map(f).collect()
}

// ---------- statements shared by several operations ----------

async fn insert_signal_in(c: &Connection, s: &NewSignal, at: Time) -> Result<Signal> {
    let row = query_one(
        c,
        &format!(
            "INSERT INTO signals (source, sender, kind, body, priority, received_at, task_id, situation_id, summary) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) RETURNING {SIGNAL_COLS}"
        ),
        params![
            s.source.as_str(),
            s.sender.as_str(),
            s.kind.name(),
            json(&s.kind)?,
            s.priority.as_str(),
            ts(at),
            s.task_id.map(TaskId::get),
            s.situation_id.map(SituationId::get),
            s.summary.as_str()
        ],
        "inserted signal",
    )
    .await?;
    let signal = signal_from(&row)?;
    append_log(c, at, "signal", signal.task_id, &signal).await?;
    Ok(signal)
}

async fn insert_decision_in(c: &Connection, d: &NewDecision, at: Time) -> Result<Decision> {
    let row = query_one(
        c,
        &format!(
            "INSERT INTO decisions (task_id, situation_id, kind, kind_body, question, question_key, options, \
             recommendation, recommendation_reason, scope, priority, created_at, context, choices) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14) RETURNING {DECISION_COLS}"
        ),
        params![
            d.task_id.map(TaskId::get),
            d.situation_id.map(SituationId::get),
            d.kind.name(),
            json(&d.kind)?,
            d.question.as_str(),
            question_key(&d.question),
            json(&d.options)?,
            d.recommendation.clone(),
            d.recommendation_reason.clone(),
            d.scope.as_str(),
            d.priority.as_str(),
            ts(at),
            d.context.clone(),
            json(&d.choices)?
        ],
        "inserted decision",
    )
    .await?;
    let decision = decision_from(&row)?;
    append_log(c, at, "decision_created", decision.task_id, &decision).await?;
    Ok(decision)
}

async fn answer_decision_in(c: &Connection, id: DecisionId, a: &DecisionAnswer, at: Time) -> Result<Decision> {
    let changed = c
        .execute(
            "UPDATE decisions SET answer = ?1, answered_by = ?2, reason = ?3, scope = ?4, answered_at = ?5, \
             held = NULL WHERE id = ?6 AND answer IS NULL",
            params![a.answer.as_str(), a.answered_by.as_str(), a.reason.clone(), a.scope.as_str(), ts(at), id.get()],
        )
        .await?;
    let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE id = ?1");
    let row = query_one(c, &sql, params![id.get()], &id.to_string()).await?;
    if changed == 0 {
        return Err(StoreError::AlreadyAnswered(id));
    }
    let decision = decision_from(&row)?;
    append_log(c, at, "decision_answered", decision.task_id, &decision).await?;
    Ok(decision)
}

/// Cheap to clone; all clones share one connection.
#[derive(Clone)]
pub struct Store {
    conn: Arc<tokio::sync::Mutex<Connection>>,
    // Keeps the database alive as long as any connection handle.
    _db: Arc<turso::Database>,
}

impl Store {
    /// Open (or create) the store at `path`.
    pub async fn open(path: impl AsRef<Path>) -> Result<Store> {
        let path = path.as_ref().to_str().ok_or_else(|| StoreError::Decode("the store path must be UTF-8".into()))?;
        let db = turso::Builder::new_local(path).build().await?;
        let conn = db.connect()?;
        conn.execute_batch(SCHEMA).await?;
        let store = Store { conn: Arc::new(tokio::sync::Mutex::new(conn)), _db: Arc::new(db) };
        store.migrate().await?;
        store.with(|c| Box::pin(async move { Ok(c.execute_batch(INDEXES).await?) })).await?;
        Ok(store)
    }

    /// Bring an older store up to [`SCHEMA_VERSION`], one migration per transaction.
    async fn migrate(&self) -> Result<()> {
        let Some(found) = self.meta("schema_version").await? else {
            return self.set_meta("schema_version", &SCHEMA_VERSION.to_string()).await;
        };
        let version: i64 =
            found.parse().map_err(|_| StoreError::SchemaVersion { found: found.clone(), expected: SCHEMA_VERSION })?;
        if !(1..=SCHEMA_VERSION).contains(&version) {
            return Err(StoreError::SchemaVersion { found, expected: SCHEMA_VERSION });
        }
        for (from, (table, column, kind)) in (version..SCHEMA_VERSION).map(|v| (v, MIGRATIONS[(v - 1) as usize])) {
            self.with(move |c| {
                Box::pin(async move {
                    transaction(c, async |c| {
                        let columns = query(c, &format!("PRAGMA table_info({table})"), ()).await?;
                        let has = columns.iter().any(|r| r.text("name").is_ok_and(|n| n == column));
                        if !has {
                            c.execute(&format!("ALTER TABLE {table} ADD COLUMN {column} {kind}"), ()).await?;
                        }
                        c.execute(
                            "UPDATE meta SET value = ?1 WHERE key = 'schema_version'",
                            params![(from + 1).to_string()],
                        )
                        .await?;
                        Ok(())
                    })
                    .await
                })
            })
            .await?;
        }
        Ok(())
    }

    /// A private in-memory store, for tests.
    pub async fn in_memory() -> Result<Store> {
        Store::open(":memory:").await
    }

    /// Run `f` on the connection in its own task, so the caller being cancelled can't cut it
    /// short. A transaction left open by a panicking task is rolled back first.
    async fn with<T, F>(&self, f: F) -> Result<T>
    where
        T: Send + 'static,
        F: for<'c> FnOnce(&'c Connection) -> BoxFuture<'c, Result<T>> + Send + 'static,
    {
        let conn = self.conn.clone();
        tokio::spawn(async move {
            let c = conn.lock().await;
            if !c.is_autocommit()? {
                c.execute("ROLLBACK", ()).await?;
            }
            f(&c).await
        })
        .await?
    }

    pub async fn meta(&self, key: &str) -> Result<Option<String>> {
        let key = key.to_string();
        self.with(move |c| {
            Box::pin(async move {
                query(c, "SELECT value FROM meta WHERE key = ?1", params![key])
                    .await?
                    .first()
                    .map(|r| r.text("value"))
                    .transpose()
            })
        })
        .await
    }

    /// Agents out of usage, as last saved.
    pub async fn usage_limits(&self) -> Result<Vec<UsageLimit>> {
        Ok(self.meta("usage_limits").await?.and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default())
    }

    pub async fn set_usage_limits(&self, limits: &[UsageLimit]) -> Result<()> {
        self.set_meta("usage_limits", &serde_json::to_string(limits).unwrap_or_else(|_| "[]".into())).await
    }

    pub async fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        let (key, value) = (key.to_string(), value.to_string());
        self.with(move |c| {
            Box::pin(async move {
                c.execute(
                    "INSERT INTO meta (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                    params![key, value],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    // ---------- raw log ----------

    /// Append an event to the raw log, about `task` if given. Entries are never edited; only
    /// [`Store::prune_log`] removes old ones.
    pub async fn append_log(
        &self,
        at: Time,
        kind: &str,
        task: Option<TaskId>,
        body: &serde_json::Value,
    ) -> Result<i64> {
        let (kind, body) = (kind.to_string(), body.clone());
        self.with(move |c| Box::pin(async move { append_log(c, at, &kind, task, &body).await })).await
    }

    /// Every entry after `after_seq`, oldest first.
    pub async fn log_since(&self, after_seq: i64) -> Result<Vec<LogEntry>> {
        self.log(&LogQuery { after: after_seq, ..LogQuery::default() }).await
    }

    pub async fn log(&self, q: &LogQuery) -> Result<Vec<LogEntry>> {
        let q = q.clone();
        self.with(move |c| {
            Box::pin(async move {
                let mut sql = String::from("SELECT seq, at, kind, body, task_id FROM raw_log WHERE seq > ?1");
                let mut args = vec![Value::Integer(q.after)];
                if let Some(task) = q.task {
                    args.push(Value::Integer(task.get()));
                    sql.push_str(&format!(" AND task_id = ?{}", args.len()));
                }
                if !q.kinds.is_empty() {
                    let marks: Vec<String> = q
                        .kinds
                        .iter()
                        .map(|k| {
                            args.push(Value::Text(k.clone()));
                            format!("?{}", args.len())
                        })
                        .collect();
                    sql.push_str(&format!(" AND kind IN ({})", marks.join(", ")));
                }
                let (order, n) = match (q.tail, q.limit) {
                    (Some(n), _) => ("DESC", Some(n)),
                    (None, n) => ("ASC", n),
                };
                sql.push_str(&format!(" ORDER BY seq {order}"));
                if let Some(n) = n {
                    args.push(Value::Integer(i64::from(n)));
                    sql.push_str(&format!(" LIMIT ?{}", args.len()));
                }
                let mut entries = all(&query(c, &sql, args).await?, |r| {
                    Ok(LogEntry {
                        seq: r.int("seq")?,
                        at: r.time("at")?,
                        kind: r.text("kind")?,
                        task_id: r.opt_int("task_id")?.map(TaskId),
                        body: r.json("body")?,
                    })
                })?;
                if q.tail.is_some() {
                    entries.reverse();
                }
                Ok(entries)
            })
        })
        .await
    }

    // ---------- usage ----------

    /// What one step used: a row per model. Kept for good (it's small), unlike the raw log.
    pub async fn record_usage(&self, of: &UsageOf, used: &StepUse, at: Time) -> Result<()> {
        let (of, used) = (of.clone(), used.clone());
        self.with(move |c| {
            Box::pin(async move {
                for m in &used.models {
                    let n = |v: u64| i64::try_from(v).unwrap_or(i64::MAX);
                    c.execute(
                        "INSERT INTO usage (at, who, agent, task_id, signal_id, step, model, input_tokens, \
                         output_tokens, cache_read_tokens, cache_write_tokens, reasoning_tokens, cost_usd, \
                         duration_ms, api_ms, context_chars, system1) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                        params![
                            ts(at),
                            of.who.as_str(),
                            of.agent.clone(),
                            of.task_id.map(TaskId::get),
                            of.signal_id.map(SignalId::get),
                            of.step.as_str(),
                            m.model.as_str(),
                            n(m.input_tokens),
                            n(m.output_tokens),
                            n(m.cache_read_tokens),
                            n(m.cache_write_tokens),
                            n(m.reasoning_tokens),
                            m.cost_usd,
                            used.duration_ms.map(n),
                            used.api_ms.map(n),
                            of.context_chars.map(n),
                            of.system1.map(i64::from)
                        ],
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    /// Usage since `since`: totals per who, agent and model, and the `top` tasks that cost most.
    pub async fn usage_report(&self, since: Time, top: u32) -> Result<UsageReport> {
        self.with(move |c| {
            Box::pin(async move {
                let rows = query(
                    c,
                    "SELECT who, agent, model, COUNT(*) AS steps, SUM(input_tokens) AS input, \
                     SUM(output_tokens) AS output, SUM(cache_read_tokens) AS cache_read, \
                     SUM(cache_write_tokens) AS cache_write, SUM(reasoning_tokens) AS reasoning, \
                     SUM(COALESCE(cost_usd, 0)) AS cost, SUM(cost_usd IS NULL) AS unpriced \
                     FROM usage WHERE at >= ?1 GROUP BY who, agent, model ORDER BY cost DESC, steps DESC",
                    params![ts(since)],
                )
                .await?;
                let u = |r: &Record, col: &str| r.int(col).map(|v| u64::try_from(v).unwrap_or(0));
                let totals = all(&rows, |r| {
                    Ok(UsageTotal {
                        who: r.text("who")?,
                        agent: r.opt_text("agent")?,
                        model: r.text("model")?,
                        steps: u(r, "steps")?,
                        input_tokens: u(r, "input")?,
                        output_tokens: u(r, "output")?,
                        cache_read_tokens: u(r, "cache_read")?,
                        cache_write_tokens: u(r, "cache_write")?,
                        reasoning_tokens: u(r, "reasoning")?,
                        cost_usd: r.real("cost")?,
                        unpriced_steps: u(r, "unpriced")?,
                    })
                })?;
                let rows = query(
                    c,
                    "SELECT u.task_id AS task_id, COALESCE(t.title, '') AS title, COUNT(DISTINCT u.at) AS turns, \
                     SUM(u.input_tokens + u.output_tokens + u.cache_read_tokens + u.cache_write_tokens) AS tokens, \
                     SUM(COALESCE(u.cost_usd, 0)) AS cost \
                     FROM usage u LEFT JOIN tasks t ON t.id = u.task_id \
                     WHERE u.at >= ?1 AND u.task_id IS NOT NULL AND u.who = 'worker' \
                     GROUP BY u.task_id ORDER BY cost DESC, tokens DESC LIMIT ?2",
                    params![ts(since), i64::from(top)],
                )
                .await?;
                let tasks = all(&rows, |r| {
                    Ok(TaskUse {
                        task_id: TaskId(r.int("task_id")?),
                        title: r.text("title")?,
                        turns: u(r, "turns")?,
                        tokens: u(r, "tokens")?,
                        cost_usd: r.real("cost")?,
                    })
                })?;
                Ok(UsageReport { since, totals, tasks })
            })
        })
        .await
    }

    /// Time you spent on something, as the app saw it.
    pub async fn record_attention(&self, a: &Attention, at: Time) -> Result<()> {
        let a = a.clone();
        self.with(move |c| {
            Box::pin(async move {
                c.execute(
                    "INSERT INTO attention (at, kind, ms, card_id, task_id, signal_id, decision_id, device) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        ts(at),
                        a.kind.to_string(),
                        i64::try_from(a.ms).unwrap_or(i64::MAX),
                        a.card_id.map(CardId::get),
                        a.task_id.map(TaskId::get),
                        a.signal_id.map(SignalId::get),
                        a.decision_id.map(DecisionId::get),
                        a.device
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// The steps and the time you spent since `since`, and the tasks, cards and decisions to
    /// tell what they were for.
    pub async fn spend_data(&self, since: Time) -> Result<SpendData> {
        self.with(move |c| {
            Box::pin(async move {
                let u = |v: i64| u64::try_from(v).unwrap_or(0);
                let rows = query(
                    c,
                    "SELECT at, who, task_id, signal_id, step, \
                     SUM(input_tokens + output_tokens + cache_read_tokens + cache_write_tokens) AS tokens, \
                     SUM(COALESCE(cost_usd, 0)) AS cost, MAX(COALESCE(duration_ms, 0)) AS ms, \
                     MAX(COALESCE(system1, 0)) AS system1 \
                     FROM usage WHERE at >= ?1 GROUP BY at, who, task_id, signal_id, step ORDER BY at",
                    params![ts(since)],
                )
                .await?;
                let steps = all(&rows, |r| {
                    Ok(SpentStep {
                        at: r.time("at")?,
                        who: r.text("who")?,
                        task_id: r.opt_int("task_id")?.map(TaskId),
                        signal_id: r.opt_int("signal_id")?.map(SignalId),
                        step: r.text("step")?,
                        tokens: u(r.int("tokens")?),
                        cost_usd: r.real("cost")?,
                        duration_ms: u(r.int("ms")?),
                        system1: r.bool("system1")?,
                    })
                })?;
                let rows = query(
                    c,
                    "SELECT kind, ms, card_id, task_id, signal_id, decision_id, device FROM attention \
                     WHERE at >= ?1 ORDER BY at",
                    params![ts(since)],
                )
                .await?;
                let attention = all(&rows, |r| {
                    Ok(Attention {
                        kind: r.parsed::<AttentionKind>("kind")?,
                        ms: u(r.int("ms")?),
                        card_id: r.opt_int("card_id")?.map(CardId),
                        task_id: r.opt_int("task_id")?.map(TaskId),
                        signal_id: r.opt_int("signal_id")?.map(SignalId),
                        decision_id: r.opt_int("decision_id")?.map(DecisionId),
                        device: r.opt_text("device")?,
                    })
                })?;
                let rows = query(c, "SELECT id, title, repo, signal_id FROM tasks", ()).await?;
                let tasks = all(&rows, |r| {
                    Ok(SpendTask {
                        id: TaskId(r.int("id")?),
                        title: r.text("title")?,
                        repo: r.text("repo")?,
                        signal_id: r.opt_int("signal_id")?.map(SignalId),
                    })
                })?;
                let rows = query(
                    c,
                    "SELECT id, title, task_id, signal_id, project, refs FROM cards \
                     WHERE merged_into IS NULL AND (task_id IS NOT NULL OR signal_id IS NOT NULL)",
                    (),
                )
                .await?;
                let cards = all(&rows, |r| {
                    Ok(SpendCard {
                        id: CardId(r.int("id")?),
                        title: r.text("title")?,
                        task_id: r.opt_int("task_id")?.map(TaskId),
                        signal_id: r.opt_int("signal_id")?.map(SignalId),
                        project: r.opt_text("project")?,
                        refs: r.json("refs")?,
                    })
                })?;
                let rows = query(c, "SELECT id, task_id, created_at, answered_at FROM decisions", ()).await?;
                let decisions = all(&rows, |r| {
                    Ok(SpendDecision {
                        id: DecisionId(r.int("id")?),
                        task_id: r.opt_int("task_id")?.map(TaskId),
                        created_at: r.time("created_at")?,
                        answered_at: r.opt_time("answered_at")?,
                    })
                })?;
                let rows = query(
                    c,
                    "SELECT id, kind, json_extract(body, '$.message.place') AS place FROM signals \
                     WHERE id IN (SELECT signal_id FROM usage WHERE at >= ?1)",
                    params![ts(since)],
                )
                .await?;
                let signals = all(&rows, |r| {
                    Ok(SpendSignal { id: SignalId(r.int("id")?), kind: r.text("kind")?, place: r.opt_text("place")? })
                })?;
                Ok(SpendData { steps, attention, tasks, cards, decisions, signals })
            })
        })
        .await
    }

    /// The tool calls `tasks`' workers made since `since`, and the results that failed, in order:
    /// to see why a task cost what it did.
    pub async fn worker_tools(&self, since: Time, tasks: &[TaskId]) -> Result<Vec<WorkerTool>> {
        if tasks.is_empty() {
            return Ok(vec![]);
        }
        let ids = tasks.iter().map(|t| t.get().to_string()).collect::<Vec<_>>().join(",");
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "SELECT task_id, json_extract(body, '$.event.kind') AS k, json_extract(body, '$.event.name') AS name, \
                     COALESCE(json_extract(body, '$.event.input.file_path'), json_extract(body, '$.event.input.command'), \
                     json_extract(body, '$.event.input.pattern'), json_extract(body, '$.event.input.url'), \
                     json_extract(body, '$.event.input.query'), json_extract(body, '$.event.input.description')) AS target, \
                     COALESCE(json_extract(body, '$.event.is_error'), 0) AS failed \
                     FROM raw_log WHERE kind = 'worker_event' AND task_id IN ({ids}) AND at >= ?1 \
                     AND json_extract(body, '$.event.type') = 'activity' \
                     AND json_extract(body, '$.event.kind') IN ('tool_use', 'tool_result') ORDER BY seq"
                );
                let rows = query(c, &sql, params![ts(since)]).await?;
                let mut out = all(&rows, |r| {
                    let k = r.text("k")?;
                    Ok(WorkerTool {
                        task_id: TaskId(r.int("task_id")?),
                        name: if k == "tool_use" { r.opt_text("name")? } else { None },
                        target: r.opt_text("target")?,
                        failed: k == "tool_result" && r.int("failed")? != 0,
                    })
                })?;
                // A result that went fine says nothing more.
                out.retain(|t| t.name.is_some() || t.failed);
                Ok(out)
            })
        })
        .await
    }

    /// Remove log entries from before `before`. Returns how many went.
    pub async fn prune_log(&self, before: Time) -> Result<u64> {
        self.with(move |c| {
            Box::pin(async move { Ok(c.execute("DELETE FROM raw_log WHERE at < ?1", params![ts(before)]).await?) })
        })
        .await
    }

    // ---------- cards ----------

    /// Show a card: a new one, or, for a key already used, the same card updated and shown again
    /// even if it was dismissed.
    pub async fn show_card(&self, card: &NewCard, at: Time) -> Result<Card> {
        self.write_card(card, at, true).await.map(|c| c.expect("an upsert always returns the row"))
    }

    /// Show a card once per key: if one with this key exists (shown or dismissed), leave it alone.
    /// `None` when it already existed.
    pub async fn ensure_card(&self, card: &NewCard, at: Time) -> Result<Option<Card>> {
        self.write_card(card, at, false).await
    }

    async fn write_card(&self, card: &NewCard, at: Time, update: bool) -> Result<Option<Card>> {
        let card = card.clone();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let on_conflict = if update {
                        "ON CONFLICT (key) DO UPDATE SET title = excluded.title, body = excluded.body, \
                         tone = excluded.tone, priority = excluded.priority, links = excluded.links, \
                         checks = excluded.checks, facts = excluded.facts, actions = excluded.actions, \
                         visual = excluded.visual, keep = excluded.keep, project = excluded.project, \
                         refs = excluded.refs, origin = excluded.origin, reply = excluded.reply, \
                         artifacts = excluded.artifacts, updated_at = excluded.updated_at, \
                         dismissed_at = CASE WHEN cards.merged_into IS NULL THEN NULL ELSE cards.dismissed_at END"
                    } else {
                        "ON CONFLICT (key) DO NOTHING"
                    };
                    let sql = format!(
                        "INSERT INTO cards (key, title, body, tone, task_id, situation_id, priority, links, checks, \
                         facts, actions, visual, signal_id, keep, project, made_by, created_at, updated_at, refs, \
                         origin, reply, artifacts) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?17, ?18, \
                         ?19, ?20, ?21) \
                         {on_conflict} \
                         RETURNING {CARD_COLS}"
                    );
                    let rows = query(
                        c,
                        &sql,
                        params![
                            card.key.clone(),
                            card.title.as_str(),
                            card.body.clone(),
                            card.tone.as_str(),
                            card.task_id.map(TaskId::get),
                            card.situation_id.map(SituationId::get),
                            card.priority.as_str(),
                            json(&card.links)?,
                            json(&card.checks)?,
                            json(&card.facts)?,
                            json(&card.actions)?,
                            card.visual.as_ref().map(json).transpose()?,
                            card.signal_id.map(SignalId::get),
                            i64::from(card.keep),
                            card.project.clone(),
                            card.by.as_str(),
                            ts(at),
                            json(&card.refs)?,
                            card.origin.clone(),
                            card.reply.as_ref().map(json).transpose()?,
                            json(&card.artifacts)?
                        ],
                    )
                    .await?;
                    let Some(row) = rows.first() else { return Ok(None) };
                    let shown = card_from(row)?;
                    append_log(c, at, "card_shown", shown.task_id, &shown).await?;
                    Ok(Some(shown))
                })
                .await
            })
        })
        .await
    }

    /// Change a card the lead put up (and show it again if it was dismissed).
    pub async fn update_card(&self, id: CardId, card: &NewCard, at: Time) -> Result<Card> {
        let card = card.clone();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let shown = rewrite_card(c, id, &card, at).await?;
                    append_log(c, at, "card_shown", shown.task_id, &shown).await?;
                    Ok(shown)
                })
                .await
            })
        })
        .await
    }

    /// Fold cards about the same thing into one: card `into` becomes `card` and lists `merged`
    /// (what it gathered), and each of `from` is put away, folded into it (shown again under its
    /// key, it stays folded).
    pub async fn merge_cards(
        &self,
        into: CardId,
        card: &NewCard,
        merged: &[MergedCard],
        from: &[CardId],
        at: Time,
    ) -> Result<Card> {
        let card = card.clone();
        let merged = merged.to_vec();
        let from = from.to_vec();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    rewrite_card(c, into, &card, at).await?;
                    let sql = format!("UPDATE cards SET merged = ?1 WHERE id = ?2 RETURNING {CARD_COLS}");
                    let shown = card_from(&query_one(c, &sql, params![json(&merged)?, into.get()], "card").await?)?;
                    for id in &from {
                        query_one(
                            c,
                            "UPDATE cards SET merged_into = ?1, dismissed_at = COALESCE(dismissed_at, ?2) WHERE id = ?3 \
                             RETURNING id",
                            params![into.get(), ts(at), id.get()],
                            &id.to_string(),
                        )
                        .await?;
                    }
                    append_log(c, at, "cards_merged", shown.task_id, &json!({"into": into, "from": from, "card": shown}))
                        .await?;
                    Ok(shown)
                })
                .await
            })
        })
        .await
    }

    /// Record that card `id`'s reply went out as `text`, and put the card away.
    pub async fn reply_sent(&self, id: CardId, text: &str, at: Time) -> Result<Card> {
        let text = text.to_string();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let sql = format!("SELECT {CARD_COLS} FROM cards WHERE id = ?1");
                    let card = card_from(&query_one(c, &sql, params![id.get()], &id.to_string()).await?)?;
                    let Some(mut reply) = card.reply else {
                        return Err(StoreError::NotFound(format!("a reply on {id}")));
                    };
                    reply.draft = text;
                    reply.sent_at = Some(at);
                    // Out: no longer on its way, or failing.
                    reply.edited = None;
                    reply.sends_at = None;
                    reply.failed = None;
                    let sql = format!(
                        "UPDATE cards SET reply = ?1, dismissed_at = COALESCE(dismissed_at, ?2) WHERE id = ?3 \
                         RETURNING {CARD_COLS}"
                    );
                    let card = card_from(&query_one(c, &sql, params![json(&reply)?, ts(at), id.get()], "card").await?)?;
                    append_log(c, at, "reply_sent", card.task_id, &json!({"card": card.id, "reply": reply})).await?;
                    Ok(card)
                })
                .await
            })
        })
        .await
    }

    /// Card `id`'s reply is now `reply` (you sent it and it's on its way, undid that, or it didn't
    /// go out), logged as `what`. Nothing else about the card changes.
    pub async fn set_reply(&self, id: CardId, reply: &ReplyDraft, what: &'static str, at: Time) -> Result<Card> {
        let reply = reply.clone();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let sql = format!("UPDATE cards SET reply = ?1 WHERE id = ?2 RETURNING {CARD_COLS}");
                    let card =
                        card_from(&query_one(c, &sql, params![json(&reply)?, id.get()], &id.to_string()).await?)?;
                    append_log(c, at, what, card.task_id, &json!({"card": card.id, "reply": reply})).await?;
                    Ok(card)
                })
                .await
            })
        })
        .await
    }

    /// Put card `id` in `project` (you moved it).
    pub async fn set_card_project(&self, id: CardId, project: &str, at: Time) -> Result<Card> {
        let project = project.to_string();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let sql =
                        format!("UPDATE cards SET project = ?1, updated_at = ?2 WHERE id = ?3 RETURNING {CARD_COLS}");
                    let card = card_from(
                        &query_one(c, &sql, params![project.clone(), ts(at), id.get()], &id.to_string()).await?,
                    )?;
                    append_log(c, at, "card_moved", card.task_id, &json!({"card": card.id, "project": project}))
                        .await?;
                    Ok(card)
                })
                .await
            })
        })
        .await
    }

    /// Set what card `id`'s work made for you to read.
    pub async fn set_card_artifacts(&self, id: CardId, artifacts: &[Artifact]) -> Result<()> {
        let artifacts = json(&artifacts)?;
        self.with(move |c| {
            Box::pin(async move {
                c.execute("UPDATE cards SET artifacts = ?1 WHERE id = ?2", params![artifacts, id.get()]).await?;
                Ok(())
            })
        })
        .await
    }

    /// Put a card away. Dismissing one that's already dismissed is fine.
    pub async fn dismiss_card(&self, id: CardId, at: Time) -> Result<Card> {
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let sql = format!(
                        "UPDATE cards SET dismissed_at = COALESCE(dismissed_at, ?1) WHERE id = ?2 RETURNING {CARD_COLS}"
                    );
                    let card = card_from(&query_one(c, &sql, params![ts(at), id.get()], &id.to_string()).await?)?;
                    append_log(c, at, "card_dismissed", card.task_id, &json!({"card": card.id, "title": card.title}))
                        .await?;
                    Ok(card)
                })
                .await
            })
        })
        .await
    }

    /// Mark card `id` as looking like an attack, saying why (it goes to quarantine), or, with
    /// `None`, as not one after all.
    pub async fn set_card_danger(&self, id: CardId, danger: Option<&str>, at: Time) -> Result<Card> {
        let danger = danger.map(str::to_string);
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("UPDATE cards SET danger = ?1, updated_at = ?2 WHERE id = ?3 RETURNING {CARD_COLS}");
                card_from(&query_one(c, &sql, params![danger, ts(at), id.get()], &id.to_string()).await?)
            })
        })
        .await
    }

    /// Put away the shown card with `key`, if there is one.
    pub async fn dismiss_card_key(&self, key: &str, at: Time) -> Result<Option<Card>> {
        let key = key.to_string();
        let id = self
            .with(move |c| {
                Box::pin(async move {
                    let rows =
                        query(c, "SELECT id FROM cards WHERE key = ?1 AND dismissed_at IS NULL", params![key]).await?;
                    rows.first().map(|r| r.int("id")).transpose()
                })
            })
            .await?;
        match id {
            Some(id) => self.dismiss_card(CardId(id), at).await.map(Some),
            None => Ok(None),
        }
    }

    /// The key a rule put a card up under (`task:t3:done`, `usage:claude`), if any.
    pub async fn card_key(&self, id: CardId) -> Result<Option<String>> {
        self.with(move |c| {
            Box::pin(async move {
                let row =
                    query_one(c, "SELECT key FROM cards WHERE id = ?1", params![id.get()], &id.to_string()).await?;
                row.opt_text("key")
            })
        })
        .await
    }

    pub async fn card(&self, id: CardId) -> Result<Card> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {CARD_COLS} FROM cards WHERE id = ?1");
                card_from(&query_one(c, &sql, params![id.get()], &id.to_string()).await?)
            })
        })
        .await
    }

    /// Cards not dismissed: most urgent first, then newest.
    /// Cards put away (done, sent, not needed, gone on their own), newest first, with when.
    pub async fn closed_cards(&self, limit: i64) -> Result<Vec<(Card, Time)>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "SELECT {CARD_COLS}, dismissed_at FROM cards WHERE dismissed_at IS NOT NULL \
                     ORDER BY dismissed_at DESC, id DESC LIMIT ?1"
                );
                all(&query(c, &sql, params![limit]).await?, |r| Ok((card_from(r)?, r.time("dismissed_at")?)))
            })
        })
        .await
    }

    pub async fn open_cards(&self) -> Result<Vec<Card>> {
        self.with(|c| {
            Box::pin(async move {
                let sql = format!(
                    "SELECT {CARD_COLS} FROM cards WHERE dismissed_at IS NULL ORDER BY priority, updated_at DESC, id DESC"
                );
                all(&query(c, &sql, ()).await?, card_from)
            })
        })
        .await
    }

    // ---------- signals ----------

    /// Record a signal and append it to the raw log, atomically.
    pub async fn insert_signal(&self, s: &NewSignal, at: Time) -> Result<Signal> {
        let s = s.clone();
        self.with(move |c| Box::pin(async move { transaction(c, async |c| insert_signal_in(c, &s, at).await).await }))
            .await
    }

    /// Record a signal that's being handled beside the lead (a quick answer): marked processed
    /// as it's stored, in one step, so the lead loop never picks it up unless it's released.
    pub async fn insert_signal_held(&self, s: &NewSignal, at: Time) -> Result<Signal> {
        let s = s.clone();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let signal = insert_signal_in(c, &s, at).await?;
                    c.execute("UPDATE signals SET processed_at = ?1 WHERE id = ?2", params![ts(at), signal.id.get()])
                        .await?;
                    Ok(Signal { processed_at: Some(at), ..signal })
                })
                .await
            })
        })
        .await
    }

    /// A held signal goes to the lead after all: unprocessed again.
    pub async fn release_signal(&self, id: SignalId) -> Result<()> {
        self.with(move |c| {
            Box::pin(async move {
                c.execute("UPDATE signals SET processed_at = NULL WHERE id = ?1", params![id.get()]).await?;
                Ok(())
            })
        })
        .await
    }

    pub async fn signal(&self, id: SignalId) -> Result<Signal> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {SIGNAL_COLS} FROM signals WHERE id = ?1");
                signal_from(&query_one(c, &sql, params![id.get()], &format!("signal {id}")).await?)
            })
        })
        .await
    }

    /// Every signal the lead hasn't handled yet, oldest first.
    pub async fn unprocessed_signals(&self) -> Result<Vec<Signal>> {
        self.with(|c| {
            Box::pin(async move {
                let sql = format!("SELECT {SIGNAL_COLS} FROM signals WHERE processed_at IS NULL ORDER BY id");
                all(&query(c, &sql, ()).await?, signal_from)
            })
        })
        .await
    }

    pub async fn mark_processed(&self, id: SignalId, at: Time) -> Result<()> {
        self.with(move |c| {
            Box::pin(async move {
                c.execute("UPDATE signals SET processed_at = ?1 WHERE id = ?2", params![ts(at), id.get()]).await?;
                Ok(())
            })
        })
        .await
    }

    pub async fn signals_for_task(&self, task_id: TaskId) -> Result<Vec<Signal>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {SIGNAL_COLS} FROM signals WHERE task_id = ?1 ORDER BY id");
                all(&query(c, &sql, params![task_id.get()]).await?, signal_from)
            })
        })
        .await
    }

    // ---------- situations ----------

    pub async fn insert_situation(&self, title: &str, priority: Priority, at: Time) -> Result<Situation> {
        let title = title.to_string();
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "INSERT INTO situations (title, status, understanding, priority, created_at, updated_at) \
                     VALUES (?1, ?2, '', ?3, ?4, ?4) RETURNING {SITUATION_COLS}"
                );
                let row = query_one(
                    c,
                    &sql,
                    params![title, SituationStatus::Open.to_string(), priority.as_str(), ts(at)],
                    "inserted situation",
                )
                .await?;
                situation_from(&row)
            })
        })
        .await
    }

    pub async fn situation(&self, id: SituationId) -> Result<Situation> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {SITUATION_COLS} FROM situations WHERE id = ?1");
                situation_from(&query_one(c, &sql, params![id.get()], &format!("s{id}")).await?)
            })
        })
        .await
    }

    pub async fn open_situations(&self) -> Result<Vec<Situation>> {
        self.with(|c| {
            Box::pin(async move {
                let sql = format!("SELECT {SITUATION_COLS} FROM situations WHERE status = ?1 ORDER BY id");
                all(&query(c, &sql, params![SituationStatus::Open.to_string()]).await?, situation_from)
            })
        })
        .await
    }

    pub async fn update_situation(&self, s: &Situation) -> Result<()> {
        let s = s.clone();
        self.with(move |c| {
            Box::pin(async move {
                c.execute(
                    "UPDATE situations SET title = ?1, status = ?2, understanding = ?3, priority = ?4, updated_at = ?5 \
                     WHERE id = ?6",
                    params![
                        s.title,
                        s.status.to_string(),
                        s.understanding,
                        s.priority.as_str(),
                        ts(s.updated_at),
                        s.id.get()
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    // ---------- tasks ----------

    pub async fn insert_task(&self, t: &NewTask, at: Time) -> Result<Task> {
        let t = t.clone();
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "INSERT INTO tasks (situation_id, title, repo, instructions, backend, status, unverified, nudged, \
                     silent_flagged, last_activity_at, created_at, updated_at, signal_id, context) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0, 0, ?7, ?7, ?7, ?8, ?9) RETURNING {TASK_COLS}"
                );
                let row = query_one(
                    c,
                    &sql,
                    params![
                        t.situation_id.get(),
                        t.title,
                        t.repo,
                        t.instructions,
                        t.backend,
                        TaskStatus::Starting.as_str(),
                        ts(at),
                        t.signal_id.map(SignalId::get),
                        t.context
                    ],
                    "inserted task",
                )
                .await?;
                task_from(&row)
            })
        })
        .await
    }

    pub async fn task(&self, id: TaskId) -> Result<Task> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {TASK_COLS} FROM tasks WHERE id = ?1");
                task_from(&query_one(c, &sql, params![id.get()], &format!("t{id}")).await?)
            })
        })
        .await
    }

    pub async fn tasks(&self) -> Result<Vec<Task>> {
        self.with(|c| {
            Box::pin(async move {
                all(&query(c, &format!("SELECT {TASK_COLS} FROM tasks ORDER BY id"), ()).await?, task_from)
            })
        })
        .await
    }

    /// Tasks that have a git worktree of their own, oldest first.
    pub async fn tasks_with_worktrees(&self) -> Result<Vec<Task>> {
        self.with(|c| {
            Box::pin(async move {
                let sql = format!("SELECT {TASK_COLS} FROM tasks WHERE worktree IS NOT NULL ORDER BY id");
                all(&query(c, &sql, ()).await?, task_from)
            })
        })
        .await
    }

    pub async fn tasks_with_status(&self, statuses: &[TaskStatus]) -> Result<Vec<Task>> {
        let wanted: Vec<Value> = statuses.iter().map(|s| Value::from(s.as_str())).collect();
        self.with(move |c| {
            Box::pin(async move {
                if wanted.is_empty() {
                    return Ok(vec![]);
                }
                let marks = (1..=wanted.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", ");
                let sql = format!("SELECT {TASK_COLS} FROM tasks WHERE status IN ({marks}) ORDER BY id");
                all(&query(c, &sql, wanted).await?, task_from)
            })
        })
        .await
    }

    /// Write every mutable field of `t` back.
    pub async fn update_task(&self, t: &Task) -> Result<()> {
        let t = t.clone();
        self.with(move |c| {
            Box::pin(async move {
                c.execute(
                    "UPDATE tasks SET title = ?1, status = ?2, native_session_id = ?3, summary = ?4, blocker = ?5, \
                     proof = ?6, unverified = ?7, nudged = ?8, silent_flagged = ?9, last_activity_at = ?10, \
                     updated_at = ?11, backend = ?13, pending_prompt = ?14, worktree = ?15 WHERE id = ?12",
                    params![
                        t.title,
                        t.status.as_str(),
                        t.native_session_id,
                        t.summary,
                        t.blocker,
                        t.proof,
                        t.unverified,
                        t.nudged,
                        t.silent_flagged,
                        ts(t.last_activity_at),
                        ts(t.updated_at),
                        t.id.get(),
                        t.backend,
                        t.pending_prompt,
                        t.worktree.as_ref().map(json).transpose()?
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    // ---------- decisions ----------

    /// Open a card, and log it, atomically.
    pub async fn insert_decision(&self, d: &NewDecision, at: Time) -> Result<Decision> {
        let d = d.clone();
        self.with(move |c| Box::pin(async move { transaction(c, async |c| insert_decision_in(c, &d, at).await).await }))
            .await
    }

    /// Record a decision that was answered without asking you (by a rule or the decision log),
    /// atomically.
    pub async fn insert_answered_decision(&self, d: &NewDecision, a: &DecisionAnswer, at: Time) -> Result<Decision> {
        let (d, a) = (d.clone(), a.clone());
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let open = insert_decision_in(c, &d, at).await?;
                    answer_decision_in(c, open.id, &a, at).await
                })
                .await
            })
        })
        .await
    }

    pub async fn decision(&self, id: DecisionId) -> Result<Decision> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE id = ?1");
                decision_from(&query_one(c, &sql, params![id.get()], &format!("d{id}")).await?)
            })
        })
        .await
    }

    /// Cards waiting on you, most urgent first, then oldest first.
    pub async fn open_decisions(&self) -> Result<Vec<Decision>> {
        self.with(|c| {
            Box::pin(async move {
                let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE answer IS NULL ORDER BY priority, id");
                all(&query(c, &sql, ()).await?, decision_from)
            })
        })
        .await
    }

    /// Record an answer in the decision log and the raw log, atomically.
    /// [`StoreError::AlreadyAnswered`] if someone answered first.
    pub async fn answer_decision(&self, id: DecisionId, a: &DecisionAnswer, at: Time) -> Result<Decision> {
        let a = a.clone();
        self.with(move |c| {
            Box::pin(async move { transaction(c, async |c| answer_decision_in(c, id, &a, at).await).await })
        })
        .await
    }

    /// Hold your answer to open decision `id` until `held.at`, or take it back (None).
    /// [`StoreError::AlreadyAnswered`] once it's decided.
    pub async fn hold_answer(&self, id: DecisionId, held: Option<&HeldAnswer>, at: Time) -> Result<Decision> {
        let held = held.map(json).transpose()?;
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let changed = c
                        .execute(
                            "UPDATE decisions SET held = ?1 WHERE id = ?2 AND answer IS NULL",
                            params![held.clone(), id.get()],
                        )
                        .await?;
                    if changed == 0 {
                        return Err(StoreError::AlreadyAnswered(id));
                    }
                    let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE id = ?1");
                    let d = decision_from(&query_one(c, &sql, params![id.get()], &id.to_string()).await?)?;
                    let what = if held.is_some() { "answer_held" } else { "answer_taken_back" };
                    append_log(c, at, what, d.task_id, &json!({"decision": id, "held": d.held})).await?;
                    Ok(d)
                })
                .await
            })
        })
        .await
    }

    /// Record your answer and the signal that routes it, atomically: a crash can't leave an
    /// answered card that never reaches its worker.
    pub async fn answer_with_signal(
        &self,
        id: DecisionId,
        a: &DecisionAnswer,
        signal: &NewSignal,
        at: Time,
    ) -> Result<(Decision, Signal)> {
        let (a, signal) = (a.clone(), signal.clone());
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let d = answer_decision_in(c, id, &a, at).await?;
                    let s = insert_signal_in(c, &signal, at).await?;
                    Ok((d, s))
                })
                .await
            })
        })
        .await
    }

    /// Add a question about open decision `id` to what you asked about it. Returns the decision
    /// and the question's place among them. [`StoreError::AlreadyAnswered`] once it's decided.
    pub async fn ask_about(&self, id: DecisionId, question: &str, at: Time) -> Result<(Decision, usize)> {
        let question = question.trim().to_string();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE id = ?1");
                    let mut d = decision_from(&query_one(c, &sql, params![id.get()], &id.to_string()).await?)?;
                    if !d.is_open() {
                        return Err(StoreError::AlreadyAnswered(id));
                    }
                    d.asked.push(Asked { question, answer: None, error: None, asked_at: at, answered_at: None });
                    c.execute("UPDATE decisions SET asked = ?1 WHERE id = ?2", params![json(&d.asked)?, id.get()])
                        .await?;
                    append_log(
                        c,
                        at,
                        "decision_asked",
                        d.task_id,
                        &serde_json::json!({"decision": id, "asked": d.asked.last()}),
                    )
                    .await?;
                    let index = d.asked.len() - 1;
                    Ok((d, index))
                })
                .await
            })
        })
        .await
    }

    /// Record the answer to question `index` about decision `id`, or (`Err`) why there's none.
    pub async fn answer_asked(
        &self,
        id: DecisionId,
        index: usize,
        answer: std::result::Result<String, String>,
        at: Time,
    ) -> Result<Decision> {
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE id = ?1");
                    let mut d = decision_from(&query_one(c, &sql, params![id.get()], &id.to_string()).await?)?;
                    let Some(asked) = d.asked.get_mut(index) else {
                        return Err(StoreError::NotFound(format!("question {index} about {id}")));
                    };
                    match answer {
                        Ok(a) => asked.answer = Some(a),
                        Err(e) => asked.error = Some(e),
                    }
                    asked.answered_at = Some(at);
                    c.execute("UPDATE decisions SET asked = ?1 WHERE id = ?2", params![json(&d.asked)?, id.get()])
                        .await?;
                    append_log(
                        c,
                        at,
                        "decision_asked",
                        d.task_id,
                        &serde_json::json!({"decision": id, "asked": d.asked.get(index)}),
                    )
                    .await?;
                    Ok(d)
                })
                .await
            })
        })
        .await
    }

    /// Set the lead's pick on an open card.
    /// Ask open decision `id` again with `d`'s question, context and options (the same work
    /// asking again, its newer words), and log it. Errors if it was answered meanwhile.
    pub async fn ask_again(&self, id: DecisionId, d: &NewDecision, at: Time) -> Result<Decision> {
        let d = d.clone();
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let changed = c
                        .execute(
                            "UPDATE decisions SET question = ?1, question_key = ?2, options = ?3, recommendation = ?4, \
                             recommendation_reason = ?5, priority = ?6, context = ?7, choices = ?8 \
                             WHERE id = ?9 AND answer IS NULL",
                            params![
                                d.question.as_str(),
                                question_key(&d.question),
                                json(&d.options)?,
                                d.recommendation.clone(),
                                d.recommendation_reason.clone(),
                                d.priority.as_str(),
                                d.context.clone(),
                                json(&d.choices)?,
                                id.get()
                            ],
                        )
                        .await?;
                    if changed == 0 {
                        return Err(StoreError::AlreadyAnswered(id));
                    }
                    let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE id = ?1");
                    let decision = decision_from(&query_one(c, &sql, params![id.get()], &id.to_string()).await?)?;
                    append_log(c, at, "decision_asked_again", decision.task_id, &decision).await?;
                    Ok(decision)
                })
                .await
            })
        })
        .await
    }

    pub async fn set_recommendation(&self, id: DecisionId, option: &str, reason: Option<&str>) -> Result<()> {
        let (option, reason) = (option.to_string(), reason.map(str::to_string));
        self.with(move |c| {
            Box::pin(async move {
                c.execute(
                    "UPDATE decisions SET recommendation = ?1, recommendation_reason = ?2 WHERE id = ?3 AND answer IS NULL",
                    params![option, reason, id.get()],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// Past answers to the same question (by [`question_key`]), newest first.
    pub async fn answered_decisions_like(&self, question: &str) -> Result<Vec<Decision>> {
        let key = question_key(question);
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "SELECT {DECISION_COLS} FROM decisions WHERE question_key = ?1 AND answer IS NOT NULL ORDER BY id DESC"
                );
                all(&query(c, &sql, params![key]).await?, decision_from)
            })
        })
        .await
    }

    pub async fn decisions_for_task(&self, task_id: TaskId) -> Result<Vec<Decision>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT {DECISION_COLS} FROM decisions WHERE task_id = ?1 ORDER BY id");
                all(&query(c, &sql, params![task_id.get()]).await?, decision_from)
            })
        })
        .await
    }

    /// The most recent answered decisions, newest first, for the lead's context.
    pub async fn recent_answers(&self, limit: i64) -> Result<Vec<Decision>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql =
                    format!("SELECT {DECISION_COLS} FROM decisions WHERE answer IS NOT NULL ORDER BY id DESC LIMIT ?1");
                all(&query(c, &sql, params![limit]).await?, decision_from)
            })
        })
        .await
    }

    // ---------- lead messages ----------

    /// Record something the lead said, and log it, atomically.
    pub async fn insert_message(&self, text: &str, signal_id: Option<SignalId>, at: Time) -> Result<LeadMessage> {
        self.insert_reply(text, None, signal_id, at).await
    }

    /// Record something the lead said, with a visual, and log it, atomically.
    pub async fn insert_reply(
        &self,
        text: &str,
        visual: Option<&Visual>,
        signal_id: Option<SignalId>,
        at: Time,
    ) -> Result<LeadMessage> {
        let text = text.to_string();
        let visual = visual.map(json).transpose()?;
        self.with(move |c| {
            Box::pin(async move {
                transaction(c, async |c| {
                    let id = query_one(
                        c,
                        "INSERT INTO messages (text, created_at, signal_id, visual) VALUES (?1, ?2, ?3, ?4) RETURNING id",
                        params![text.as_str(), ts(at), signal_id.map(SignalId::get), visual.clone()],
                        "message",
                    )
                    .await?
                    .int("id")?;
                    let sql = format!("{MESSAGE_READ} WHERE m.id = ?1");
                    let m = message_from(&query_one(c, &sql, params![id], "message").await?)?;
                    append_log(c, at, "lead_message", None, &m).await?;
                    Ok(m)
                })
                .await
            })
        })
        .await
    }

    /// Messages after `after`, oldest first; `MessageId(0)` for all.
    pub async fn messages_after(&self, after: MessageId) -> Result<Vec<LeadMessage>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("{MESSAGE_READ} WHERE m.id > ?1 ORDER BY m.id");
                all(&query(c, &sql, params![after.get()]).await?, message_from)
            })
        })
        .await
    }

    // ---------- threads ----------

    /// The last `limit` signals, oldest first: what threads are made of.
    pub async fn recent_signals(&self, limit: i64) -> Result<Vec<Signal>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql =
                    format!("SELECT * FROM (SELECT {SIGNAL_COLS} FROM signals ORDER BY id DESC LIMIT ?1) ORDER BY id");
                all(&query(c, &sql, params![limit]).await?, signal_from)
            })
        })
        .await
    }

    /// The last `limit` cards, up or put away (with when), oldest first.
    pub async fn recent_cards(&self, limit: i64) -> Result<Vec<(Card, Option<Time>)>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "SELECT * FROM (SELECT {CARD_COLS}, dismissed_at FROM cards ORDER BY id DESC LIMIT ?1) ORDER BY id"
                );
                all(&query(c, &sql, params![limit]).await?, |r| Ok((card_from(r)?, r.opt_time("dismissed_at")?)))
            })
        })
        .await
    }

    /// The last `limit` decisions, open or answered, oldest first.
    pub async fn recent_decisions(&self, limit: i64) -> Result<Vec<Decision>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!(
                    "SELECT * FROM (SELECT {DECISION_COLS} FROM decisions ORDER BY id DESC LIMIT ?1) ORDER BY id"
                );
                all(&query(c, &sql, params![limit]).await?, decision_from)
            })
        })
        .await
    }

    /// Every situation, oldest first.
    pub async fn situations(&self) -> Result<Vec<Situation>> {
        self.with(|c| {
            Box::pin(async move {
                let sql = format!("SELECT {SITUATION_COLS} FROM situations ORDER BY id");
                all(&query(c, &sql, ()).await?, situation_from)
            })
        })
        .await
    }

    /// The last `n` messages, oldest first.
    pub async fn last_messages(&self, n: u32) -> Result<Vec<LeadMessage>> {
        self.with(move |c| {
            Box::pin(async move {
                let sql = format!("SELECT * FROM ({MESSAGE_READ} ORDER BY m.id DESC LIMIT ?1) ORDER BY id");
                all(&query(c, &sql, params![i64::from(n)]).await?, message_from)
            })
        })
        .await
    }
}
