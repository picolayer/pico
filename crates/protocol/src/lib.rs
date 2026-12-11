//! What the hub and its clients say to each other: the view models clients draw, the changes
//! to them, and the intents clients send. Nothing here decides anything; the hub does.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::sync::Arc;

/// Something you said to Pico, as the panel shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// Its key, `m` and the event's sequence number (`m12`): it opens it anywhere.
    pub key: String,
    /// The event's sequence number: what's said later has a larger one.
    pub seq: u64,
    /// Shared, so every copy of the view (and every frame that draws it) costs a count, not a
    /// copy of the text.
    pub text: Arc<str>,
    /// When you said it, in milliseconds since the Unix epoch.
    pub at: i64,
}

/// What a card asks of you (docs/model.md → Card).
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
    Text { text: Arc<str> },
    Facts { facts: Vec<Fact> },
}

/// The most facts a Facts block holds.
pub const MAX_FACTS: usize = 6;

/// One answer a choice offers (or a next step a note does).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardOption {
    /// Unique on its card: what an answer names.
    pub id: String,
    pub label: Arc<str>,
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
}

impl CardContent {
    /// What's wrong with it as a card, if anything.
    pub fn problem(&self) -> Option<String> {
        if self.title.trim().is_empty() {
            return Some("a card needs a title".into());
        }
        if self.kind == CardKind::Choice && self.options.is_empty() {
            return Some("a choice needs options".into());
        }
        if self.options.len() > MAX_OPTIONS {
            return Some(format!("at most {MAX_OPTIONS} options"));
        }
        for (i, o) in self.options.iter().enumerate() {
            if o.id.is_empty() || o.label.trim().is_empty() {
                return Some("each option needs an id and a label".into());
            }
            if self.options[..i].iter().any(|p| p.id == o.id) {
                return Some(format!("two options are {:?}", o.id));
            }
        }
        if let Some(s) = &self.suggested
            && !self.options.iter().any(|o| &o.id == s)
        {
            return Some(format!("the suggestion {s:?} isn't an option"));
        }
        let most = self.blocks.iter().map(|b| if let Block::Facts { facts } = b { facts.len() } else { 0 }).max();
        if let Some(n) = most.filter(|n| *n > MAX_FACTS) {
            return Some(format!("at most {MAX_FACTS} facts in a block, not {n}"));
        }
        None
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
    pub key: String,
    pub seq: u64,
    /// When it went up, in ms since the epoch.
    pub at: i64,
    #[serde(flatten)]
    pub state: CardState,
    #[serde(flatten)]
    pub content: CardContent,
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
}

/// What a patch puts in the view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "item", rename_all = "snake_case")]
pub enum Item {
    Request(Request),
    Card(Card),
}

/// One change to the view: what's at `key` is now `value` (`None`: it's gone). Applied in order
/// of `cursor`, a client's copy stays the same as the hub's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub cursor: u64,
    pub key: String,
    pub value: Option<Item>,
}

/// Tell Pico something.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Say {
    pub text: String,
}

/// Put a card off until `until` (ms since the epoch), or, with no time, until you bring it back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snooze {
    #[serde(default)]
    pub until: Option<i64>,
}

/// Why the hub didn't do what it was asked: a code clients can say in their own words (`blank`,
/// `not_found`, `not_up`, `not_held`, `not_later`, `past`, `no_such_option`, `invalid`, `store`,
/// `unauthorized`, `internal`), and the hub's own sentence, in English, for what has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub code: String,
    pub message: String,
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
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    fn req(key: &str, seq: u64) -> Request {
        Request { key: key.into(), seq, text: key.into(), at: 0 }
    }

    fn card(seq: u64, kind: CardKind, priority: Priority) -> Card {
        Card {
            key: format!("c{seq}"),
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
            },
        }
    }

    fn patch(cursor: u64, key: &str, value: Option<Item>) -> Patch {
        Patch { cursor, key: key.into(), value }
    }

    fn keys(v: &View) -> Vec<&str> {
        v.cards.iter().map(|c| c.key.as_str()).collect()
    }

    #[test]
    fn patches_keep_newest_first_and_skip_what_is_already_in() {
        let mut v = View::default();
        v.apply(&patch(1, "m1", Some(Item::Request(req("m1", 1)))));
        v.apply(&patch(2, "m2", Some(Item::Request(req("m2", 2)))));
        v.apply(&patch(2, "m2", None));
        assert_eq!(v.requests.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["m2", "m1"]);
        v.apply(&patch(3, "m1", None));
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
            v.apply(&patch(c.seq, &c.key, Some(Item::Card(c.clone()))));
        }
        assert_eq!(keys(&v), ["c3", "c4", "c2", "c1", "c5"]);
        v.apply(&patch(6, "c4", None));
        assert_eq!(keys(&v), ["c3", "c2", "c1", "c5"]);
    }

    #[test]
    fn a_card_and_its_answer_read_back_as_written() {
        let mut c = card(7, CardKind::Choice, Priority::P1);
        c.content.options = vec![CardOption { id: "retry".into(), label: "Retry".into() }];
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
        let option = |id: &str| CardOption { id: id.into(), label: id.into() };
        c.options = vec![option("a"), option("a")];
        assert_eq!(c.problem().as_deref(), Some("two options are \"a\""));
        c.options[1].id = "b".into();
        c.suggested = Some("c".into());
        assert_eq!(c.problem().as_deref(), Some("the suggestion \"c\" isn't an option"));
        c.suggested = Some("b".into());
        assert_eq!(c.problem(), None);
    }
}
