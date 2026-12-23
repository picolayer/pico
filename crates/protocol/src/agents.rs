//! The coding agents Pico runs, as clients show them: whose account each is signed in to, what's
//! left of its plan, which of them does what, and where what they used went.

use crate::check::{MAX_NAME, line};
use crate::{EntityKey, EntityKind, Key, Priority, Problem};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// A coding agent Pico knows how to run, the one it would pick by itself first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentId {
    Claude,
    Codex,
}

impl AgentId {
    pub const ALL: [AgentId; 2] = [AgentId::Claude, AgentId::Codex];

    /// As it's written in keys and paths, and the command it's run by.
    pub fn as_str(self) -> &'static str {
        match self {
            AgentId::Claude => "claude",
            AgentId::Codex => "codex",
        }
    }

    /// What its maker calls it.
    pub fn name(self) -> &'static str {
        match self {
            AgentId::Claude => "Claude Code",
            AgentId::Codex => "Codex",
        }
    }
}

impl fmt::Display for AgentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AgentId {
    type Err = String;

    fn from_str(s: &str) -> Result<AgentId, String> {
        AgentId::ALL.into_iter().find(|a| a.as_str() == s).ok_or_else(|| format!("{s:?} isn't an agent Pico runs"))
    }
}

/// One of the agents, and the account its program is signed in to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agent {
    pub id: AgentId,
    #[serde(flatten)]
    pub seen: Seen,
    /// What's left of its plan, the shortest window first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<Window>,
    /// When it last said so, in ms since the epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows_at: Option<i64>,
    /// It's out of usage: nothing runs on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<Out>,
    /// Its own sign-in is open, for you to finish.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signing_in: bool,
    /// Why signing in didn't work, the last time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
}

impl Agent {
    pub fn new(id: AgentId) -> Agent {
        let (seen, windows) = (Seen::default(), vec![]);
        Agent { id, seen, windows, windows_at: None, out: None, signing_in: false, problem: None }
    }

    pub fn key(&self) -> Key {
        Key::Agent(self.id)
    }
}

/// What an agent's program says of itself, asked without running it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub login: Login,
    /// The account (an email address), when it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<Arc<str>>,
    /// Its plan, as its maker calls it (`max`, `plus`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Arc<str>>,
    /// What it runs on with nothing chosen, as far as it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Arc<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Arc<str>>,
    /// The models it can be told to use, its best first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<Model>,
}

/// Whether an agent can be run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Login {
    /// Not asked yet, or it didn't say.
    #[default]
    Unknown,
    /// It isn't installed on this Mac, or can't be found.
    Missing,
    SignedOut,
    SignedIn,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    /// As the agent takes it.
    pub id: Arc<str>,
    /// As people know it.
    pub name: Arc<str>,
    /// How hard it can be told to think, the least first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub efforts: Vec<Arc<str>>,
}

/// One of a plan's limits: so much, every so long.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    /// How long it is: 300 for five hours, 10080 for a week.
    pub minutes: u32,
    /// How much of it is used, in percent (100: all).
    pub used: u8,
    /// When it starts over, in ms since the epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<i64>,
}

/// An account with nothing left for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Out {
    /// When Pico goes on with what waits, in ms since the epoch.
    pub until: i64,
    /// Usage is back then, as the agent said; else it's only when Pico tries again.
    pub known: bool,
    /// That time has come, and going on by itself is off: it's for you to say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub back: bool,
}

/// Why something waits though it could start: `agent`, which would do it, can't yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waits {
    pub agent: AgentId,
    #[serde(rename = "for")]
    pub on: WaitsFor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitsFor {
    /// Its account is out of usage.
    Usage,
    /// What's left of a window is kept for critical work.
    Critical,
    /// Nobody is signed in to it.
    SignIn,
    /// No agent may work in its project.
    Project,
}

/// Which agent does what, and what becomes of work when one is out of usage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentSettings {
    /// Who decides what becomes of what you say.
    pub lead: Role,
    /// Who does the work.
    pub work: Role,
    /// The projects each is kept to. One not here takes any work.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub only: BTreeMap<AgentId, BTreeSet<EntityKey>>,
    /// Work that waited for usage goes on by itself when it's back.
    pub resume: bool,
    /// Another agent, with usage left, takes work that would wait.
    pub stand_in: bool,
    /// How much of each window is kept for critical work, in percent (0: none).
    pub keep: u8,
    /// The least urgent work that's critical.
    pub critical: Priority,
}

impl Default for AgentSettings {
    fn default() -> AgentSettings {
        AgentSettings {
            lead: Role::default(),
            work: Role::default(),
            only: BTreeMap::new(),
            resume: true,
            stand_in: false,
            keep: 0,
            critical: Priority::P0,
        }
    }
}

/// Who does something, and how.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Role {
    /// None: the first there is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentId>,
    /// What each agent runs on in this role, for when it's its turn.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub runs_on: BTreeMap<AgentId, RunsOn>,
}

/// A model, and how hard it thinks. With neither, the agent's own default.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunsOn {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Arc<str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<Arc<str>>,
}

/// The most of a window that can be kept for critical work, in percent.
pub const MAX_KEEP: u8 = 50;

impl AgentSettings {
    /// What's wrong with it, if anything.
    pub fn problem(&self) -> Option<String> {
        if self.keep > MAX_KEEP {
            return Some(format!("at most {MAX_KEEP}% of a window can be kept, not {}%", self.keep));
        }
        if let Some(key) = self.only.values().flatten().find(|k| k.kind() != EntityKind::Project) {
            return Some(format!("{key} isn't a project"));
        }
        let runs_on = self.lead.runs_on.values().chain(self.work.runs_on.values());
        let names = runs_on.flat_map(|r| [("a model", &r.model), ("an effort", &r.effort)]);
        names.filter_map(|(what, name)| line(what, name.as_deref()?, MAX_NAME).err()).next()
    }
}

/// How you spent time on something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attention {
    /// It was open, with Pico in front.
    Read,
    /// You were writing about it.
    Write,
}

/// Time you spent on what's at `on`, as a client saw it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attended {
    /// A card, a task, or something you said.
    pub on: Key,
    pub how: Attention,
    pub ms: u64,
}

/// The longest one look at something counts for: past it, you were likely away.
pub const MAX_LOOK_MS: u64 = 10 * 60 * 1000;

/// Where usage and time went, over the last `days`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spending {
    /// From when, in ms since the epoch.
    pub since: i64,
    pub all: Amount,
    /// By project, then by task, each adding up to all of it (as far as they go: only the most
    /// are listed); by card, only what led to one. The most first.
    pub projects: Vec<Spent>,
    pub tasks: Vec<Spent>,
    pub cards: Vec<Spent>,
}

/// What went to one thing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spent {
    /// None: no project, or no task (talking with Pico).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Arc<str>>,
    #[serde(flatten)]
    pub amount: Amount,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Amount {
    /// Tokens read, not from the cache, and written.
    pub input: u64,
    pub output: u64,
    /// Tokens read from the cache.
    pub cached: u64,
    /// What the agents said it cost, in millionths of a dollar.
    pub cost: u64,
    /// Some of it has no cost: its agent didn't say.
    pub uncosted: bool,
    /// How long agents worked.
    pub agents_ms: u64,
    /// How long you read, and wrote.
    pub read_ms: u64,
    pub wrote_ms: u64,
    /// How long work waited for you.
    pub waited_ms: u64,
}

impl Amount {
    pub fn tokens(&self) -> u64 {
        self.input + self.output + self.cached
    }
}

impl std::ops::AddAssign for Amount {
    fn add_assign(&mut self, more: Amount) {
        self.input += more.input;
        self.output += more.output;
        self.cached += more.cached;
        self.cost += more.cost;
        self.uncosted |= more.uncosted;
        self.agents_ms += more.agents_ms;
        self.read_ms += more.read_ms;
        self.wrote_ms += more.wrote_ms;
        self.waited_ms += more.waited_ms;
    }
}
