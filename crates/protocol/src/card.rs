//! A card: what it says and asks, where it is, and what you did with it.

use crate::{EntityKey, FieldValue, Key, Message, Text, check};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::sync::Arc;

/// The most entities a card is about, and messages it comes from.
pub const MAX_ABOUT: usize = 24;
pub const MAX_FROM: usize = 8;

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

/// Put a card off until `until` (ms since the epoch), or, with no time, until you bring it back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snooze {
    #[serde(default)]
    pub until: Option<i64>,
}
