//! What cards are about: people, projects, contexts, PRs and issues, and the extensions that add
//! fields to cards.

use crate::{EntityKey, EntityKind, MAX_ABOUT, Tone, check};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
