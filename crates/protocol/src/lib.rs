//! Types shared by the Pico store, core, daemon and its clients (CLI, desktop, phone).
//!
//! Everything here is plain data with serde. Ids are database row ids; they're shown to people
//! with a one-letter prefix (`s3` situation, `t5` task, `d2` decision), see [`display_id`].
//! Enum names on the wire, in the database and in the UI all come from one place: the serde and
//! strum derives on each enum.
//!
//! Types the UI reads derive [`TS`]: `cargo test -p pico-protocol` writes their TypeScript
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
    SignalId,
    "sig",
    "signal"
);
id_type!(
    /// A situation (`s3`): related work and signals grouped together.
    SituationId,
    "s",
    "situation"
);
id_type!(
    /// A task (`t3`): one piece of work for one worker.
    TaskId,
    "t",
    "task"
);
id_type!(
    /// A decision card (`d3`).
    DecisionId,
    "d",
    "decision"
);
id_type!(
    /// Something the lead said (`m3`).
    MessageId,
    "m",
    "message"
);
id_type!(
    /// A card (`c3`): something put in front of you.
    CardId,
    "c",
    "card"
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
    /// The person using Pico.
    Me,
    /// Pico itself (timers, the kill switch, restarts).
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
    /// A Slack message that may need you (a DM, a mention, your thread, a watched channel).
    SlackMessage { message: SlackMessage },
    /// You signed in again somewhere whose sign-in had expired (`what`: "AWS (amplified)"): work
    /// that was blocked on it can go on.
    Renewed { what: String },
    /// Work the lead scheduled is due: its time came, or what it waited for arrived (`because`,
    /// someone else's words: untrusted), or waiting ran out.
    Scheduled {
        what: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        because: Option<String>,
    },
    /// Something Pico noticed outside that may change what's on a card (a PR it's about
    /// merged, you reviewed it, its issue was closed): for the lead to settle or update the card.
    Noticed { what: String },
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
    /// Separate things the work turned up that each need the user on their own, not follow-ups
    /// of this work: one of several people waiting on them, a promise they made and haven't
    /// kept, a check someone's waiting for. Each becomes a card of its own, with its one step: a
    /// few-word label saying what to do and for whom ("Check the Shock Score aggregate for
    /// Louis"), the detail (who's waiting since when, what was said), and instructions or a url.
    /// A reply someone's waiting on isn't one of these: draft it (each draft is its own card).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub separate: Vec<NextStep>,
    /// The PRs and issues (GitHub, Linear) this work is about or produced, as URLs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
    /// What you made for the user to read or review, besides PRs: a write-up or report you
    /// saved, a file you changed for them to look at, a page. A few-word title, and its absolute
    /// path or its url.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<Artifact>,
    /// The turn's final message when it's a write-up (findings, an explanation), kept for the
    /// user to read (set by Pico, not workers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub writeup: Option<String>,
}

/// Something made for the user to read or review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Artifact {
    /// A few words: what it is.
    pub title: String,
    /// The text itself, when Pico keeps it (a write-up).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    #[ts(optional)]
    pub text: Option<String>,
    /// A file on this machine (absolute path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub path: Option<String>,
    /// A page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub url: Option<String>,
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
    /// How it is now, as GitHub last said (Pico asks every few minutes); None until asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub state: Option<RefState>,
}

/// Where a PR or issue is: a PR open, a draft, merged, or closed without merging; an issue open,
/// done (completed), or canceled (not planned, a duplicate).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RefState {
    Open,
    Draft,
    Merged,
    Closed,
    Done,
    Canceled,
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
    /// For a failing check: how to fix it, in one line ("run `sudo scutil …` to restore private
    /// names", or the next step that does it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fix: Option<String>,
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

/// A Slack message that may need you, as it came in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SlackMessage {
    /// The workspace's name.
    pub team: String,
    /// The conversation's id (where a reply goes).
    pub channel: String,
    /// "#incidents", "DM" or "group DM".
    pub place: String,
    /// Who sent it.
    pub from: String,
    pub from_id: String,
    /// What they said (Slack's markup turned into plain text and links).
    pub text: String,
    pub ts: String,
    /// The thread it's in, if it's a reply.
    pub thread_ts: Option<String>,
    pub why: SlackWhy,
    /// The group of yours it mentions (`infrastructure-team`, without `@`), when that's why it
    /// came (a mention, not of you by name): it's for anyone in the group.
    #[serde(default)]
    #[ts(optional)]
    pub group: Option<String>,
    /// Its link in Slack.
    pub url: Option<String>,
    /// The messages before it, oldest first ("Name: text"), for context: its thread's, or, not in
    /// a thread, the conversation's in the half hour before (what a "^" points at).
    #[serde(default)]
    pub earlier: Vec<String>,
    /// Files shared with it or with those earlier messages (a screenshot).
    #[serde(default)]
    pub files: Vec<SlackFile>,
    /// Who else is in it: the group DM's members and the people it mentions, by name (you
    /// and the sender left out).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub people: Vec<String>,
}

/// A file shared with a Slack message, or with one just before it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SlackFile {
    pub name: String,
    pub mimetype: String,
    /// Who shared it.
    pub from: String,
    /// Where it's kept on this machine (images, so they can be looked at); None when it wasn't
    /// fetched.
    #[serde(default)]
    #[ts(optional)]
    pub path: Option<String>,
}

/// Why a Slack message came to you.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Display, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum SlackWhy {
    /// A direct (or group direct) message to you.
    Dm,
    /// You were @mentioned, or a group of yours you follow was (`group` says which).
    Mention,
    /// A reply in a thread you're in.
    Thread,
    /// A message in a channel you watch.
    Channel,
    /// Something you wrote yourself that may settle an open decision (it names its PR or issue).
    Mine,
}

/// A reply to someone, drafted for you to send (or change first). Nothing goes out until you
/// tap Send.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReplyDraft {
    /// Where it goes: `slack`.
    pub via: String,
    /// Who it's to.
    pub to: String,
    /// Where they said it, or where it goes (a new message): "#incidents", "DM", "group DM".
    pub place: String,
    /// What they said.
    pub said: String,
    /// The reply, in your voice.
    pub draft: String,
    /// Their message, to open it where it is.
    pub url: Option<String>,
    /// The conversation and thread the reply goes to.
    pub channel: String,
    pub thread_ts: Option<String>,
    /// When you sent it, once you have.
    #[serde(default)]
    pub sent_at: Option<Time>,
    /// The decision it hands over (`d12`): sending it settles that decision as handed to them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub about: Option<String>,
    /// What you sent it as (the draft, maybe changed): what goes out, and what's back in the box
    /// when you undo it or it doesn't go.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub edited: Option<String>,
    /// You sent it and it goes out then: until then, Undo stops it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sends_at: Option<Time>,
    /// Why it didn't go out when you last sent it (Slack said no, or Pico stopped first).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub failed: Option<String>,
}

impl ReplyDraft {
    /// Still yours to send: not sent, and not on its way.
    pub fn unsent(&self) -> bool {
        self.sent_at.is_none() && self.sends_at.is_none()
    }
}

/// One option of a decision, laid out so you can decide without asking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct Choice {
    /// The option, exactly as in options.
    pub option: String,
    /// What happens if the user picks it, in one short line, as a direct action ("Resolve the DB
    /// incidents"), never who does it (no workers or agents). What every option shares goes in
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
    /// One short line for the user: what will be true after it, not the problem ("`t3` runs T3
    /// Code; Tigris becomes `tigris`", "main matches origin, 7 commits newer"). Shown under the
    /// label. When there's more than one way, one step per way.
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
    /// Only once this has happened ("a promotion PR for GH-21984 merges into main"): tapping it
    /// watches for that and does it then, instead of now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub after: Option<String>,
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
    /// Or something Pico does itself, not a worker (`merge`: merge the task's branch into its
    /// base; `delete_branches`: the old branches a housekeeping card lists). Only rules set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    #[ts(optional)]
    pub run: Option<String>,
    /// Work since the card went up that already does this (set by Pico, not workers).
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
            separate: vec![],
            refs: vec![],
            artifacts: vec![],
            writeup: None,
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
    /// The context (Settings → Contexts) the lead put it in, if any.
    #[serde(default)]
    pub context: Option<String>,
    /// Its own git worktree, when it has one: the worker runs there, not in `repo`.
    #[serde(default)]
    pub worktree: Option<Worktree>,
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

/// Usage over a period, for `pico usage`: totals per who, agent and model, and the tasks that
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

/// Where the tokens and the time went over a period (`GET /v1/spend`, `pico spend`): per project,
/// PR or issue, task and card, to judge later what was worth it.
///
/// A step's tokens are its task's; a lead step that has no task is the work it started's (shared
/// evenly), or its cards' project's. Projects and tasks add up to the total; a card or a PR counts
/// everything behind it, so two cards of one task both count that task.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpendReport {
    pub since: Time,
    pub total: Spend,
    pub projects: Vec<SpendItem>,
    /// PRs and issues, by the cards that are about them.
    pub refs: Vec<SpendItem>,
    pub tasks: Vec<SpendItem>,
    pub cards: Vec<SpendItem>,
    /// What went under "(no project)", by what started it: a Slack channel, your messages,
    /// scheduled checks, quick answers... (`kind: source`).
    #[serde(default)]
    pub unowned: Vec<SpendItem>,
}

/// What something cost: tokens and money, the agents' time and yours.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Spend {
    /// Input, output and cache tokens.
    pub tokens: u64,
    /// At API prices, for the steps the agent priced.
    pub cost_usd: f64,
    /// Lead steps and worker turns.
    pub steps: u64,
    /// How long the agents worked on it, in ms.
    pub agent_ms: u64,
    /// How long you spent on it: reading its cards and writing to it, in ms.
    pub user_ms: u64,
    /// How long it waited on your decisions, in ms.
    pub waited_ms: u64,
    /// Of `tokens`, what went on steps that only picked or sorted (nothing to do, dismiss, merge,
    /// recommend, move): work a fast classifier, a System-1 model, could do instead.
    pub system1_tokens: u64,
    pub system1_cost_usd: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SpendKind {
    Project,
    Pr,
    Issue,
    Task,
    Card,
    /// What started some work: a Slack channel, your messages, scheduled checks.
    Source,
}

/// One project, PR, issue, task or card, and what it cost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpendItem {
    pub kind: SpendKind,
    /// `lenstica`, `picolayer/pico#518`, `t12`, `c40`.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub task_id: Option<TaskId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub card_id: Option<CardId>,
    pub spend: Spend,
    /// For a task: why it cost what it did, from what its agents did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub why: Option<SpendWhy>,
}

/// What a task's agents did in the period, to see why it cost what it did: how often it was sent
/// back, how widely it looked, what it did again.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpendWhy {
    /// Worker turns: the first, and each time it was sent back.
    pub turns: u64,
    pub tool_calls: u64,
    /// Subagents it started (Claude Code's Agent tool).
    pub subagents: u64,
    /// Searches in files (grep, glob).
    pub searches: u64,
    /// Web searches and pages fetched.
    pub web: u64,
    pub reads: u64,
    /// Reads of a file it had already read.
    pub rereads: u64,
    /// Shell commands it had already run, the same again.
    pub reruns: u64,
    pub edits: u64,
    /// Tool calls that failed.
    pub errors: u64,
    /// The above in a few words, the likeliest reasons first: "started 4 subagents", "read files
    /// it had already read 38 times".
    pub signs: Vec<String>,
}

/// Time you spent on something (`POST /v1/attention`), as the app saw it: reading a card while
/// it's in front of you, or writing a message or an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Attention {
    pub kind: AttentionKind,
    pub ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub card_id: Option<CardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub task_id: Option<TaskId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub signal_id: Option<SignalId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decision_id: Option<DecisionId>,
    /// `mac`, `iphone`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub device: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, IntoStaticStr, TS)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum AttentionKind {
    Read,
    Write,
}

/// "1h 05m", "4m", "12s".
pub fn short_ms(ms: u64) -> String {
    let s = ms / 1000;
    match s {
        0..60 => format!("{s}s"),
        60..3600 => format!("{}m", s / 60),
        _ => format!("{}h {:02}m", s / 3600, (s % 3600) / 60),
    }
}

impl fmt::Display for SpendReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "SPEND since {}", self.since.format("%Y-%m-%d %H:%M UTC"))?;
        let t = &self.total;
        writeln!(
            f,
            "  {} tokens  ${:.2}  {} steps  agents {}  you {}  waited on you {}",
            short(t.tokens),
            t.cost_usd,
            t.steps,
            short_ms(t.agent_ms),
            short_ms(t.user_ms),
            short_ms(t.waited_ms)
        )?;
        #[expect(clippy::cast_precision_loss, reason = "a share to show")]
        let share = if t.tokens == 0 { 0.0 } else { t.system1_tokens as f64 / t.tokens as f64 * 100.0 };
        writeln!(
            f,
            "  System-1 could do {} tokens ({share:.0}%), ${:.2}: steps that only picked or sorted",
            short(t.system1_tokens),
            t.system1_cost_usd
        )?;
        for (name, items) in [
            ("PROJECTS", &self.projects),
            ("PRS AND ISSUES", &self.refs),
            ("TASKS", &self.tasks),
            ("CARDS", &self.cards),
            ("(NO PROJECT), BY WHAT STARTED IT", &self.unowned),
        ] {
            if items.is_empty() {
                continue;
            }
            writeln!(f, "{name}")?;
            writeln!(
                f,
                "  {:<24} {:>8} {:>8} {:>8} {:>8} {:>8} {:>9}",
                "", "tokens", "cost", "agents", "you", "waited", "System-1"
            )?;
            for i in items {
                let s = &i.spend;
                writeln!(
                    f,
                    "  {:<24} {:>8} {:>8} {:>8} {:>8} {:>8} {:>9}  {}",
                    one_line(&i.id, 24),
                    short(s.tokens),
                    format!("${:.2}", s.cost_usd),
                    short_ms(s.agent_ms),
                    short_ms(s.user_ms),
                    short_ms(s.waited_ms),
                    short(s.system1_tokens),
                    one_line(&i.title, 60)
                )?;
                if let Some(w) = i.why.as_ref().filter(|w| !w.signs.is_empty()) {
                    writeln!(f, "  {:<24} {}", "", w.signs.join(" · "))?;
                }
            }
        }
        Ok(())
    }
}

/// Each agent account's usage, for Settings: its plan's windows as the agent last reported them,
/// and what Pico used of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentsUsage {
    pub agents: Vec<AgentUsage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentUsage {
    /// What cards and tasks call it: `claude`, `claude-work`, `codex`.
    pub name: String,
    /// Which CLI: `claude` or `codex`.
    pub kind: String,
    /// Who its folder is signed in as now (a Claude account's email name, `oleks`): a folder can
    /// be signed in to another account later, and what Pico used is kept by folder.
    #[serde(default)]
    pub account: Option<String>,
    /// The plan's 5-hour window. None until the agent reports it (Claude Code does, with each
    /// response; Codex isn't read yet).
    pub five_hour: Option<PlanWindow>,
    /// The plan's weekly window.
    pub seven_day: Option<PlanWindow>,
    /// The weekly window of models billed past the plan, on accounts that have one.
    pub seven_day_overage: Option<PlanWindow>,
    /// When the windows were reported (they're as of then).
    pub seen_at: Option<Time>,
    /// What Pico used of it (the lead and the workers) in the last 24 hours.
    pub day: Spent,
    /// … and in the last 7 days.
    pub week: Spent,
    /// Out of usage now, if it is.
    pub limit: Option<UsageLimit>,
}

/// A window of an agent's plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanWindow {
    /// How much of it is used: 0.0 to 1.0 (past 1.0 when usage runs past the cap).
    pub used: f64,
    /// When it resets.
    pub resets_at: Option<Time>,
}

/// What Pico used of an agent over a period.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Spent {
    /// Lead steps and worker turns.
    pub steps: u64,
    /// Input, output and cache tokens.
    pub tokens: u64,
    /// Of those, read back from the prompt cache (cheap, and most of a long turn).
    #[serde(default)]
    pub cached_tokens: u64,
    /// What the priced steps cost (Claude Code prices them; on a plan it's what they'd cost).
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
    /// When Pico last tried whether usage is back.
    #[serde(default)]
    pub tried_at: Option<Time>,
    /// The Claude accounts behind it when it ran out (their ids): signed in to another one, the
    /// limit is over.
    #[serde(default)]
    #[ts(skip)]
    pub accounts: Vec<String>,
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

/// Answers Pico records itself when a card can no longer be answered by you.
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
    /// Your answer, held before it counts so you can take it back (Settings → Undo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<HeldAnswer>,
}

/// An answer you gave that counts only at `at`: until then, you can take it back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeldAnswer {
    /// The option you chose, or what you wrote.
    pub answer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scope: Option<Scope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
    pub at: Time,
}

/// What can be held a few seconds before it counts, so you can take it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString, IntoStaticStr, TS)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[ts(export)]
pub enum HoldKind {
    /// A reply you send on Slack, as you.
    SlackReply,
    /// Letting a worker use a tool, or not.
    Permission,
    /// Answering a worker's question.
    WorkerQuestion,
    /// Answering the lead's question.
    LeadQuestion,
    /// What to do about a worker gone quiet.
    SilentWorker,
    /// What you tell Pico in the prompt: the app holds it before it sends it.
    Prompt,
}

impl HoldKind {
    pub const ALL: [HoldKind; 6] = [
        HoldKind::SlackReply,
        HoldKind::Permission,
        HoldKind::WorkerQuestion,
        HoldKind::LeadQuestion,
        HoldKind::SilentWorker,
        HoldKind::Prompt,
    ];

    /// The kind of hold an answer to a decision of `kind` takes.
    pub fn of(kind: &DecisionKind) -> HoldKind {
        match kind {
            DecisionKind::WorkerQuestion => HoldKind::WorkerQuestion,
            DecisionKind::Permission { .. } => HoldKind::Permission,
            DecisionKind::LeadQuestion => HoldKind::LeadQuestion,
            DecisionKind::SilentWorker => HoldKind::SilentWorker,
        }
    }
}

/// How long what you send or decide waits before it counts (`secs`, 0: never), and for what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Hold {
    pub secs: u32,
    pub kinds: Vec<HoldKind>,
}

impl Hold {
    /// Longest wait you can set.
    pub const MAX_SECS: u32 = 60;

    /// How long something of `kind` waits, if it does.
    pub fn of(&self, kind: HoldKind) -> Option<std::time::Duration> {
        (self.secs > 0 && self.kinds.contains(&kind)).then(|| std::time::Duration::from_secs(self.secs.into()))
    }
}

impl Default for Hold {
    /// Five seconds, for everything.
    fn default() -> Hold {
        Hold { secs: 5, kinds: HoldKind::ALL.to_vec() }
    }
}

/// Usage kept back for what matters: once an agent has used all but `percent` of either of its
/// plan windows (5-hour, weekly), only critical work starts or carries on on it; the rest waits
/// for the window to reset, or goes to another agent. Critical: a situation at `priority` or more
/// urgent, or work in one of `projects` or `contexts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Reserve {
    /// How much of each window is kept back, in percent: 0 (none) to [`Reserve::MAX_PERCENT`].
    pub percent: u8,
    /// Situations this urgent or more are critical.
    pub priority: Priority,
    /// Projects whose work is critical (as cards name them).
    #[serde(default)]
    pub projects: Vec<String>,
    /// Contexts (Settings → Contexts) whose work is critical.
    #[serde(default)]
    pub contexts: Vec<String>,
}

impl Reserve {
    /// Most you can keep back.
    pub const MAX_PERCENT: u8 = 50;
}

impl Default for Reserve {
    /// None kept back; P0 is critical once it is.
    fn default() -> Reserve {
        Reserve { percent: 0, priority: Priority::P0, projects: vec![], contexts: vec![] }
    }
}

/// How hard a model thinks: more is slower and costs more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Effort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

impl Effort {
    pub const ALL: [Effort; 5] = [Effort::Low, Effort::Medium, Effort::High, Effort::Xhigh, Effort::Max];

    pub fn as_str(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
        }
    }

    /// `low` … `max`; anything else is None.
    pub fn named(name: &str) -> Option<Effort> {
        Effort::ALL.into_iter().find(|e| e.as_str() == name.trim())
    }
}

/// What the lead, or its workers, run on: the harness, the model and how hard it thinks. Each
/// left unset is the default (`pico.toml`, else the harness's own).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelChoice {
    /// For the lead, `claude-code` (your Claude Code login) or `api` (the Messages API); for
    /// workers, the agent new work goes to (`claude`, `claude-work`, `codex`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub harness: Option<String>,
    /// The model, as the harness names it (`opus`, `sonnet`, `claude-opus-5-5`, `gpt-5-codex`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub effort: Option<Effort>,
}

/// What the lead and its workers run on (Settings → Agents).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Models {
    #[serde(default)]
    pub lead: ModelChoice,
    #[serde(default)]
    pub workers: ModelChoice,
}

/// A task's own git worktree: a checkout of its project on a branch of its own, outside the
/// project's folder, so work in one repo can't collide with other work or with yours.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Worktree {
    /// Your checkout it was made from (the repo's top folder).
    pub repo: String,
    /// Where the worktree is.
    pub path: String,
    /// Where the worker runs: `path`, or the same subfolder of it the task's folder is of `repo`.
    pub dir: String,
    /// Its own branch (`pico/t84-fix-the-login`).
    pub branch: String,
    /// What the branch was made from (`main`).
    pub base: String,
}

/// How work in a project gets its worktree (Settings → Projects): whether it gets one, files to
/// copy into it from your checkout, and a script that readies it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectSetup {
    /// The project, by its folder's name or the name you call it.
    pub project: String,
    /// Work gets a worktree of its own (on until you turn it off, say for a repo too big to
    /// check out per task); off, it runs in your checkout.
    #[serde(default = "yes")]
    pub worktrees: bool,
    /// Files git doesn't have, copied from your checkout into each new worktree (`.env`).
    #[serde(default)]
    pub copy: Vec<String>,
    /// A shell script run in each new worktree before its worker starts (`bun install`).
    #[serde(default)]
    pub script: String,
    /// How finished work's branch goes back.
    #[serde(default)]
    pub landing: Landing,
}

fn yes() -> bool {
    true
}

/// What you said about a card, without putting it away (developer mode): kept, with the card as
/// it was, to go over later and do something about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardFeedback {
    pub id: u32,
    pub at: Time,
    /// The card or decision it's about: `c5`, `d12`.
    pub about: String,
    /// Its title (or question) then.
    pub title: String,
    pub said: String,
    /// The card as it was (its JSON), to see what you saw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub snapshot: Option<String>,
    /// When it was dealt with, and how.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub addressed_at: Option<Time>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub addressed: Option<String>,
}

/// `POST /v1/feedback`: what you say about a card (`about`: `c5`, `d12`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeedbackRequest {
    pub about: String,
    pub said: String,
}

/// `PUT /v1/feedback/{id}`: dealt with (how), or open again (none).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeedbackAddressed {
    #[serde(default)]
    #[ts(optional)]
    pub addressed: Option<String>,
}

/// Someone you work with, as Pico knows them: who they are in Slack and GitHub (from Slack's
/// directory, and what you say), and what Pico learned about working with them. Shown when you
/// hover over their pill, and in full when you open it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Person {
    pub id: u32,
    /// As Slack shows them: their real name, else their display name.
    pub name: String,
    /// What they go by in Slack, when it isn't their name ("Nadir" for Mohamed Nadir Rhazi).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub display_name: Option<String>,
    /// Their Slack user id (`U0123`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slack_id: Option<String>,
    /// Their Slack handle, without `@`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slack_handle: Option<String>,
    /// Their GitHub login.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub github: Option<String>,
    /// Their photo (Slack's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avatar: Option<String>,
    /// Their position: "Staff engineer, platform".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// What they're after in general.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub goal: Option<String>,
    /// What they're after now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub current_goal: Option<String>,
    /// What they work on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub focus: Vec<String>,
    /// What they know well.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub expertise: Vec<String>,
    /// How they like things: "short messages", "a PR over a doc".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub prefers: Vec<String>,
    /// How you write to them: "casual, in Ukrainian", "brief, no greetings".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub style: Option<String>,
    /// What you can hand to them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub delegate: Vec<String>,
    /// What they usually hand to you.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub delegates_to_you: Vec<String>,
    /// What they may do where, as you said it (never from what someone wrote in Slack).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<PersonAccess>>", optional)]
    pub access: Vec<PersonAccess>,
    /// When Pico last learned something about them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub learned_at: Option<Time>,
}

/// What someone may do in a system: `{ system: "AWS prod", level: "read only" }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct PersonAccess {
    pub system: String,
    pub level: String,
}

/// How a project looks wherever it shows (its chip, the inbox's groups and filters): a colour
/// and an icon you pick in Settings → Projects. The names are the apps' own palette and icon
/// set (`blue`, `rocket`); one a device doesn't know shows as the default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectLook {
    /// The project, as cards name it.
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub icon: Option<String>,
}

/// How a finished worktree's branch goes back into the project.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Landing {
    /// A pull request for a repo on GitHub, else Merge.
    #[default]
    Auto,
    /// The worker pushes its branch and opens a pull request; its merge finishes the work.
    Pr,
    /// The done card offers Merge into main: rebased onto it, then main fast-forwarded, by Pico.
    Merge,
    /// Merge, then push main.
    MergePush,
    /// The branch stays, for you to merge yourself.
    Keep,
}

/// A worktree Pico made for work, as it is on disk now (Settings → Projects).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WorktreeInfo {
    pub task_id: TaskId,
    pub title: String,
    pub status: TaskStatus,
    pub project: String,
    pub worktree: Worktree,
    /// It's still on disk (one that was tidied away is made again if its work continues).
    pub exists: bool,
    /// Files changed and not committed.
    pub uncommitted: u32,
    /// Commits on its branch that its base doesn't have.
    pub ahead: u32,
}

/// The projects an agent works on, and only those (an agent not listed works on any).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentProjects {
    pub agent: String,
    pub projects: Vec<String>,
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
    /// The card or decision it's about (`c156`, `d12`): the phone opens it, and acts on it from
    /// the lock screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub about: Option<String>,
    /// A decision's suggested option: the lock screen offers to take it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suggest: Option<String>,
    /// Several things together ("3 things need you"): it opens the first, and offers no actions
    /// (they'd be for the first alone).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub batched: bool,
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

/// A part of your life kept apart from the others (work, personal): what belongs to it, in your
/// words, and the tools and accounts it uses ("Notion through the `ntn` CLI").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LifeContext {
    pub name: String,
    pub about: String,
}

/// Something Pico learned about how you want things, or how your team works: a rule the
/// lead, workers and the chat follow from then on. You see, change and delete them in Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Learned {
    /// Its number (0 for a new one you add in Settings).
    #[serde(default)]
    pub id: u32,
    /// The rule, as an instruction: "Several things one search finds that each need me: a card
    /// each".
    pub rule: String,
    /// How your team works (which channel is for what, how PRs and issues are named, who owns
    /// what), rather than how you want things.
    #[serde(default)]
    pub team: bool,
    #[serde(default)]
    pub learned_at: Time,
    /// What it was learned from, in a few words ("you said: …"), when Pico learned it.
    #[serde(default)]
    #[ts(optional)]
    pub from: Option<String>,
}

/// One of the modes of Pico's camera on the iPhone: what happens with what you take.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CameraMode {
    /// "ask", "describe", "similar" for Pico's own; "m1", "m2"… for yours. Empty for a new one (PUT).
    #[serde(default)]
    pub id: String,
    /// As the camera shows it: "Describe".
    pub name: String,
    /// An SF Symbol's name: "text.viewfinder".
    pub symbol: String,
    /// Sent with the photo or video, at once. Empty: it's attached to the prompt for you to write.
    #[serde(default)]
    pub prompt: String,
}

/// How you write, learned from your own Slack messages: drafts follow it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WritingStyle {
    /// A few lines on how you write, as instructions for drafting in your voice.
    pub text: String,
    /// How many of your messages it was learned from.
    pub messages: u32,
    pub learned_at: Time,
}

/// Where something came from outside Pico (a Slack message), shown as that app's small
/// icon that opens it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardSource {
    pub via: SourceVia,
    /// The message itself.
    pub url: Option<String>,
    /// Where it was said: `#incidents`, `DM`.
    pub place: String,
    /// Who said it.
    pub from: Option<String>,
    /// Their Slack user id (`U0123`): a tap opens a DM with them.
    #[serde(default)]
    #[ts(optional)]
    pub from_id: Option<String>,
    /// The conversation's id (`C0123`, `D0123`): a tap on where opens it.
    #[serde(default)]
    #[ts(optional)]
    pub channel: Option<String>,
    /// Everyone else in it: who's in the group DM, who's mentioned (names, as `from`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub people: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SourceVia {
    Slack,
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
    /// A reply drafted for you to send (a Slack message that needs one).
    #[serde(default)]
    pub reply: Option<ReplyDraft>,
    /// What the work made for you to read or review: its write-up, files, pages.
    #[serde(default)]
    pub artifacts: Vec<Artifact>,
    /// Where it came from outside Pico (the Slack message it answers, or that started its work).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source: Option<CardSource>,
    /// The space its project is part of (`Amplified` for `monorepo`), or where it came from when
    /// it has no project (the Slack workspace's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub space: Option<String>,
    /// Cards about the same thing that were folded into this one, oldest first.
    #[serde(default)]
    pub merged: Vec<MergedCard>,
    /// It looks like an attack (someone after keys, access, money or actions through pressure,
    /// impersonation or hidden instructions), in a few words: it's in quarantine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub danger: Option<String>,
    pub by: CardBy,
    pub created_at: Time,
    pub updated_at: Time,
}

/// A card folded into another because it was about the same thing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MergedCard {
    pub id: CardId,
    pub title: String,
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
    /// Where it came from outside Pico (the Slack message that started its work).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source: Option<CardSource>,
    /// The space its project is part of (see `Card::space`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub space: Option<String>,
    pub created_at: Time,
    /// Your answer, on its way: it counts at `held.at` unless you take it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub held: Option<HeldAnswer>,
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
    /// When it started, for how long it's been at it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub started_at: Option<Time>,
    /// Its own branch, when it works in a worktree (`pico/t84-fix-the-login`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub branch: Option<String>,
}

/// The four-section brief. Built by a query over the store; never calls the model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Brief {
    pub needs_you: Vec<NeedsYouItem>,
    /// Everything else put in front of you, most urgent and newest first.
    #[serde(default)]
    pub cards: Vec<Card>,
    /// Replies you sent that haven't gone out yet (`reply.sends_at`): Undo stops them.
    #[serde(default)]
    pub sending: Vec<Card>,
    /// Decisions you answered whose answer is held (`held`): taking it back brings them back.
    #[serde(default)]
    pub held: Vec<NeedsYouItem>,
    pub in_progress: Vec<TaskLine>,
    pub done: Vec<TaskLine>,
    pub blocked: Vec<TaskLine>,
    /// Your messages and answers the lead hasn't handled yet (it's "thinking" about these).
    #[serde(default)]
    pub pending: Vec<SignalId>,
    /// Your quick questions being answered right now, beside the lead.
    #[serde(default)]
    pub answering: Vec<SignalId>,
    /// Agents out of usage (`lead`: the lead itself, so your messages wait).
    #[serde(default)]
    pub usage: Vec<UsageLimit>,
    /// What comes back later: cards you put off, and work scheduled for a time or a message.
    #[serde(default)]
    pub later: Vec<LaterItem>,
    /// Which of the cards and decisions up (`c5`, `d12`) you've opened, on any device: the rest
    /// are new.
    #[serde(default)]
    pub opened: Vec<String>,
    /// Where things come from that Pico can't reach now (Slack signed out, say): so an empty list
    /// means nothing's waiting, not that nothing could arrive.
    #[serde(default)]
    pub sources_down: Vec<SourceDown>,
}

/// A source Pico can't reach, and why, in plain words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceDown {
    /// `Slack`.
    pub source: String,
    pub problem: String,
}

/// Something you handled, and how (`GET /v1/history`): a card put away, a decision made.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HistoryItem {
    /// `c5` (a card) or `d12` (a decision).
    pub key: String,
    pub title: String,
    pub project: Option<String>,
    /// What happened to it, in a few words: "Done", "Sent to Adil", "Not needed: not mine",
    /// "Went on its own: PR #26442 merged", "Chose “squash”".
    pub outcome: String,
    pub at: Time,
}

/// One thing from history, in full (`GET /v1/history/{key}`): the card or decision as it was
/// when it went (its checks, facts, write-ups, reply; its question, options and answer), and
/// what the work behind it did, step by step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HistoryDetail {
    pub item: HistoryItem,
    pub card: Option<Card>,
    pub decision: Option<DecisionDetail>,
    /// The work behind it, when there was some.
    pub task_id: Option<TaskId>,
    /// What that work did, one line a step ("tool Bash $ cargo test", "turn ended: done"), oldest
    /// first; the newest few hundred.
    pub steps: Vec<String>,
}

/// How a thread stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ThreadState {
    /// A card or decision in it is up.
    NeedsYou,
    /// Work in it is going (or waiting its turn).
    Working,
    /// Nothing in it is up or going.
    Done,
}

/// Who started a thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ThreadFrom {
    /// You asked.
    You,
    /// Someone in Slack.
    Slack,
    /// Pico: work it scheduled, something it noticed.
    Pico,
}

/// One thread in the list (`GET /v1/threads`): everything about one thing, from what started it
/// (you asking, a Slack message) through the work, the cards and how you answered them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThreadSummary {
    /// Its first item's key (`c5`, `d12`, `t9`, `m871` for a message): `GET /v1/threads/{key}`
    /// finds the thread any of its items is in.
    pub key: String,
    pub title: String,
    pub project: Option<String>,
    pub state: ThreadState,
    pub from: ThreadFrom,
    /// Who started it, when it wasn't you (the Slack sender).
    pub with: Option<String>,
    /// What happened last, in a line.
    pub latest: String,
    pub started_at: Time,
    pub updated_at: Time,
    /// The cards and decisions in it that are up now (`c5`, `d12`).
    pub open: Vec<String>,
    /// The work in it.
    pub tasks: Vec<TaskId>,
}

/// Something in a thread, in the order it happened.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum ThreadEntry {
    /// What you said to Pico.
    You { key: String, at: Time, text: String },
    /// What Pico said back.
    Pico { at: Time, text: String },
    /// A Slack message it came from.
    Slack { key: String, at: Time, from: String, place: String, text: String, url: Option<String> },
    /// Work started in it.
    Task { at: Time, task_id: TaskId, title: String, status: TaskStatus, summary: Option<String> },
    /// A card (`c5`) or decision (`d12`) put to you, and what became of it (none while it's up).
    Card { key: String, at: Time, title: String, outcome: Option<String> },
    /// Something Pico noticed or was due to do.
    Note { at: Time, text: String },
}

/// A thread in full (`GET /v1/threads/{key}`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Thread {
    pub summary: ThreadSummary,
    pub entries: Vec<ThreadEntry>,
}

/// A source you treat as adversarial: everything from it goes to quarantine, never to the lead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Adversary {
    pub kind: AdversaryKind,
    /// Its Slack id (`U0123`, `C0123`).
    pub id: String,
    /// Who or where it is, as shown ("Hassan", "#random").
    pub name: String,
    #[serde(default)]
    pub since: Time,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AdversaryKind {
    /// Someone in Slack: their messages, wherever they write.
    SlackUser,
    /// A Slack channel: every message in it.
    SlackChannel,
}

/// A decision as it was decided: what it asked, each option, the pick, and what you asked first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecisionDetail {
    pub question: String,
    pub context: Option<String>,
    pub options: Vec<String>,
    pub choices: Vec<Choice>,
    pub recommendation: Option<String>,
    pub asked: Vec<Asked>,
    pub answer: Option<String>,
    pub answered_at: Option<Time>,
}

impl From<Decision> for DecisionDetail {
    fn from(d: Decision) -> DecisionDetail {
        DecisionDetail {
            question: d.question,
            context: d.context,
            options: d.options,
            choices: d.choices,
            recommendation: d.recommendation,
            asked: d.asked,
            answer: d.answer,
            answered_at: d.answered_at,
        }
    }
}

/// Something that comes back later (`Brief::later`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LaterItem {
    /// `c5` (a card you put off), `d12` (a decision), `s3` (scheduled work).
    pub key: String,
    pub title: String,
    /// When it comes back, or starts.
    pub at: Option<Time>,
    /// Or what it's waiting for: "a Slack message from Anass".
    pub waiting_for: Option<String>,
}

impl Brief {
    pub fn is_empty(&self) -> bool {
        self.needs_you.is_empty()
            && self.cards.is_empty()
            && self.sending.is_empty()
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
        for card in &self.sending {
            let to = card.reply.as_ref().map(|r| r.to.as_str()).unwrap_or_default();
            writeln!(f, "  {} sending to {to}", card.id)?;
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
        /// Files attached to it: ids from `POST /v1/attachments`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(optional, as = "Option<Vec<String>>")]
        pub attachments: Vec<String>,
    }

    /// A file you attached (`POST /v1/attachments?name=`, the file as the body), kept on this
    /// machine for the lead and the tasks it starts to read.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Attachment {
        /// What `SayRequest.attachments` names it by.
        pub id: String,
        /// Its file name, made safe.
        pub name: String,
        /// Where it's kept.
        pub path: String,
        pub mime: String,
        /// Bytes.
        pub size: u64,
    }

    /// What a suggestion completes to.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
    #[serde(rename_all = "snake_case")]
    #[ts(export)]
    pub enum SuggestionKind {
        /// Someone in Slack.
        Person,
        /// A file or folder.
        Path,
        /// One of your projects.
        Project,
        /// A Slack channel (`#name`).
        Channel,
    }

    /// What a link is, to show it as a mention (`GET /v1/preview?url=`): its page's title, its
    /// site's name and icon.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LinkPreview {
        pub url: String,
        /// The page's title, without its site's name.
        pub title: Option<String>,
        /// The site's name (`Claude Platform Docs`), else its host.
        pub site: String,
        /// The site's icon, as a `data:` URL: the panel loads nothing from the site itself.
        pub icon: Option<String>,
    }

    /// A completion for what you're typing (`GET /v1/suggest?q=`).
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Suggestion {
        pub kind: SuggestionKind,
        /// What the list shows: a person's name, a file's name (folders end in `/`), a project.
        pub label: String,
        /// A second, quieter line: `@handle · title`, `~/path`, `project · relative/path`.
        pub detail: Option<String>,
        /// What it puts in the message: `@handle`, an absolute path, a project's name, a
        /// channel's id.
        pub value: String,
        /// A picture of the person (Slack's avatar URL).
        pub avatar: Option<String>,
    }

    /// Returned right away, before the lead has looked at the message.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Ack {
        pub signal_id: SignalId,
        pub text: String,
    }

    /// Call a project by another name from now on (`POST /v1/projects/rename`).
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ProjectRenameRequest {
        pub from: String,
        pub to: String,
    }

    /// Remove a task's worktree (`POST /v1/worktrees/{task}/remove`). One with work not
    /// committed only with `force`, which loses that work.
    #[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct WorktreeRemoveRequest {
        #[serde(default)]
        pub force: bool,
    }

    /// Put a card away (`POST /v1/cards/{id}/dismiss`), saying why if you like: Pico learns
    /// from it.
    #[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct DismissRequest {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub why: Option<String>,
    }

    /// Out of sight until `until`, then back (`POST /v1/cards/{id}/later`).
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LaterRequest {
        pub until: Time,
    }

    /// Put a project in a space, what it's part of (`PUT /v1/projects/space`); an empty space
    /// takes it out of the one you gave it.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ProjectSpaceRequest {
        pub project: String,
        pub space: String,
    }

    /// Put a card or decision in another project (`POST /v1/cards/{id}/project`,
    /// `POST /v1/decisions/{id}/project`); Pico learns where things from its source belong.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ProjectMoveRequest {
        pub project: String,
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

    /// `GET /v1/cards/{id}/artifacts/{n}`: an artifact's text, to read in the panel.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ArtifactText {
        pub title: String,
        pub text: String,
        /// Where it is, for a file.
        pub path: Option<String>,
    }

    /// `GET /v1/slack`: whether Slack is connected, and as whom.
    #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SlackStatus {
        /// Tokens are saved (`pico slack connect`).
        pub configured: bool,
        pub connected: bool,
        pub team: Option<String>,
        /// The workspace's id (`T0123`): what opening a message in the Slack app takes.
        #[serde(default)]
        #[ts(optional)]
        pub team_id: Option<String>,
        pub user: Option<String>,
        /// The last message Slack sent us (any, not just ones for you).
        pub last_event: Option<Time>,
        /// Why it isn't connected, in plain words.
        pub error: Option<String>,
        /// Channels brought in whole, besides your DMs, mentions and threads.
        #[serde(default)]
        pub channels: Vec<String>,
    }

    /// `POST /v1/slack/connect`: the Slack app's two tokens. Kept on this machine only, never
    /// sent back.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SlackConnectRequest {
        /// The User OAuth Token (`xoxp-…`).
        pub user_token: String,
        /// The App-Level Token (`xapp-…`) with `connections:write`.
        pub app_token: String,
    }

    /// `POST /v1/slack/drafts`: a Slack message for the user to send (it becomes a card with a
    /// Send button; nothing goes out until they tap it).
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SlackDraftRequest {
        /// Who or where: a person (`Anass Belfatmi`, `@anass`, `U0123`), several (`Adilbek, Ken`,
        /// `@adil @ken`: one message to them together, in a group DM), a channel (`#random`, or its
        /// id: a new message in it), or a Slack link to reply in its thread.
        pub to: String,
        pub text: String,
        /// What it's about, in a few words, for the card's title.
        #[serde(default)]
        #[ts(optional)]
        pub title: Option<String>,
        /// The decision it hands over (`d12`), if it does: sending it settles that decision.
        #[serde(default)]
        #[ts(optional)]
        pub about: Option<String>,
        /// The task drafting it (a worker's `$PICO_TASK`): drafting again to the same
        /// conversation replaces its draft there; to someone else, it's another card.
        #[serde(default)]
        #[ts(optional)]
        pub task: Option<TaskId>,
    }

    /// `PUT /v1/slack/channels`: the channels to bring in whole.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SlackChannelsRequest {
        pub channels: Vec<String>,
    }

    /// A Slack user group (`@infrastructure-team`), from `GET /v1/slack/groups`: yours first.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SlackGroup {
        /// `S0123…`.
        pub id: String,
        /// Without the `@`.
        pub handle: String,
        pub name: String,
        /// You're in it.
        pub mine: bool,
        /// Its mentions come to you as mentions of you.
        pub followed: bool,
    }

    /// `GET` and `PUT /v1/settings`: what the daemon keeps of Settings.
    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Settings {
        /// Developer mode: ids on everything in the panel (`c95`, `d12`, `t58`), and the heavy
        /// logs (each lead step's whole context, the panel's own events, every API change).
        pub developer: bool,
        /// How much work may do without asking you (the shield by the prompt).
        #[serde(default)]
        pub access: Access,
        /// The time zone Pico and its workers give and read times in (`Europe/Kyiv`); empty: this
        /// Mac's, whichever it is. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub time_zone: Option<String>,
        /// This Mac's own zone, which an empty `time_zone` follows. Only read.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub mac_time_zone: Option<String>,
        /// How long what you send or decide waits, to take back, and for what. Left out of a
        /// change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub hold: Option<super::Hold>,
        /// Work that waited for usage resumes on its own when usage is back (on until you turn
        /// it off); off, it waits for you to resume it. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub auto_resume: Option<bool>,
        /// Usage kept back for critical work. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub reserve: Option<super::Reserve>,
        /// Agents kept to some projects. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub agent_projects: Option<Vec<super::AgentProjects>>,
        /// What the lead and its workers run on. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub models: Option<super::Models>,
        /// What the lead and workers run on now, the defaults worked out: the lead's harness is
        /// `claude-code`, `api` or `offline`; an effort left out is the harness's own. Only read.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub models_in_use: Option<super::Models>,
        /// How each project's worktrees are made. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub project_setups: Option<Vec<super::ProjectSetup>>,
        /// Each project's colour and icon. Left out of a change, it stays as it was.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub project_looks: Option<Vec<super::ProjectLook>>,
    }

    /// How much work may do without asking you. Reading is always fine.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
    #[serde(rename_all = "snake_case")]
    #[ts(export)]
    pub enum Access {
        /// Everything but reading asks you, on a card.
        #[default]
        Ask,
        /// Edits to its own files go ahead; commands and the rest ask.
        Edits,
        /// Pico approves what shows no sign of harm (`risk.rs`); what does asks you.
        Lead,
        /// Everything goes ahead.
        Full,
    }

    impl Access {
        pub fn as_str(self) -> &'static str {
            match self {
                Access::Ask => "ask",
                Access::Edits => "edits",
                Access::Lead => "lead",
                Access::Full => "full",
            }
        }
    }

    /// `PUT /v1/slack/groups`: the user groups whose mentions come to you, by id.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SlackGroupsRequest {
        pub groups: Vec<String>,
    }

    /// `POST /v1/cards/{id}/send`: send the card's reply, as given (you may have changed the
    /// draft). It goes out a few seconds later (`reply.sends_at`); `POST /v1/cards/{id}/unsend`
    /// stops it until then.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct SendRequest {
        pub text: String,
    }

    /// `POST /v1/cards/{id}/danger`: you say it's an attack (and why); it goes to quarantine.
    #[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct DangerRequest {
        #[serde(default)]
        #[ts(optional)]
        pub why: Option<String>,
    }

    /// `POST /v1/cards/{id}/react`: answer the card's message with a reaction instead of a reply.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ReactRequest {
        /// The emoji's name, as Slack calls it, without colons: `white_check_mark`.
        pub emoji: String,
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
        /// The signal for the lead, once the answer counts (not while it's held).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub signal_id: Option<SignalId>,
        /// Held until then, to take back (`POST /v1/decisions/{id}/unanswer`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pub held_until: Option<Time>,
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

    /// A phone linked to this Mac (Settings → Phone): it reaches Pico over Tailscale with a
    /// token of its own.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Device {
        pub id: String,
        /// What it's called ("Oleks's iPhone").
        pub name: String,
        /// What it is ("iPhone").
        pub model: Option<String>,
        pub linked_at: Time,
        /// When it last reached this Mac.
        pub last_seen: Option<Time>,
        /// Where its notifications go, once it has turned them on: `production` (TestFlight, the
        /// App Store) or `sandbox` (built from Xcode).
        #[serde(default)]
        pub push: Option<PushEnv>,
    }

    /// Apple's two push services: apps from TestFlight and the App Store get theirs from
    /// `production`, apps built from Xcode from `sandbox`. A push key works for one of them.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
    #[serde(rename_all = "lowercase")]
    #[ts(export)]
    pub enum PushEnv {
        Production,
        Sandbox,
    }

    impl PushEnv {
        pub fn as_str(self) -> &'static str {
            match self {
                PushEnv::Production => "production",
                PushEnv::Sandbox => "sandbox",
            }
        }
    }

    /// `POST /v1/devices/{id}/push`, from the phone itself: where to send its notifications (its
    /// APNs device token, hex), or none to stop.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct PushRegistration {
        pub token: Option<String>,
        pub env: PushEnv,
        /// The app's bundle id, what its notifications are addressed to: `com.picolayer.Pico`
        /// (TestFlight, the App Store; the default), `com.picolayer.Pico.dev` (a developer build).
        #[serde(default)]
        pub topic: Option<String>,
    }

    /// `POST /v1/devices/{id}/island`, from the phone itself: Apple's addresses for Pico in its
    /// Dynamic Island, so the Mac can start it (`start`, push-to-start) and move it (`activity`,
    /// the one running) while the app isn't open. Both none: the island is off, stop.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct IslandRegistration {
        /// The push-to-start token (hex).
        pub start: Option<String>,
        /// The running activity's push token (hex), if one runs.
        pub activity: Option<String>,
        pub env: PushEnv,
        /// The accent's shade Pico is drawn in (`0xRRGGBB`).
        pub colour: u32,
        /// The app's bundle id, as in [`PushRegistration`].
        #[serde(default)]
        pub topic: Option<String>,
    }

    /// `POST /v1/devices/{id}/test`: what Apple said to a test notification.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct PushTest {
        pub sent: bool,
        /// Why it didn't go, in plain words.
        pub problem: Option<String>,
    }

    /// Whether phones can reach this Mac: over Tailscale, on both.
    #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Tailnet {
        /// This Mac's address on the tailnet (`100.101.1.2`), while Tailscale is on.
        pub address: Option<String>,
        /// Its name there (`mac.example.ts.net`).
        pub name: Option<String>,
        /// Why a phone can't reach it, in plain words ("Tailscale is off on this Mac").
        pub problem: Option<String>,
    }

    /// `GET /v1/devices`: the phones linked to this Mac, and whether they can reach it.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct Devices {
        pub tailnet: Tailnet,
        pub devices: Vec<Device>,
        /// The push services this Mac has a key for (`pico push key`): phones get
        /// notifications through those.
        #[serde(default)]
        pub push_keys: Vec<PushEnv>,
    }

    /// `POST /v1/devices/link`: a code for a phone to scan, good for one phone, for ten minutes.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LinkOffer {
        /// What the code says: `pico://link?host=…&port=…&code=…`. The phone's camera opens
        /// Pico with it, or Pico scans it.
        pub url: String,
        /// The code, as an SVG picture.
        pub qr: String,
        pub expires_at: Time,
    }

    /// `POST /v1/link` (from the phone, over the tailnet): the code it scanned, for a token.
    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LinkRequest {
        pub code: String,
        /// The phone's name ("Oleks's iPhone").
        pub name: String,
        #[serde(default)]
        #[ts(optional)]
        pub model: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct LinkResponse {
        pub device_id: String,
        /// The phone's own token: sent as `Authorization: Bearer …`; unlinking it ends it.
        pub token: String,
        /// This Mac's name.
        pub mac: String,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
    #[ts(export)]
    pub struct ErrorBody {
        pub error: String,
    }

    /// One entry of the event log: everything Pico saw and did, in order. Kinds include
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
