//! Everything clients show, built from the log: what you said and the cards in the inbox. Each
//! event changes at most one item, named by its key.

use crate::cards::{self, Cards};
use crate::events::{Event, Kind};
use crate::requests::{self, Requests};
use pico_protocol::{Item, Patch, View};

#[derive(Default)]
pub struct Model {
    requests: Requests,
    pub cards: Cards,
    cursor: u64,
}

impl Model {
    /// Built from every event, oldest first.
    pub fn from_events<'a>(events: impl IntoIterator<Item = &'a Event>) -> Model {
        let mut m = Model::default();
        for e in events {
            m.apply(e);
        }
        m
    }

    /// Take in one event: the change it makes to the view, if any.
    pub fn apply(&mut self, e: &Event) -> Option<Patch> {
        self.cursor = self.cursor.max(e.seq);
        let key = self.requests.apply(e).or_else(|| self.cards.apply(e))?;
        Some(Patch { cursor: e.seq, value: self.item(&key), key })
    }

    /// What's at `key` now (`None`: nothing, or a card that has closed).
    pub fn item(&self, key: &str) -> Option<Item> {
        if let Some(r) = self.requests.get(key) {
            return Some(Item::Request(r.clone()));
        }
        self.cards.get(key).map(|c| Item::Card(c.clone()))
    }

    pub fn view(&self) -> View {
        View { cursor: self.cursor, cards: self.cards.all(), requests: self.requests.newest() }
    }
}

/// The key of what `e` changes, without applying it.
pub fn touches(e: &Event) -> String {
    match &e.kind {
        Kind::Said { .. } => requests::key_of(e.seq),
        Kind::CardUp { .. } => cards::key_of(e.seq),
        Kind::CardOpened { key }
        | Kind::CardAnswered { key, .. }
        | Kind::CardUnheld { key }
        | Kind::CardClosed { key, .. }
        | Kind::CardSnoozed { key, .. }
        | Kind::CardWoke { key }
        | Kind::CardUnsnoozed { key } => key.clone(),
    }
}
