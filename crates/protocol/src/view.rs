//! Everything clients show, and the changes to it.

use crate::{Agent, Card, Entity, Key, Request, Settings, Task, card_order, newest_tasks};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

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
    /// The agents Pico can run, as far as it knows, the one it would pick by itself first.
    #[serde(default)]
    pub agents: Vec<Agent>,
    /// How Pico works, as you've chosen.
    #[serde(default)]
    pub settings: Settings,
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
    Settings(Settings),
}

/// One change to the view: what's at `key` is now `value` (`None`: it's gone). Applied in order
/// of `cursor`, a client's copy stays the same as the hub's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub cursor: u64,
    pub key: Key,
    pub value: Option<Item>,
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
            Some(Item::Settings(s)) => self.settings = s.clone(),
            None => {}
        }
    }
}
