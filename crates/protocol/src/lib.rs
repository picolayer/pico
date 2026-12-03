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
id_type!(
    /// A card (`c3`): something put in front of you.
    CardId, "c", "card"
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
    JsonSchema,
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

    /// One level less urgent, saturating at P3; P0 (something is on fire) stays P0.
    #[must_use]
    pub fn lower(self) -> Priority {
        match self {
            Priority::P0 => Priority::P0,
            Priority::P1 => Priority::P2,
            Priority::P2 | Priority::P3 => Priority::P3,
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
    /// You picked one of a card's suggested next steps.
    CardAction { card_id: CardId, index: u32, label: String },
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
    /// The headline: one short sentence (about 12 words at most). Details go in facts.
    pub summary: String,
    /// If blocked: what blocks you and who can fix it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocker: Option<String>,
    /// If needs_decision: the concern itself, what needs the user's judgment and why, in one short
    /// line. Never a list of the options: they're shown right under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// If needs_decision: only what the user doesn't already know and needs for this choice:
    /// what's new or surprising, what caused it (something they did or chose, a bug, an outside
    /// change), and what waits on it. Say what anything unfamiliar is. Leave out what's obvious to
    /// them (their own setup, what they asked for, how you found it). 1-3 short sentences.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// If needs_decision: 2-3 options, a few words each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// If needs_decision: every option laid out, in the order of options, so the user can decide
    /// without asking: what picking it does, its pros and cons (cost, speed, risk, effort, who
    /// else it affects), and whether it can be undone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// If needs_decision: the option you'd pick and why, in one line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<String>,
    /// If done: a PR link, a CI link, or the test command you ran and its result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
    /// Each check you ran to prove the result (tests, build, lint, CI), so the user sees what
    /// was verified at a glance and can open the evidence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
    /// 2-6 key facts the user can scan, instead of prose: a short label, a short value, and ok,
    /// warn or bad when it's good or bad news.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<Fact>,
    /// 1-3 follow-ups the user will likely want next (pull the latest, review a PR, fix the next
    /// issue), each one tap away: a few-word label, and instructions for a worker to do it, or a
    /// url to open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<NextStep>,
    /// The PRs and issues (GitHub, Linear) this work is about or produced, as URLs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
}

/// A PR or issue some work is about, on GitHub or Linear: shown as a chip next to the project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WorkRef {
    pub kind: RefKind,
    pub provider: RefProvider,
    /// As people say it: `#518`, `ENG-123`.
    pub id: String,
    /// `owner/name`, on GitHub.
    #[serde(default)]
    pub repo: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RefKind {
    Pr,
    /// An issue (also a bare `#407`, which could be either on GitHub).
    Issue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RefProvider {
    Github,
    Linear,
}

/// Later work that already did a card's next step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StepTaken {
    pub task_id: TaskId,
    pub status: TaskStatus,
    pub at: Time,
}

/// How a check came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CheckStatus {
    Pass,
    Fail,
    Skip,
}

/// One piece of proof: what was checked, how it came out, and the evidence behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Check {
    /// What was checked, a few words: "cargo test --workspace", "CI on main".
    pub name: String,
    pub status: CheckStatus,
    /// The result in one line: "228 passed, 0 failed".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    /// The evidence, shown on demand: the exact command and its output, trimmed to what matters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    /// The full run, when there's a page for it (CI, a PR's checks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub url: Option<String>,
}

/// Good or bad news, for a fact's color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FactTone {
    Ok,
    Warn,
    Bad,
}

/// One fact on a card: `CI on main` → `passing` (ok).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Fact {
    /// A few words.
    pub label: String,
    /// A few words or a number.
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tone: Option<FactTone>,
}

/// Something the lead shows instead of describing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Visual {
    /// A tree (folders, any hierarchy): rows top to bottom, each with its depth (0 = top level).
    Tree { rows: Vec<TreeRow> },
    /// Facts to scan: label, value, ok/warn/bad.
    Facts { facts: Vec<Fact> },
}

/// One row of a tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct TreeRow {
    /// 0 for the top level, 1 for its children, and so on.
    pub depth: u8,
    pub label: String,
    /// A few words beside it ("git repo", "3 open PRs").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tone: Option<FactTone>,
}

/// What the lead is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ActivityKind {
    /// The model is working out what to do.
    Thinking,
    /// Reading a file (detail: which).
    Reading,
    /// Listing or searching files (detail: the pattern).
    Searching,
    /// Starting a worker (detail: the task).
    HandingOff,
    /// Putting up a card.
    Carding,
    /// Putting a question to you.
    Asking,
    /// Trying again after an action failed.
    Retrying,
}

/// The lead's current activity, and the signal (usually your message) it's for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeadActivity {
    pub signal_id: SignalId,
    pub kind: ActivityKind,
    pub detail: Option<String>,
    pub since: Time,
}

/// One option of a decision, laid out so you can decide without asking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Choice {
    /// The option, exactly as in options.
    pub option: String,
    /// What happens if the user picks it, in one short line. What every option shares goes in
    /// the context once, not here.
    pub does: String,
    /// What's good about it, a few words each: what it gets done, what it saves (money, time,
    /// risk).
    #[serde(default)]
    pub pros: Vec<String>,
    /// What it costs or risks, a few words each: money, slower or more work, risk, who else it
    /// affects.
    #[serde(default)]
    pub cons: Vec<String>,
    /// True when it can't easily be undone.
    #[serde(default)]
    pub one_way: bool,
}

/// Something you asked about a decision before deciding, and the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Asked {
    pub question: String,
    /// None while it's being looked into.
    pub answer: Option<String>,
    /// Why there's no answer, when looking into it failed.
    #[serde(default)]
    pub error: Option<String>,
    pub asked_at: Time,
    pub answered_at: Option<Time>,
}

/// A follow-up the user can start with one tap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct NextStep {
    /// A few words, as on a button: "Pull latest main".
    pub label: String,
    /// One short line for the user: what happens and why ("fast-forward main to origin; you're 7
    /// commits behind"). Shown under the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    /// What a worker should do, self-contained (it starts fresh, in the same repo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instructions: Option<String>,
    /// Or a page to open instead (a PR, a CI run).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub url: Option<String>,
    /// Or carry on with the card's task (on a usage card, every task waiting for that agent):
    /// on this agent (`codex`, `claude-work`), or on its own when empty. Only rules set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    #[ts(optional)]
    pub continue_on: Option<String>,
    /// The project it's in (its repo folder's name or path), when that isn't the one this work
    /// was about. Such a step becomes a card of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project: Option<String>,
    /// Work since the card went up that already does this (set by monism, not workers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    #[ts(optional)]
    pub taken: Option<StepTaken>,
}

impl Report {
    fn with_status(status: ReportStatus, summary: impl Into<String>) -> Report {
        Report {
            status,
            summary: summary.into(),
            blocker: None,
            question: None,
            context: None,
            options: vec![],
            choices: vec![],
            recommendation: None,
            proof: None,
            checks: vec![],
            facts: vec![],
            next: vec![],
            refs: vec![],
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
    /// Its agent is out of usage: it waits, and resumes on its own when usage is back (the most
    /// important work first), or when you move it to another agent.
    Queued,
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
    /// The signal (usually a message of yours) whose handling started it.
    #[serde(default)]
    pub signal_id: Option<SignalId>,
    /// What the worker was last asked, until its turn ends: asked again if usage ran out first.
    #[serde(default)]
    pub pending_prompt: Option<String>,
}

/// What one model step used (a lead step, or one turn of a worker), per model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StepUse {
    pub models: Vec<TokenUse>,
    /// How long the step took, in ms.
    pub duration_ms: Option<u64>,
    /// How much of that was waiting on the model, in ms.
    pub api_ms: Option<u64>,
}

/// One model's share of a step.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TokenUse {
    pub model: String,
    /// Input tokens not read from the cache.
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    /// Output tokens spent reasoning, when reported apart (also counted in `output_tokens`).
    pub reasoning_tokens: u64,
    /// When the agent prices it (Claude Code does).
    pub cost_usd: Option<f64>,
}

/// Usage over a period, for `monism usage`: totals per who, agent and model, and the tasks that
/// cost the most.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UsageReport {
    pub since: Time,
    pub totals: Vec<UsageTotal>,
    pub tasks: Vec<TaskUse>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UsageTotal {
    /// `lead` or `worker`.
    pub who: String,
    /// The worker's agent, or the account the lead thought with.
    pub agent: Option<String>,
    pub model: String,
    /// Lead steps or worker turns.
    pub steps: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub reasoning_tokens: u64,
    /// What the priced steps cost.
    pub cost_usd: f64,
    /// Steps the agent didn't price (Codex, the API).
    pub unpriced_steps: u64,
}

/// 1234 → "1.2k", 3400000 → "3.4M".
fn short(n: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a rounded display")]
    let f = n as f64;
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.1}k", f / 1e3),
        _ => format!("{:.1}M", f / 1e6),
    }
}

impl fmt::Display for UsageReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "USAGE since {}", self.since.format("%Y-%m-%d %H:%M UTC"))?;
        if self.totals.is_empty() {
            return writeln!(f, "  (nothing recorded)");
        }
        writeln!(
            f,
            "  {:<7} {:<20} {:<22} {:>6} {:>8} {:>10} {:>11} {:>8} {:>9}",
            "who", "agent", "model", "steps", "input", "cache read", "cache write", "output", "cost"
        )?;
        let mut cost = 0.0;
        for t in &self.totals {
            cost += t.cost_usd;
            let unpriced =
                if t.unpriced_steps > 0 { format!(" ({} unpriced)", t.unpriced_steps) } else { String::new() };
            writeln!(
                f,
                "  {:<7} {:<20} {:<22} {:>6} {:>8} {:>10} {:>11} {:>8} {:>9}{unpriced}",
                t.who,
                t.agent.as_deref().unwrap_or("-"),
                t.model,
                t.steps,
                short(t.input_tokens),
                short(t.cache_read_tokens),
                short(t.cache_write_tokens),
                short(t.output_tokens),
                format!("${:.2}", t.cost_usd)
            )?;
        }
        writeln!(f, "  total {:>100}", format!("${cost:.2}"))?;
        if !self.tasks.is_empty() {
            writeln!(f, "TASKS (most expensive first)")?;
            for t in &self.tasks {
                writeln!(
                    f,
                    "  {:<5} {:>8} {:>7} tokens {:>3} turns  {}",
                    t.task_id.to_string(),
                    format!("${:.2}", t.cost_usd),
                    short(t.tokens),
                    t.turns,
                    t.title
                )?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskUse {
    pub task_id: TaskId,
    pub title: String,
    pub turns: u64,
    pub tokens: u64,
    pub cost_usd: f64,
}

/// An agent (or the lead) ran out of usage: Claude's 5-hour or weekly limit, a Codex plan's.
/// Work on it waits until the limit resets, then resumes, most important first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UsageLimit {
    /// Which agent: `claude`, `claude-work`, `codex`, or `lead` for the lead itself.
    pub agent: String,
    /// When usage comes back, if the agent said.
    pub resets_at: Option<Time>,
    /// When it ran out.
    pub since: Time,
    /// What the agent said ("You've hit your 5-hour limit · resets 2:10am").
    pub message: String,
    /// Tasks waiting for it, in the order they'll resume.
    #[serde(default)]
    pub queued: Vec<TaskId>,
    /// When monism last tried whether usage is back.
    #[serde(default)]
    pub tried_at: Option<Time>,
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
    /// Why it needs deciding: what happened, what caused it, and what waits on it.
    #[serde(default)]
    pub context: Option<String>,
    pub options: Vec<String>,
    /// The options laid out: what each does, its pros and cons, whether it can be undone.
    #[serde(default)]
    pub choices: Vec<Choice>,
    pub recommendation: Option<String>,
    pub recommendation_reason: Option<String>,
    /// What you asked about it before deciding, with the answers.
    #[serde(default)]
    pub asked: Vec<Asked>,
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
    /// What it shows instead of describing: a tree, facts.
    #[serde(default)]
    pub visual: Option<Visual>,
}

/// A notification sent to you outside the brief.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Notification {
    pub priority: Priority,
    pub title: String,
    pub body: String,
}

/// How a card reads: news, good news, or a problem.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr, TS, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum CardTone {
    Info,
    Done,
    Alert,
}

impl CardTone {
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

/// Who put a card up: a rule (a task finished, got blocked, failed) or the lead itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr, TS)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum CardBy {
    Rule,
    Lead,
}

impl CardBy {
    pub fn as_str(self) -> &'static str {
        self.into()
    }
}

/// Something put in front of you that isn't a decision: a finished task with its proof, a
/// blocker, a finding. It stays until you (or the lead) dismiss it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Card {
    pub id: CardId,
    pub title: String,
    /// A few lines at most.
    pub body: Option<String>,
    pub tone: CardTone,
    pub task_id: Option<TaskId>,
    pub situation_id: Option<SituationId>,
    pub priority: Priority,
    /// Proof and references: PR, CI, docs.
    pub links: Vec<String>,
    /// What was verified, and the evidence on demand.
    #[serde(default)]
    pub checks: Vec<Check>,
    /// Key facts to scan instead of reading.
    #[serde(default)]
    pub facts: Vec<Fact>,
    /// Suggested next steps, one tap each.
    #[serde(default)]
    pub actions: Vec<NextStep>,
    /// What it shows instead of describing: a tree, facts.
    #[serde(default)]
    pub visual: Option<Visual>,
    /// The message of yours it answers, if it answers one.
    #[serde(default)]
    pub signal_id: Option<SignalId>,
    /// What it's about, shown as a chip: a project (`lenstica`) or where it came from
    /// (`production`, `slack`).
    #[serde(default)]
    pub project: Option<String>,
    /// Stays up after you act on it, because it's still critical (the lead decides). Acting on any
    /// other card retires it.
    #[serde(default)]
    pub keep: bool,
    /// The PRs and issues it's about.
    #[serde(default)]
    pub refs: Vec<WorkRef>,
    /// The work it came up in (a task's title), when it's a finding from that work rather than
    /// its result.
    #[serde(default)]
    pub origin: Option<String>,
    pub by: CardBy,
    pub created_at: Time,
    pub updated_at: Time,
}

/// An open decision card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NeedsYouItem {
    pub decision_id: DecisionId,
    pub task_id: Option<TaskId>,
    /// The title of the task that asked, if a task asked.
    pub task_title: Option<String>,
    /// The project of the task that asked.
    #[serde(default)]
    pub project: Option<String>,
    /// The PRs and issues the task is about.
    #[serde(default)]
    pub refs: Vec<WorkRef>,
    pub kind: DecisionKind,
    pub priority: Priority,
    pub question: String,
    /// Why it needs deciding: what happened, what caused it, and what waits on it.
    #[serde(default)]
    pub context: Option<String>,
    pub options: Vec<String>,
    /// The options laid out: what each does, its pros and cons, whether it can be undone.
    #[serde(default)]
    pub choices: Vec<Choice>,
    pub recommendation: Option<String>,
    pub recommendation_reason: Option<String>,
    /// What you asked about it before deciding, with the answers.
    #[serde(default)]
    pub asked: Vec<Asked>,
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
    /// The message of yours that started it, if one did.
    pub signal_id: Option<SignalId>,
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
    /// Everything else put in front of you, most urgent and newest first.
    #[serde(default)]
    pub cards: Vec<Card>,
    pub in_progress: Vec<TaskLine>,
    pub done: Vec<TaskLine>,
    pub blocked: Vec<TaskLine>,
    /// Your messages and answers the lead hasn't handled yet (it's "thinking" about these).
    #[serde(default)]
    pub pending: Vec<SignalId>,
    /// Agents out of usage (`lead`: the lead itself, so your messages wait).
    #[serde(default)]
    pub usage: Vec<UsageLimit>,
}

impl Brief {
    pub fn is_empty(&self) -> bool {
        self.needs_you.is_empty()
            && self.cards.is_empty()
            && self.in_progress.is_empty()
            && self.done.is_empty()
            && self.blocked.is_empty()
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
        if !self.cards.is_empty() {
            writeln!(f, "CARDS")?;
        }
        for card in &self.cards {
            write!(f, "  {} {} {} {}", card.id, card.priority, card.tone, card.title)?;
            if let Some(body) = &card.body {
                write!(f, ": {}", one_line(body, 100))?;
            }
            writeln!(f)?;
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
    use super::{Brief, Decision, DecisionId, LeadActivity, LeadMessage, Scope, SignalId, Task, TaskId, Time};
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

    /// `POST /v1/decisions/{id}/ask`: a question about a decision, answered in its chat.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct AskRequest {
        pub question: String,
    }

    /// Returned right away; the answer comes with the decision, in the brief.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct AskResponse {
        pub decision_id: DecisionId,
        /// Its place among the questions asked about the decision.
        pub index: u32,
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

    /// `POST /v1/cards/{id}/act`: start one of a card's next steps (by index).
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ActRequest {
        pub index: u32,
    }

    /// What `GET /v1/events` streams (server-sent events): the event name is the variant
    /// (`brief`, `message`), the data its JSON. A `brief` comes first and then whenever it
    /// changes; each new lead message comes once. Notifications come only to a client that asks
    /// for them (`?notify=true`, the desktop app), which then posts them instead of the daemon.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[serde(tag = "event", content = "data", rename_all = "snake_case")]
    #[ts(export)]
    pub enum StreamEvent {
        Brief(Brief),
        Message(LeadMessage),
        /// What the lead is doing now (`null` when it's idle).
        Activity(Option<LeadActivity>),
        /// Something to tell you outside the panel.
        Notification(crate::Notification),
    }

    impl StreamEvent {
        pub fn name(&self) -> &'static str {
            match self {
                StreamEvent::Brief(_) => "brief",
                StreamEvent::Message(_) => "message",
                StreamEvent::Activity(_) => "activity",
                StreamEvent::Notification(_) => "notification",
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
