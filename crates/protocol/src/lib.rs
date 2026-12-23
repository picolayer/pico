//! What the hub and its clients say to each other: the view models clients draw, the changes
//! to them, and the intents clients send. Nothing here decides anything; the hub does.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

mod agents;
pub mod check;
mod file;
mod text;
mod work;

pub use agents::{
    Agent, AgentId, AgentSettings, Amount, Attended, Attention, Login, MAX_KEEP, MAX_LOOK_MS, Model, Out, Role, RunsOn,
    Seen, Spending, Spent, Waits, WaitsFor, Window,
};
pub use file::{Attachment, FileHash, MAX_FILE, MAX_FILE_NAME, MAX_FILES, MAX_MENTIONS, OCTET_STREAM, media_type};
pub use text::{INLINE_TEXT, MAX_TEXT, NotAHash, PREVIEW, Text, TextHash};
pub use work::{Handling, TASK_LIMIT, Task, TaskState, newest_tasks};

/// What names an item in the view, everywhere (the API's paths, patches, the log): `c` and the
/// sequence number of the event that put a card up (`c34`), `m` and that of a message (`m12`:
/// something you said, or heard from elsewhere), `t` and that of a task (`t15`), `r` and that of
/// one of its runs (`r16`), an agent (`agent:claude`), or an entity's own key (`person:U0123`).
/// Written and read as that string.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Card(u64),
    Message(u64),
    Task(u64),
    Run(u64),
    Agent(AgentId),
    Entity(EntityKey),
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Key::Card(seq) => write!(f, "c{seq}"),
            Key::Message(seq) => write!(f, "m{seq}"),
            Key::Task(seq) => write!(f, "t{seq}"),
            Key::Run(seq) => write!(f, "r{seq}"),
            Key::Agent(agent) => write!(f, "agent:{agent}"),
            Key::Entity(key) => write!(f, "{key}"),
        }
    }
}

/// A string that isn't a [`Key`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAKey(pub String);

impl fmt::Display for NotAKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} isn't a key: `c`, `m`, `t` or `r` and a number, or an entity's (`person:…`)", self.0)
    }
}

impl std::error::Error for NotAKey {}

impl FromStr for Key {
    type Err = NotAKey;

    /// Only the form [`Key`]'s `Display` writes: `c007` or `c+7` would name `c7` under another
    /// spelling, and a key is compared as written.
    fn from_str(s: &str) -> Result<Key, NotAKey> {
        let not = || NotAKey(s.into());
        if let Some(agent) = s.strip_prefix("agent:") {
            return agent.parse().map(Key::Agent).map_err(|_| not());
        }
        if s.contains(':') {
            return s.parse::<EntityKey>().map(Key::Entity);
        }
        let (kind, digits) = s.split_at_checked(1).ok_or_else(not)?;
        let canonical = !digits.is_empty()
            && digits.bytes().all(|b| b.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'));
        let seq: u64 = if canonical { digits.parse().map_err(|_| not())? } else { return Err(not()) };
        match kind {
            "c" => Ok(Key::Card(seq)),
            "m" => Ok(Key::Message(seq)),
            "t" => Ok(Key::Task(seq)),
            "r" => Ok(Key::Run(seq)),
            _ => Err(not()),
        }
    }
}

impl Serialize for Key {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Key, D::Error> {
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = Key;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a key, like \"c34\", \"m12\" or \"person:U0123\"")
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Key, E> {
                s.parse().map_err(E::custom)
            }
        }
        deserializer.deserialize_str(Visitor)
    }
}

/// What kind of thing an entity is: the start of its key (`person:U0123`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Person,
    /// A repo, or a part of one (a subproject is `part_of` its project).
    Project,
    /// Where work belongs in your life: work, personal.
    Context,
    /// Something outside with a state of its own: a PR, an issue.
    Ref,
    /// A program that adds its own fields to cards (CI's status, an estimate), for you to place.
    Extension,
}

impl EntityKind {
    const ALL: [EntityKind; 5] =
        [EntityKind::Person, EntityKind::Project, EntityKind::Context, EntityKind::Ref, EntityKind::Extension];

    pub fn as_str(self) -> &'static str {
        match self {
            EntityKind::Person => "person",
            EntityKind::Project => "project",
            EntityKind::Context => "context",
            EntityKind::Ref => "ref",
            EntityKind::Extension => "extension",
        }
    }
}

/// The most an entity key's id holds, in bytes.
const MAX_ENTITY_ID: usize = 200;

/// An entity's key: its kind, `:`, and an id that's its own wherever it's from (`person:U0123`,
/// `ref:github/acme/app#43`, `project:pico/desktop`). No spaces.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityKey(Arc<str>);

impl EntityKey {
    pub fn kind(&self) -> EntityKind {
        let prefix = self.0.split(':').next().unwrap_or_default();
        EntityKind::ALL.into_iter().find(|k| k.as_str() == prefix).unwrap_or(EntityKind::Ref)
    }
}

impl fmt::Display for EntityKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for EntityKey {
    type Err = NotAKey;

    fn from_str(s: &str) -> Result<EntityKey, NotAKey> {
        let (kind, id) = s.split_once(':').ok_or_else(|| NotAKey(s.into()))?;
        let fine = EntityKind::ALL.iter().any(|k| k.as_str() == kind)
            && !id.is_empty()
            && id.len() <= MAX_ENTITY_ID
            && !id.chars().any(|c| c.is_whitespace() || c.is_control());
        if fine { Ok(EntityKey(s.into())) } else { Err(NotAKey(s.into())) }
    }
}

impl Serialize for EntityKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for EntityKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<EntityKey, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// A PR or an issue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefKind {
    Pull,
    Issue,
}

/// Where a PR or an issue stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefState {
    #[default]
    Open,
    Draft,
    Merged,
    Closed,
}

/// How a PR's checks went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Checks {
    Pending,
    Passing,
    Failing,
}

/// Who someone is on a source: `@ana` on Slack, and their page there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub source: Arc<str>,
    pub handle: Arc<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Something learned of someone: "Works on: the ingest pipeline", from where and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Learned {
    pub label: Arc<str>,
    pub value: Arc<str>,
    /// Where it was learned: `slack`, `github`, `you`, an agent's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Arc<str>>,
    /// When, in ms since the epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
}

/// The most accounts and facts a person has.
pub const MAX_ACCOUNTS: usize = 12;
pub const MAX_LEARNED: usize = 64;

/// How an extension's field is drawn on a card: a tag (as a card's context is), plain text, or a
/// bar filling as its value goes from 0 to 100.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldStyle {
    #[default]
    Tag,
    Text,
    Progress,
}

/// A field an extension offers: its id, its name in Settings, how it's drawn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSpec {
    pub id: Arc<str>,
    pub label: Arc<str>,
    #[serde(default)]
    pub style: FieldStyle,
}

/// The most fields an extension offers, and the longest a field's text.
pub const MAX_FIELDS: usize = 16;
pub const MAX_FIELD_TEXT: usize = 120;

/// An extension's field on one card, now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldValue {
    pub text: Arc<str>,
    #[serde(default)]
    pub tone: Tone,
    /// Where it links, a web page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// For a bar: how full, 0 to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>,
}

impl FieldValue {
    pub fn problem(&self) -> Option<String> {
        self.check().err()
    }

    fn check(&self) -> Result<(), String> {
        check::line("a field's text", &self.text, MAX_FIELD_TEXT)?;
        if let Some(u) = &self.url {
            check::url("a field's url", u)?;
        }
        if self.progress.is_some_and(|p| p > 100) {
            return Err("a field's progress is 0 to 100".into());
        }
        Ok(())
    }
}

/// Set (or, with no value, clear) an extension's field on a card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetField {
    /// The extension, by its key (`extension:ci`).
    pub extension: EntityKey,
    pub field: Arc<str>,
    #[serde(default)]
    pub value: Option<FieldValue>,
}

/// What Pico knows of an entity, by kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EntityBody {
    Person {
        name: Arc<str>,
        /// Their handle where they're from (`ana` on Slack or GitHub).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        handle: Option<Arc<str>>,
        /// Their picture, a web page's image (Slack's, GitHub's).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        avatar: Option<String>,
        /// What they do: "Lead Platform Engineer".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<Arc<str>>,
        /// Who they are on each source: Slack, GitHub, email.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        accounts: Vec<Account>,
        /// What Pico and its agents have learned of them, each from where.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        facts: Vec<Learned>,
        /// How many times you've reported something they said as a threat. The hub's own count:
        /// what a claim says of it is ignored.
        #[serde(default, skip_serializing_if = "is_zero")]
        reported: u32,
    },
    Project {
        name: Arc<str>,
        /// The project it's part of: a subproject's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        part_of: Option<EntityKey>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
    },
    Context {
        name: Arc<str>,
    },
    Ref {
        kind: RefKind,
        title: Arc<str>,
        #[serde(default)]
        state: RefState,
        /// Where it lives (`acme/app`), and its number there.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repo: Option<Arc<str>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        number: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        checks: Option<Checks>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
        /// The issues it closes (a PR's "fixes #512"): shown together with them.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        closes: Vec<EntityKey>,
    },
    Extension {
        name: Arc<str>,
        fields: Vec<FieldSpec>,
    },
}

impl EntityBody {
    pub fn kind(&self) -> EntityKind {
        match self {
            EntityBody::Person { .. } => EntityKind::Person,
            EntityBody::Project { .. } => EntityKind::Project,
            EntityBody::Context { .. } => EntityKind::Context,
            EntityBody::Ref { .. } => EntityKind::Ref,
            EntityBody::Extension { .. } => EntityKind::Extension,
        }
    }
}

/// Something in the world that cards are about, which Pico keeps track of but doesn't own (a
/// person, a project, a context, a PR or an issue, an extension), as last said of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    pub key: EntityKey,
    #[serde(flatten)]
    pub body: EntityBody,
}

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde's skip_serializing_if passes a reference")]
fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Entity {
    /// What's wrong with it, if anything.
    pub fn problem(&self) -> Option<String> {
        self.check().err()
    }

    fn check(&self) -> Result<(), String> {
        let key = &self.key;
        if key.kind() != self.body.kind() {
            return Err(format!("{key} isn't a {} key", self.body.kind().as_str()));
        }
        let name = format!("{key}'s name");
        let url = format!("{key}'s url");
        match &self.body {
            EntityBody::Person { name: n, handle, avatar, title, accounts, facts, reported: _ } => {
                check::line(&name, n, check::MAX_NAME)?;
                if let Some(h) = handle {
                    check::line(&format!("{key}'s handle"), h, check::MAX_NAME)?;
                }
                if let Some(a) = avatar {
                    check::url(&format!("{key}'s avatar"), a)?;
                }
                if let Some(t) = title {
                    check::line(&format!("{key}'s title"), t, check::MAX_TITLE)?;
                }
                if accounts.len() > MAX_ACCOUNTS || facts.len() > MAX_LEARNED {
                    return Err(format!("{key} has at most {MAX_ACCOUNTS} accounts and {MAX_LEARNED} facts"));
                }
                for a in accounts {
                    check::line(&format!("an account's source on {key}"), &a.source, check::MAX_ID)?;
                    check::line(&format!("an account's handle on {key}"), &a.handle, check::MAX_NAME)?;
                    if let Some(u) = &a.url {
                        check::url(&format!("an account's url on {key}"), u)?;
                    }
                }
                for f in facts {
                    check::line(&format!("a fact's label on {key}"), &f.label, check::MAX_NAME)?;
                    check::text(&format!("a fact's value on {key}"), &f.value, check::MAX_SHORT)?;
                    if let Some(s) = &f.source {
                        check::line(&format!("a fact's source on {key}"), s, check::MAX_ID)?;
                    }
                }
            }
            EntityBody::Context { name: n } => check::line(&name, n, check::MAX_NAME)?,
            EntityBody::Project { name: n, url: u, part_of } => {
                check::line(&name, n, check::MAX_NAME)?;
                if let Some(u) = u {
                    check::url(&url, u)?;
                }
                if let Some(p) = part_of
                    && (p.kind() != EntityKind::Project || p == key)
                {
                    return Err(format!("{key} can't be part of {p}"));
                }
            }
            EntityBody::Ref { title, repo, url: u, closes, .. } => {
                check::line(&format!("{key}'s title"), title, check::MAX_TITLE)?;
                if let Some(r) = repo {
                    check::line(&format!("{key}'s repo"), r, check::MAX_NAME)?;
                }
                if let Some(u) = u {
                    check::url(&url, u)?;
                }
                if let Some(c) = closes.iter().find(|c| c.kind() != EntityKind::Ref || *c == key) {
                    return Err(format!("{key} can't close {c}"));
                }
                if closes.len() > MAX_ABOUT {
                    return Err(format!("{key} closes at most {MAX_ABOUT} issues"));
                }
            }
            EntityBody::Extension { name: n, fields } => {
                check::line(&name, n, check::MAX_NAME)?;
                if fields.is_empty() || fields.len() > MAX_FIELDS {
                    return Err(format!("{key} offers 1 to {MAX_FIELDS} fields"));
                }
                for (i, f) in fields.iter().enumerate() {
                    let fine = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
                    if f.id.is_empty() || f.id.len() > check::MAX_ID || !f.id.chars().all(fine) {
                        return Err(format!("{key}'s field {:?} needs an id (letters, digits, - and _)", f.id));
                    }
                    check::line(&format!("{key}'s field {}'s label", f.id), &f.label, check::MAX_NAME)?;
                    if fields[..i].iter().any(|g| g.id == f.id) {
                        return Err(format!("{key} offers {:?} twice", f.id));
                    }
                }
            }
        }
        Ok(())
    }
}

/// Words someone said somewhere else (Slack, GitHub, email), kept as they were: quoted, never
/// obeyed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heard {
    /// Where from: `slack`, `github`, `email`, ….
    pub source: Arc<str>,
    /// The conversation there (`#pico-dev`, a DM, an issue's thread).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<Arc<str>>,
    /// Who said it, as they're named there.
    pub name: Arc<str>,
    /// Who said it, if Pico knows them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<EntityKey>,
    /// What was said: whole, or (long) kept as a file, its start here.
    pub text: Text,
    /// When it was said there, in ms since the epoch (else when Pico heard it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
    /// The message where it was said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Heard {
    /// What's wrong with it, if anything.
    pub fn problem(&self) -> Option<String> {
        self.check().err()
    }

    fn check(&self) -> Result<(), String> {
        check::line("a message's source", &self.source, check::MAX_ID)?;
        if let Some(c) = &self.conversation {
            check::line("a message's conversation", c, check::MAX_NAME)?;
        }
        check::line("who said a message", &self.name, check::MAX_NAME)?;
        check::body("a message's text", &self.text)?;
        if let Some(u) = &self.url {
            check::url("a message's url", u)?;
        }
        if self.person.as_ref().is_some_and(|p| p.kind() != EntityKind::Person) {
            return Err("a message is said by a person".into());
        }
        Ok(())
    }
}

/// A message a card came from, as the card shows it: something you said in Pico (`source` is
/// `pico`), or heard elsewhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub key: Key,
    #[serde(flatten)]
    pub heard: Heard,
}

/// The most entities a card is about, and messages it comes from.
pub const MAX_ABOUT: usize = 24;
pub const MAX_FROM: usize = 8;

/// Something you said to Pico, as the panel shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// Its key, `m` and the event's sequence number (`m12`): it opens it anywhere.
    pub key: Key,
    /// The event's sequence number: what's said later has a larger one.
    pub seq: u64,
    /// Shared, so every copy of the view (and every frame that draws it) costs a count, not a
    /// copy of the text; long, kept as a file, its start here.
    /// Blank when you said only files.
    pub text: Text,
    /// When you said it, in milliseconds since the Unix epoch.
    pub at: i64,
    /// The files you attached, each fetched whole from `GET /v1/files/{hash}`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Attachment>,
    /// The people and things you mentioned (`@Ana`), by key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<EntityKey>,
    /// What Pico made of it (none: it was only kept, Pico not acting on what you say then).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handling: Option<Handling>,
    /// Why Pico hasn't dealt with it yet, when an agent keeps it waiting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Waits>,
}

/// What a card asks of you (docs/model.md → The card, composed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardKind {
    /// Something to know: nothing waits on you. Done puts it away.
    Note,
    /// Something waits on your answer: options, one perhaps suggested.
    Choice,
}

/// How soon a card needs you: P0 is urgent, P3 can wait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    P0,
    P1,
    #[default]
    P2,
    P3,
}

/// How a fact reads at a glance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    #[default]
    Plain,
    Ok,
    Bad,
}

/// A label and its value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
    pub label: Arc<str>,
    pub value: Arc<str>,
    #[serde(default)]
    pub tone: Tone,
}

/// A piece of what a card says, in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    /// A paragraph: long, kept as a file, its start here.
    Text {
        text: Text,
    },
    Facts {
        facts: Vec<Fact>,
    },
}

/// The most facts a Facts block holds, and blocks a card says.
pub const MAX_FACTS: usize = 6;
pub const MAX_BLOCKS: usize = 100;

/// One answer a choice offers (or a next step a note does).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardOption {
    /// Unique on its card: what an answer names.
    pub id: String,
    pub label: Arc<str>,
    /// What taking it does, and what speaks for and against it, said under its label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Arc<str>>,
}

/// The most options a card offers: each has a key (⌘1–⌘9).
pub const MAX_OPTIONS: usize = 9;

/// What a card says and offers, as it went up.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardContent {
    pub kind: CardKind,
    #[serde(default)]
    pub priority: Priority,
    /// The concern, in a few words.
    pub title: Arc<str>,
    /// One line of what was found, on the row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<Arc<str>>,
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default)]
    pub options: Vec<CardOption>,
    /// The option Pico would take, by id: what Return takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested: Option<String>,
    /// Why that one, said under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<Arc<str>>,
    /// What it's about: its project and context, the PRs and issues, the people.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<EntityKey>,
    /// The messages it came from, by key (`m12`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<Key>,
}

impl CardContent {
    /// What's wrong with it as a card, if anything.
    pub fn problem(&self) -> Option<String> {
        self.check().err()
    }

    fn check(&self) -> Result<(), String> {
        check::line("a card's title", &self.title, check::MAX_TITLE)?;
        if let Some(s) = &self.summary {
            check::line("a card's summary", s, check::MAX_SUMMARY)?;
        }
        if let Some(w) = &self.why {
            check::text("why a card suggests what it does", w, check::MAX_SHORT)?;
        }
        if self.kind == CardKind::Choice && self.options.is_empty() {
            return Err("a choice needs options".into());
        }
        if self.options.len() > MAX_OPTIONS {
            return Err(format!("at most {MAX_OPTIONS} options"));
        }
        for (i, o) in self.options.iter().enumerate() {
            check::line("an option's id", &o.id, check::MAX_ID)?;
            check::line("an option's label", &o.label, check::MAX_NAME)?;
            if let Some(d) = &o.detail {
                check::text("an option's detail", d, check::MAX_SHORT)?;
            }
            if self.options[..i].iter().any(|p| p.id == o.id) {
                return Err(format!("two options are {:?}", o.id));
            }
        }
        if let Some(s) = &self.suggested
            && !self.options.iter().any(|o| &o.id == s)
        {
            return Err(format!("the suggestion {s:?} isn't an option"));
        }
        if self.about.len() > MAX_ABOUT || self.from.len() > MAX_FROM {
            return Err(format!("a card is about at most {MAX_ABOUT} things, from at most {MAX_FROM} messages"));
        }
        if self.from.iter().any(|k| !matches!(k, Key::Message(_))) {
            return Err("a card comes from messages (`m12`)".into());
        }
        if self.blocks.len() > MAX_BLOCKS {
            return Err(format!("a card says at most {MAX_BLOCKS} blocks"));
        }
        for b in &self.blocks {
            match b {
                Block::Text { text } => check::body("a card's text", text)?,
                Block::Facts { facts } if facts.len() > MAX_FACTS => {
                    return Err(format!("at most {MAX_FACTS} facts in a block, not {}", facts.len()));
                }
                Block::Facts { facts } => {
                    for f in facts {
                        check::line("a fact's label", &f.label, check::MAX_NAME)?;
                        check::text("a fact's value", &f.value, check::MAX_SHORT)?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// What you did with a card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Answer {
    /// Took one of its options.
    Chose { option: String },
    /// Done with it: a note read, or a card put away.
    Done,
    /// What it came from was hostile (someone trying to steer Pico, a prompt injection): put away,
    /// and whoever said it reported.
    Threat,
}

/// Where a card is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum CardState {
    /// In the inbox, waiting on you (a choice) or to be read (a note); `new` until it's opened, on
    /// any device. (An answered card has been seen.)
    Up { new: bool },
    /// Answered; taken back if you undo before `until` (ms since the epoch), else then it closes.
    Held { answer: Answer, until: i64 },
    /// Snoozed: out of sight until `until` (ms since the epoch), when it's up again and new; with
    /// no time, until you bring it back.
    Later {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until: Option<i64>,
    },
}

/// A card, as the inbox shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    /// `c` and the sequence number of the event that put it up (`c34`).
    pub key: Key,
    pub seq: u64,
    /// When it went up, in ms since the epoch.
    pub at: i64,
    #[serde(flatten)]
    pub state: CardState,
    #[serde(flatten)]
    pub content: CardContent,
    /// The messages in `from`, as they were said.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Message>,
    /// Extensions' fields on it, by `extension/field` (`ci/status`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub fields: std::collections::BTreeMap<String, FieldValue>,
    /// The work it's from: what it asks is that task's question, what it says its result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<Key>,
}

impl Card {
    /// Never opened, on any device.
    pub fn is_new(&self) -> bool {
        matches!(self.state, CardState::Up { new: true })
    }
}

/// The order cards show in: most urgent first, choices before notes in each level, then newest.
pub fn card_order(a: &Card, b: &Card) -> Ordering {
    let rank = |c: &Card| (c.content.priority, c.content.kind != CardKind::Choice, std::cmp::Reverse(c.seq));
    rank(a).cmp(&rank(b))
}

/// How many requests a view holds: the newest. Older ones stay in the log.
pub const VIEW_LIMIT: usize = 200;

/// Everything the panel shows, as of `cursor`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    /// The last event this view includes: a stream resumes after it.
    pub cursor: u64,
    /// The cards in the inbox (up, held or snoozed), in [`card_order`].
    #[serde(default)]
    pub cards: Vec<Card>,
    /// What you said, newest first, at most [`VIEW_LIMIT`].
    pub requests: Vec<Request>,
    /// Work handed off, newest first: the newest [`TASK_LIMIT`], and any older not over yet.
    #[serde(default)]
    pub tasks: Vec<Task>,
    /// Every entity, by key.
    #[serde(default)]
    pub entities: Vec<Entity>,
    /// The agents Pico can run, the one it would pick by itself first.
    #[serde(default)]
    pub agents: Vec<Agent>,
}

/// What a patch puts in the view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "item", rename_all = "snake_case")]
pub enum Item {
    Request(Request),
    Card(Card),
    Task(Task),
    Entity(Entity),
    Agent(Agent),
}

/// One change to the view: what's at `key` is now `value` (`None`: it's gone). Applied in order
/// of `cursor`, a client's copy stays the same as the hub's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub cursor: u64,
    pub key: Key,
    pub value: Option<Item>,
}

/// Tell Pico something: words, files uploaded first (`PUT /v1/files`), the people and things
/// you mentioned. The text may be blank when there's a file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Say {
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Attachment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<EntityKey>,
    /// How long you were writing it, in ms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrote_ms: Option<u64>,
}

impl From<&str> for Say {
    fn from(text: &str) -> Say {
        Say { text: text.into(), ..Say::default() }
    }
}

/// Put a card off until `until` (ms since the epoch), or, with no time, until you bring it back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snooze {
    #[serde(default)]
    pub until: Option<i64>,
}

/// Why the hub didn't do what it was asked: a code clients can say in their own words, and the
/// hub's own sentence, in English, for what has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub code: ProblemCode,
    pub message: String,
}

/// What kind of problem, as clients tell them apart (`not_found`, `not_up`, …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProblemCode {
    /// Nothing to say: the text was blank.
    Blank,
    /// No such card in the inbox, entity or message (or no such key at all).
    NotFound,
    /// The card isn't up: it's answered or snoozed.
    NotUp,
    /// The card has no answer to take back.
    NotHeld,
    /// The card isn't snoozed.
    NotLater,
    /// The time asked for has passed.
    Past,
    /// The answer names an option the card doesn't offer.
    NoSuchOption,
    /// The file is larger than the hub takes ([`MAX_FILE`]).
    TooBig,
    /// The task is over: there's nothing to stop.
    Over,
    /// Nothing went wrong with what you said, so there's nothing to try again.
    NotFailed,
    /// There's no agent to act on what you say: Claude Code isn't installed, or couldn't start.
    NoAgent,
    /// The agent's account isn't signed in.
    SignedOut,
    /// The agent's account is out of usage for now.
    OutOfUsage,
    /// The agent ran, and it went wrong.
    AgentFailed,
    /// What was sent isn't what the call takes.
    Invalid,
    /// A stream resumed from past the end of the log: load the view again.
    Ahead,
    /// The hub couldn't keep it.
    Store,
    /// No token, or the wrong one.
    Unauthorized,
    /// Something went wrong in the hub itself.
    Internal,
    /// A code this build doesn't know, from a newer hub: its message still says what's wrong.
    #[serde(other)]
    Other,
}

/// Which build of the hub is up (that it answers says it's up).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub version: String,
}

/// Where a running hub listens: what it writes to `hub.json` in its folder, for clients.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listening {
    pub port: u16,
}

impl View {
    /// Apply one change, keeping each list in its order. A patch at or before the cursor is
    /// already in.
    pub fn apply(&mut self, patch: &Patch) {
        if patch.cursor <= self.cursor {
            return;
        }
        self.cursor = patch.cursor;
        self.requests.retain(|r| r.key != patch.key);
        self.cards.retain(|c| c.key != patch.key);
        self.tasks.retain(|t| t.key != patch.key);
        self.entities.retain(|e| !matches!(&patch.key, Key::Entity(k) if *k == e.key));
        self.agents.retain(|a| patch.key != a.key());
        match &patch.value {
            Some(Item::Request(r)) => {
                let at = self.requests.iter().position(|x| x.seq < r.seq).unwrap_or(self.requests.len());
                self.requests.insert(at, r.clone());
                self.requests.truncate(VIEW_LIMIT);
            }
            Some(Item::Card(c)) => {
                let at = self.cards.partition_point(|x| card_order(x, c) == Ordering::Less);
                self.cards.insert(at, c.clone());
            }
            Some(Item::Task(t)) => {
                let at = self.tasks.partition_point(|x| x.seq > t.seq);
                self.tasks.insert(at, t.clone());
                newest_tasks(&mut self.tasks);
            }
            Some(Item::Entity(e)) => {
                let at = self.entities.partition_point(|x| x.key < e.key);
                self.entities.insert(at, e.clone());
            }
            Some(Item::Agent(a)) => {
                let at = self.agents.partition_point(|x| x.id < a.id);
                self.agents.insert(at, a.clone());
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    fn req(seq: u64) -> Request {
        Request {
            key: Key::Message(seq),
            seq,
            text: "said".into(),
            at: 0,
            files: vec![],
            about: vec![],
            handling: None,
            waits: None,
        }
    }

    fn card(seq: u64, kind: CardKind, priority: Priority) -> Card {
        Card {
            key: Key::Card(seq),
            seq,
            at: 0,
            state: CardState::Up { new: true },
            content: CardContent {
                kind,
                priority,
                title: "t".into(),
                summary: None,
                blocks: vec![],
                options: vec![],
                suggested: None,
                why: None,
                about: vec![],
                from: vec![],
            },
            sources: vec![],
            fields: std::collections::BTreeMap::new(),
            task: None,
        }
    }

    fn patch(cursor: u64, key: Key, value: Option<Item>) -> Patch {
        Patch { cursor, key, value }
    }

    fn keys(v: &View) -> Vec<String> {
        v.cards.iter().map(|c| c.key.to_string()).collect()
    }

    #[test]
    fn patches_keep_newest_first_and_skip_what_is_already_in() {
        let mut v = View::default();
        v.apply(&patch(1, Key::Message(1), Some(Item::Request(req(1)))));
        v.apply(&patch(2, Key::Message(2), Some(Item::Request(req(2)))));
        v.apply(&patch(2, Key::Message(2), None));
        assert_eq!(v.requests.iter().map(|r| r.key.clone()).collect::<Vec<_>>(), [Key::Message(2), Key::Message(1)]);
        v.apply(&patch(3, Key::Message(1), None));
        assert_eq!(v.requests.len(), 1);
        assert_eq!(v.cursor, 3);
    }

    #[test]
    fn cards_show_urgent_first_then_choices_then_newest() {
        let mut v = View::default();
        let cards = [
            card(1, CardKind::Note, Priority::P2),
            card(2, CardKind::Choice, Priority::P2),
            card(3, CardKind::Note, Priority::P0),
            card(4, CardKind::Choice, Priority::P2),
            card(5, CardKind::Note, Priority::P3),
        ];
        for c in &cards {
            v.apply(&patch(c.seq, c.key.clone(), Some(Item::Card(c.clone()))));
        }
        assert_eq!(keys(&v), ["c3", "c4", "c2", "c1", "c5"]);
        v.apply(&patch(6, Key::Card(4), None));
        assert_eq!(keys(&v), ["c3", "c2", "c1", "c5"]);
    }

    #[test]
    fn a_card_and_its_answer_read_back_as_written() {
        let mut c = card(7, CardKind::Choice, Priority::P1);
        c.content.options = vec![CardOption { id: "retry".into(), label: "Retry".into(), detail: None }];
        c.content.suggested = Some("retry".into());
        c.state = CardState::Held { answer: Answer::Chose { option: "retry".into() }, until: 5 };
        let json = serde_json::to_string(&Item::Card(c.clone())).unwrap();
        assert_eq!(serde_json::from_str::<Item>(&json).unwrap(), Item::Card(c));
    }

    #[test]
    fn a_card_is_new_only_while_it_is_up_and_unopened_as_the_app_reads_it() {
        let mut c = card(7, CardKind::Note, Priority::P2);
        let up = serde_json::to_value(&c).unwrap();
        assert_eq!((&up["state"], &up["new"]), (&serde_json::json!("up"), &serde_json::json!(true)));
        assert!(c.is_new());
        c.state = CardState::Held { answer: Answer::Done, until: 5 };
        let held = serde_json::to_value(&c).unwrap();
        assert_eq!(held["state"], "held");
        assert!(held.get("new").is_none(), "an answered card has been seen");
        assert!(!c.is_new());
    }

    #[test]
    fn a_snoozed_card_reads_back_as_written_with_or_without_a_time() {
        let mut c = card(7, CardKind::Note, Priority::P2);
        c.state = CardState::Later { until: Some(5) };
        let json = serde_json::to_value(&c).unwrap();
        assert_eq!((&json["state"], &json["until"]), (&serde_json::json!("later"), &serde_json::json!(5)));
        assert_eq!(serde_json::from_value::<Card>(json).unwrap(), c);
        c.state = CardState::Later { until: None };
        let json = serde_json::to_value(&c).unwrap();
        assert!(json.get("until").is_none(), "until you bring it back");
        assert_eq!(serde_json::from_value::<Card>(json).unwrap(), c);
        assert!(!c.is_new());
        assert_eq!(serde_json::from_str::<Snooze>("{}").unwrap(), Snooze { until: None });
    }

    #[test]
    fn a_card_says_what_is_wrong_with_it() {
        let mut c = card(1, CardKind::Choice, Priority::P2).content;
        assert_eq!(c.problem().as_deref(), Some("a choice needs options"));
        let option = |id: &str| CardOption { id: id.into(), label: id.into(), detail: None };
        c.options = vec![option("a"), option("a")];
        assert_eq!(c.problem().as_deref(), Some("two options are \"a\""));
        c.options[1].id = "b".into();
        c.suggested = Some("c".into());
        assert_eq!(c.problem().as_deref(), Some("the suggestion \"c\" isn't an option"));
        c.suggested = Some("b".into());
        assert_eq!(c.problem(), None);
    }

    #[test]
    fn a_key_reads_back_as_written_and_only_as_written() {
        for (key, s) in [(Key::Card(34), "c34"), (Key::Message(12), "m12"), (Key::Card(0), "c0")] {
            assert_eq!(key.to_string(), s);
            assert_eq!(s.parse::<Key>().unwrap(), key);
            assert_eq!(serde_json::to_string(&key).unwrap(), format!("\"{s}\""));
            assert_eq!(serde_json::from_str::<Key>(&format!("\"{s}\"")).unwrap(), key);
        }
        for s in ["", "c", "m", "x3", "c-1", "c+1", "c007", "c 1", "C1", "c1x", "c99999999999999999999", "é1"] {
            assert_eq!(s.parse::<Key>(), Err(NotAKey(s.into())), "{s:?}");
        }
        assert!(serde_json::from_str::<Key>("\"nope\"").unwrap_err().to_string().contains("nope"));
        assert!(serde_json::from_str::<Key>("34").is_err(), "a key is a string");
    }

    #[test]
    fn an_entity_key_reads_back_as_written_and_says_its_kind() {
        for (s, kind) in [
            ("person:U0123", EntityKind::Person),
            ("ref:github/acme/app#43", EntityKind::Ref),
            ("project:pico/desktop", EntityKind::Project),
            ("context:work", EntityKind::Context),
        ] {
            let key: Key = s.parse().unwrap();
            let Key::Entity(entity) = &key else { panic!("{s}") };
            assert_eq!(entity.kind(), kind);
            assert_eq!(key.to_string(), s);
            assert_eq!(serde_json::from_str::<Key>(&format!("\"{s}\"")).unwrap(), key);
        }
    }

    #[test]
    fn a_card_and_a_patch_name_their_key_as_the_app_reads_it() {
        let c = card(34, CardKind::Note, Priority::P2);
        assert_eq!(serde_json::to_value(&c).unwrap()["key"], "c34");
        let p = patch(35, Key::Message(35), Some(Item::Request(req(35))));
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!((&json["key"], &json["value"]["key"]), (&serde_json::json!("m35"), &serde_json::json!("m35")));
        assert_eq!(serde_json::from_value::<Patch>(json).unwrap(), p);
    }

    #[test]
    fn a_problem_reads_as_its_snake_case_code_and_an_unknown_code_still_reads() {
        let p = Problem { code: ProblemCode::NoSuchOption, message: "card c3 has no option \"x\"".into() };
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(json, serde_json::json!({"code": "no_such_option", "message": "card c3 has no option \"x\""}));
        assert_eq!(serde_json::from_value::<Problem>(json).unwrap(), p);
        for (code, s) in [
            (ProblemCode::Blank, "blank"),
            (ProblemCode::NotFound, "not_found"),
            (ProblemCode::NotUp, "not_up"),
            (ProblemCode::NotHeld, "not_held"),
            (ProblemCode::NotLater, "not_later"),
            (ProblemCode::Past, "past"),
            (ProblemCode::Invalid, "invalid"),
            (ProblemCode::TooBig, "too_big"),
            (ProblemCode::Ahead, "ahead"),
            (ProblemCode::Store, "store"),
            (ProblemCode::Unauthorized, "unauthorized"),
            (ProblemCode::Internal, "internal"),
        ] {
            assert_eq!(serde_json::to_value(code).unwrap(), s);
        }
        let newer: Problem = serde_json::from_str(r#"{"code":"too_many","message":"slow down"}"#).unwrap();
        assert_eq!(newer.code, ProblemCode::Other);
        assert_eq!(
            serde_json::from_str::<Say>(r#"{"text":"hi"}"#).unwrap(),
            Say::from("hi"),
            "files and mentions are optional"
        );
    }

    #[test]
    fn a_request_without_files_or_mentions_reads_and_writes_as_before() {
        let json = serde_json::to_value(req(3)).unwrap();
        assert_eq!(json, serde_json::json!({"key": "m3", "seq": 3, "text": "said", "at": 0}));
        assert_eq!(serde_json::from_value::<Request>(json).unwrap(), req(3));
    }
}
