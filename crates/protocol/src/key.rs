//! What names an item, everywhere: a card, a message, a task, a run, an agent, an entity, or the settings.

use crate::AgentId;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// What names an item in the view, everywhere (the API's paths, patches, the log): `c` and the
/// sequence number of the event that put a card up (`c34`), `m` and that of a message (`m12`:
/// something you said, or heard from elsewhere), `t` and that of a task (`t15`), `r` and that of
/// one of its runs (`r16`), an agent (`agent:claude`), an entity's own key (`person:U0123`), or
/// `settings`. Written and read as that string.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Card(u64),
    Message(u64),
    Task(u64),
    Run(u64),
    Agent(AgentId),
    Entity(EntityKey),
    /// What you choose about how Pico works: all of it is one item.
    Settings,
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
            Key::Settings => f.write_str("settings"),
        }
    }
}

/// A string that isn't a [`Key`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAKey(pub String);

impl fmt::Display for NotAKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} isn't a key: `c`, `m`, `t` or `r` and a number, an entity's (`person:…`), or `settings`",
            self.0
        )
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
        if s == "settings" {
            return Ok(Key::Settings);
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
