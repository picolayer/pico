//! Types shared by the monism store, core, daemon and its clients (CLI, desktop, phone).
//!
//! Everything here is plain data with serde. Ids are database row ids; they're shown to people
//! with a one-letter prefix (`s3` situation, `t5` task, `d2` decision), see [`display_id`].
//! Enum names on the wire, in the database and in the UI all come from one place: the serde and
//! strum derives on each enum.
//!
//! Types the UI reads derive [`TS`]: `cargo test -p monism-protocol` writes their TypeScript
//! definitions to `ui/src/lib/api/types/` (see `.cargo/config.toml`), and CI checks they're current.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use strum::{Display, EnumString, IntoStaticStr};
use ts_rs::TS;

pub type Time = DateTime<Utc>;

// ---------- ids ----------

/// `"x3"` was not an id of the expected kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIdError {
    pub kind: &'static str,
    pub input: String,
}

impl fmt::Display for ParseIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a {} id", self.input, self.kind)
    }
}

impl std::error::Error for ParseIdError {}

/// Typed row ids. Each prints with its prefix (`t3`), parses from `t3` or `3`, and is a plain
/// integer on the wire and in the database.
macro_rules! id_type {
    ($(#[$doc:meta])* $name:ident, $prefix:literal, $kind:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema, TS)]
        #[serde(transparent)]
        #[ts(export)]
        pub struct $name(pub i64);

        impl $name {
            pub const PREFIX: &'static str = $prefix;

            pub fn get(self) -> i64 {
                self.0
            }
        }

        impl From<i64> for $name {
            fn from(id: i64) -> Self {
                $name(id)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}{}", $prefix, self.0)
            }
        }

        impl std::str::FromStr for $name {
            type Err = ParseIdError;

            fn from_str(s: &str) -> Result<Self, ParseIdError> {
                let trimmed = s.trim();
                let digits = trimmed.strip_prefix($prefix).unwrap_or(trimmed);
                digits.parse().map($name).map_err(|_| ParseIdError { kind: $kind, input: s.to_string() })
            }
        }
    };
}

id_type!(
    /// A signal: anything that arrived for the lead.
    SignalId, "sig", "signal"
);
id_type!(
    /// A situation (`s3`): related work and signals grouped together.
    SituationId, "s", "situation"
);
id_type!(
    /// A task (`t3`): one piece of work for one worker.
    TaskId, "t", "task"
);
id_type!(
    /// A decision card (`d3`).
    DecisionId, "d", "decision"
);
id_type!(
    /// Something the lead said (`m3`).
    MessageId, "m", "message"
);

/// What a signal is about decides its priority, never who sent it. `P0` is the most urgent.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    Display,
    EnumString,
    IntoStaticStr,
    TS,
)]
#[ts(export)]
pub enum Priority {
    P0,
    P1,
    P2,
    P3,
}

impl Priority {
    pub fn as_str(self) -> &'static str {
        self.into()
    }

    /// One level more urgent, saturating at P0. Used for aging.
    #[must_use]
    pub fn raised(self) -> Priority {
        match self {
            Priority::P0 | Priority::P1 => Priority::P0,
            Priority::P2 => Priority::P1,
            Priority::P3 => Priority::P2,
        }
    }
}

/// Where a signal came from. Only `Me` and `System` may cause actions such as starting workers;
/// everything else is information, never orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum Source {
    /// The person using monism.
    Me,
    /// monism itself (timers, the kill switch, restarts).
    System,
    /// A worker agent. Its text may quote anything it read, so it is untrusted.
    Worker,
    /// Monitoring, Slack, email and other outside inputs. Untrusted.
    External,
}

impl Source {
    pub fn is_trusted(self) -> bool {
        matches!(self, Source::Me | Source::System)
    }

    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, IntoStaticStr)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum SignalKind {
    /// Something you typed to the lead.
    UserMessage { text: String },
    /// A worker ended its turn with a well-formed report.
    WorkerReport { report: Report },
    /// A worker ended its turn without a usable report.
    WorkerNoReport { reason: String },
    /// A worker wants to use a tool that needs approval.
    PermissionRequest { request_id: String, tool: String, input: Value, description: Option<String> },
    /// A worker process ended while it was supposed to be working.
    WorkerExited { code: Option<i32>, detail: String },
    /// A running worker hasn't produced anything for a while.
    WorkerSilent { minutes: i64 },
    /// You answered a decision card.
    DecisionAnswered { decision_id: DecisionId, answer: String },
    /// The kill switch.
    Stop,
}

impl SignalKind {
    pub fn name(&self) -> &'static str {
        self.into()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signal {
    pub id: SignalId,
    pub source: Source,
    pub sender: String,
    pub kind: SignalKind,
    pub priority: Priority,
    pub received_at: Time,
    pub processed_at: Option<Time>,
    pub task_id: Option<TaskId>,
    pub situation_id: Option<SituationId>,
    pub summary: String,
}

/// A signal before it has an id.
#[derive(Debug, Clone, PartialEq)]
pub struct NewSignal {
    pub source: Source,
    pub sender: String,
    pub kind: SignalKind,
    pub priority: Priority,
    pub task_id: Option<TaskId>,
    pub situation_id: Option<SituationId>,
    pub summary: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, Display, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ReportStatus {
    // Described on `Report::status`: variant docs would turn the schema's plain `enum` into
    // `oneOf`, which agents' schema validators support less reliably.
    Done,
    Blocked,
    NeedsDecision,
    InProgress,
}

/// What every worker turn must end with. Fixed format, not prose. Its JSON Schema
/// ([`Report::json_schema`]) is generated from this type, doc comments included.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(description = "The structured report that ends every turn.")]
pub struct Report {
    /// done: finished, with proof. blocked: can't continue. needs_decision: a choice is needed
    /// from someone else. in_progress: stopping part-way for another reason.
    pub status: ReportStatus,
    /// One line: what you did or where things stand.
    pub summary: String,
    /// If blocked: what blocks you and who can fix it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocker: Option<String>,
    /// If needs_decision: the question, answerable without reading your transcript.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// If needs_decision: 2-3 short options.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// If needs_decision: the option you'd pick and why, in one line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<String>,
    /// If done: a PR link, a CI link, or the test command you ran and its result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
}

impl Report {
    fn with_status(status: ReportStatus, summary: impl Into<String>) -> Report {
        Report {
            status,
            summary: summary.into(),
            blocker: None,
            question: None,
            options: vec![],
            recommendation: None,
            proof: None,
        }
    }

    pub fn done(summary: impl Into<String>, proof: Option<&str>) -> Report {
        Report { proof: proof.map(str::to_string), ..Report::with_status(ReportStatus::Done, summary) }
    }

    pub fn blocked(summary: impl Into<String>, blocker: impl Into<String>) -> Report {
        Report { blocker: Some(blocker.into()), ..Report::with_status(ReportStatus::Blocked, summary) }
    }

    pub fn needs_decision(question: impl Into<String>, options: &[&str], recommendation: Option<&str>) -> Report {
        let question = question.into();
        Report {
            question: Some(question.clone()),
            options: options.iter().map(|s| (*s).to_string()).collect(),
            recommendation: recommendation.map(str::to_string),
            ..Report::with_status(ReportStatus::NeedsDecision, question)
        }
    }

    pub fn in_progress(summary: impl Into<String>) -> Report {
        Report::with_status(ReportStatus::InProgress, summary)
    }

    /// The JSON Schema workers must satisfy at the end of every turn, generated from this type
    /// with every subschema inlined (agents' schema validators differ in `$ref` support).
    pub fn json_schema() -> Value {
        let generator = schemars::generate::SchemaSettings::draft07()
            .with(|s| {
                s.inline_subschemas = true;
                s.meta_schema = None;
            })
            .into_generator();
        let mut schema = generator.into_root_schema_for::<Report>().to_value();
        if let Some(obj) = schema.as_object_mut() {
            obj.remove("title");
        }
        schema
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum SituationStatus {
    Open,
    Resolved,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Situation {
    pub id: SituationId,
    pub title: String,
    pub status: SituationStatus,
    /// The current best understanding, rewritten as information arrives.
    pub understanding: String,
    pub priority: Priority,
    pub created_at: Time,
    pub updated_at: Time,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr, TS)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum TaskStatus {
    /// Asked to start; the worker hasn't confirmed yet.
    Starting,
    /// The worker is in a turn.
    Running,
    /// The worker asked a question or a permission; waiting on you.
    AwaitingDecision,
    /// The worker reported it can't continue.
    Blocked,
    /// The worker ended a turn without finishing and without a question.
    Idle,
    Done,
    Failed,
    Stopped,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        self.into()
    }

    /// The task still has a worker session that may continue.
    pub fn is_open(self) -> bool {
        !matches!(self, TaskStatus::Done | TaskStatus::Failed | TaskStatus::Stopped)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub situation_id: SituationId,
    pub title: String,
    /// Working directory the worker runs in.
    pub repo: String,
    pub instructions: String,
    /// Which agent backend runs it (`claude`, `scripted`, ...).
    pub backend: String,
    pub status: TaskStatus,
    /// The agent's own session id, used to resume after a restart.
    pub native_session_id: Option<String>,
    pub summary: Option<String>,
    pub blocker: Option<String>,
    pub proof: Option<String>,
    /// The worker said "done" without proof.
    pub unverified: bool,
    /// We already asked the worker once to file its report.
    pub nudged: bool,
    /// We already raised a "silent worker" signal for the current quiet period.
    pub silent_flagged: bool,
    pub last_activity_at: Time,
    pub created_at: Time,
    pub updated_at: Time,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, IntoStaticStr, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum DecisionKind {
    /// A worker asked a question in its report.
    WorkerQuestion,
    /// A worker wants to use a tool. Options are [`PermissionChoice`]s.
    Permission { request_id: String, tool: String, input: Value },
    /// The lead itself needs you to choose.
    LeadQuestion,
    /// A worker has been quiet. Options are [`SilentChoice`]s.
    SilentWorker,
}

impl DecisionKind {
    pub fn name(&self) -> &'static str {
        self.into()
    }
}

/// The options of a permission card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum PermissionChoice {
    Allow,
    Deny,
}

impl PermissionChoice {
    pub fn options() -> Vec<String> {
        vec![PermissionChoice::Allow.to_string(), PermissionChoice::Deny.to_string()]
    }
}

/// The options of a silent-worker card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, IntoStaticStr)]
pub enum SilentChoice {
    #[strum(serialize = "keep waiting")]
    KeepWaiting,
    #[strum(serialize = "stop")]
    Stop,
}

impl SilentChoice {
    pub fn options() -> Vec<String> {
        vec![SilentChoice::KeepWaiting.to_string(), SilentChoice::Stop.to_string()]
    }
}

/// Answers monism records itself when a card can no longer be answered by you.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum SystemAnswer {
    /// The worker that asked is gone (restarted or exited).
    Expired,
    /// You said stop.
    Stopped,
}

/// How far an answer reaches. The decision log reuses answers only within their scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr, TS)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum Scope {
    /// Just this card.
    Once,
    /// The same question from the same task gets the same answer.
    Task,
    /// The same question within the same situation gets the same answer.
    Situation,
    /// The same question anywhere gets the same answer, until you change it.
    Standing,
}

impl Scope {
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum AnsweredBy {
    Me,
    /// An autonomy rule allowed it without asking.
    Rule,
    /// The same question was answered before, within scope.
    DecisionLog,
}

impl AnsweredBy {
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub id: DecisionId,
    pub task_id: Option<TaskId>,
    pub situation_id: Option<SituationId>,
    pub kind: DecisionKind,
    pub question: String,
    pub options: Vec<String>,
    pub recommendation: Option<String>,
    pub recommendation_reason: Option<String>,
    pub answer: Option<String>,
    pub answered_by: Option<AnsweredBy>,
    pub reason: Option<String>,
    pub scope: Scope,
    pub priority: Priority,
    pub created_at: Time,
    pub answered_at: Option<Time>,
}

impl Decision {
    pub fn is_open(&self) -> bool {
        self.answer.is_none()
    }
}

/// Something the lead said to you.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeadMessage {
    pub id: MessageId,
    pub text: String,
    pub created_at: Time,
    /// The signal the lead was handling when it said this.
    pub signal_id: Option<SignalId>,
    /// What you said (or answered) that this replies to, when it replies to you.
    #[serde(default)]
    pub reply_to: Option<String>,
}

/// A notification sent to you outside the brief.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Notification {
    pub priority: Priority,
    pub title: String,
    pub body: String,
}

/// An open decision card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NeedsYouItem {
    pub decision_id: DecisionId,
    pub task_id: Option<TaskId>,
    /// The title of the task that asked, if a task asked.
    pub task_title: Option<String>,
    pub kind: DecisionKind,
    pub priority: Priority,
    pub question: String,
    pub options: Vec<String>,
    pub recommendation: Option<String>,
    pub recommendation_reason: Option<String>,
    pub created_at: Time,
}

/// A task in one of the brief's task sections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskLine {
    pub task_id: TaskId,
    pub situation_id: SituationId,
    pub title: String,
    pub status: TaskStatus,
    /// The worker's latest one-line summary.
    pub summary: Option<String>,
    pub repo: String,
    pub last_activity_at: Time,
    /// The whole line as the CLI prints it.
    pub line: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
    #[serde(default)]
    pub unverified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocker: Option<String>,
}

/// The four-section brief. Built by a query over the store; never calls the model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Brief {
    pub needs_you: Vec<NeedsYouItem>,
    pub in_progress: Vec<TaskLine>,
    pub done: Vec<TaskLine>,
    pub blocked: Vec<TaskLine>,
    /// Your messages and answers the lead hasn't handled yet (it's "thinking" about these).
    #[serde(default)]
    pub pending: Vec<SignalId>,
}

impl Brief {
    pub fn is_empty(&self) -> bool {
        self.needs_you.is_empty() && self.in_progress.is_empty() && self.done.is_empty() && self.blocked.is_empty()
    }
}

impl fmt::Display for Brief {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return writeln!(f, "Nothing going on.");
        }
        writeln!(f, "NEEDS YOU")?;
        if self.needs_you.is_empty() {
            writeln!(f, "  (nothing)")?;
        }
        for item in &self.needs_you {
            let task = item.task_id.map(|t| format!(" [{t}]")).unwrap_or_default();
            writeln!(f, "  {} {}{} {}", item.decision_id, item.priority, task, item.question)?;
            if !item.options.is_empty() {
                let opts: Vec<String> = item
                    .options
                    .iter()
                    .enumerate()
                    .map(|(i, o)| {
                        let pick = item.recommendation.as_deref() == Some(o.as_str());
                        format!("{}) {}{}", i + 1, o, if pick { " *" } else { "" })
                    })
                    .collect();
                writeln!(f, "      {}", opts.join("   "))?;
            }
        }
        for (title, lines) in [("IN PROGRESS", &self.in_progress), ("DONE", &self.done), ("BLOCKED", &self.blocked)] {
            writeln!(f, "{title}")?;
            if lines.is_empty() {
                writeln!(f, "  (nothing)")?;
            }
            for l in lines {
                write!(f, "  {} {}", l.task_id, l.line)?;
                if let Some(p) = &l.proof {
                    write!(f, " (proof: {p})")?;
                }
                if l.unverified {
                    write!(f, " (no proof)")?;
                }
                if let Some(b) = &l.blocker {
                    write!(f, " (blocked: {b})")?;
                }
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// The key the decision log matches questions by: lowercase, words only, single spaces.
/// "Retry the flaky test, or skip it?" and "retry the flaky test or skip it" share a key.
pub fn question_key(question: &str) -> String {
    question
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Collapse whitespace and cut to `max` characters, with an ellipsis when cut.
pub fn one_line(s: &str, max: usize) -> String {
    let line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= max { line } else { format!("{}…", line.chars().take(max).collect::<String>()) }
}

// ---------- HTTP API ----------

pub mod api {
    use super::{Brief, Decision, DecisionId, LeadMessage, Scope, SignalId, Task, TaskId, Time};
    use serde::{Deserialize, Serialize};
    use serde_json::Value;
    use ts_rs::TS;

    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SayRequest {
        pub text: String,
    }

    /// Returned right away, before the lead has looked at the message.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Ack {
        pub signal_id: SignalId,
        pub text: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct AnswerRequest {
        /// An option's text, or its 1-based number.
        pub answer: String,
        #[serde(default)]
        #[ts(optional)]
        pub scope: Option<Scope>,
        #[serde(default)]
        #[ts(optional)]
        pub reason: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct AnswerResponse {
        pub decision_id: DecisionId,
        pub answer: String,
        pub signal_id: SignalId,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct StopResponse {
        pub stopped_tasks: Vec<TaskId>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Messages {
        pub messages: Vec<LeadMessage>,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ErrorBody {
        pub error: String,
    }

    /// One entry of the event log: everything monism saw and did, in order. Kinds include
    /// `signal`, `lead_step`, `lead_error`, `lead_message`, `decision_created`,
    /// `decision_answered`, `worker_event`, `protocol_drift`, `refused_tool`, `error`,
    /// `kill_switch`, `api` (requests that changed something, and errors), `stream_opened` /
    /// `stream_closed` (live clients) and `ui` (what you did in the panel).
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LogEntry {
        pub seq: i64,
        pub at: Time,
        pub kind: String,
        /// The task it's about, if any.
        pub task_id: Option<TaskId>,
        pub body: Value,
    }

    /// `GET /v1/log`.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LogPage {
        pub entries: Vec<LogEntry>,
    }

    /// Something you did in the panel, for `POST /v1/ui-events`.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct UiEvent {
        /// When it happened, by the client's clock.
        pub at: Time,
        /// `shown`, `hidden`, `selected`, `answered`, `said`, `stop_dialog`, `connection`, `error`, ...
        pub event: String,
        #[serde(default)]
        pub detail: Value,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct UiEvents {
        /// `desktop` or `browser`.
        pub client: String,
        pub events: Vec<UiEvent>,
    }

    /// `GET /v1/tasks/{id}/trace`: one task from start to finish.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct TaskTrace {
        pub task: Task,
        pub decisions: Vec<Decision>,
        pub log: Vec<LogEntry>,
        /// The worker's own full transcript (Claude Code's session file), if it's on this machine.
        pub transcript: Option<String>,
    }

    /// What `GET /v1/events` streams (server-sent events): the event name is the variant
    /// (`brief`, `message`), the data its JSON. A `brief` comes first and then whenever it
    /// changes; each new lead message comes once.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[serde(tag = "event", content = "data", rename_all = "snake_case")]
    #[ts(export)]
    pub enum StreamEvent {
        Brief(Brief),
        Message(LeadMessage),
    }

    impl StreamEvent {
        pub fn name(&self) -> &'static str {
            match self {
                StreamEvent::Brief(_) => "brief",
                StreamEvent::Message(_) => "message",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_round_trips_and_tolerates_missing_optionals() {
        let r: Report = serde_json::from_value(serde_json::json!({"status": "done", "summary": "ok"})).unwrap();
        assert_eq!(r, Report::done("ok", None));
        let back = serde_json::to_value(&r).unwrap();
        assert_eq!(back, serde_json::json!({"status": "done", "summary": "ok"}));
    }

    #[test]
    fn the_report_schema_is_generated_inline_with_descriptions() {
        let s = Report::json_schema();
        assert_eq!(s["type"], "object");
        assert_eq!(s["required"], serde_json::json!(["status", "summary"]));
        assert_eq!(
            s["properties"]["status"]["enum"],
            serde_json::json!(["done", "blocked", "needs_decision", "in_progress"])
        );
        assert!(s["properties"]["proof"]["description"].as_str().unwrap().contains("PR link"));
        assert!(!s.to_string().contains("$ref"), "subschemas are inlined: {s}");
        assert!(s.get("$schema").is_none());
    }

    #[test]
    fn enum_names_are_consistent_everywhere() {
        assert_eq!(TaskStatus::AwaitingDecision.as_str(), "awaiting_decision");
        assert_eq!("awaiting_decision".parse::<TaskStatus>().unwrap(), TaskStatus::AwaitingDecision);
        assert_eq!(serde_json::to_value(TaskStatus::AwaitingDecision).unwrap(), "awaiting_decision");
        assert_eq!(SignalKind::Stop.name(), "stop");
        assert_eq!(DecisionKind::SilentWorker.name(), "silent_worker");
        assert_eq!("keep waiting".parse::<SilentChoice>().unwrap(), SilentChoice::KeepWaiting);
        assert_eq!(PermissionChoice::options(), vec!["allow", "deny"]);
        assert_eq!("standing".parse::<Scope>().unwrap(), Scope::Standing);
        assert_eq!("P2".parse::<Priority>().unwrap(), Priority::P2);
    }

    #[test]
    fn ids_print_with_their_prefix_and_parse_with_or_without_it() {
        assert_eq!(DecisionId(12).to_string(), "d12");
        assert_eq!("d12".parse::<DecisionId>(), Ok(DecisionId(12)));
        assert_eq!(" 12 ".parse::<DecisionId>(), Ok(DecisionId(12)));
        assert!("t12".parse::<DecisionId>().is_err(), "a task id is not a decision id");
        assert_eq!("x12".parse::<TaskId>().unwrap_err().to_string(), "\"x12\" is not a task id");
        // Plain integers on the wire.
        assert_eq!(serde_json::to_value(TaskId(3)).unwrap(), serde_json::json!(3));
        assert_eq!(serde_json::from_value::<TaskId>(serde_json::json!(3)).unwrap(), TaskId(3));
    }

    #[test]
    fn aging_saturates_at_p0() {
        assert_eq!(Priority::P3.raised(), Priority::P2);
        assert_eq!(Priority::P1.raised(), Priority::P0);
        assert_eq!(Priority::P0.raised(), Priority::P0);
        assert!(Priority::P0 < Priority::P2, "P0 sorts first");
    }

    #[test]
    fn one_line_collapses_and_cuts() {
        assert_eq!(one_line("a\n  b", 10), "a b");
        assert_eq!(one_line("abcdef", 3), "abc…");
    }
}
