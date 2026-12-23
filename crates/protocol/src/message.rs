//! What's said: by you, in Pico, and by others elsewhere.

use crate::{Attachment, EntityKey, EntityKind, Handling, Key, Text, Waits, check};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
