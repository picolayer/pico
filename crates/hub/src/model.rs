//! Everything clients show, built from the log: what you said, the cards in the inbox, and the
//! entities they're about. Each event changes at most one item, named by its key.

use crate::cards::{Cards, Due};
use crate::events::{Event, Kind};
use crate::requests::Requests;
use crate::world::World;
use pico_protocol::{Card, Entity, EntityKey, Item, Key, Message, Patch, View};

#[derive(Default)]
pub struct Model {
    requests: Requests,
    cards: Cards,
    world: World,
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
        let changed = self.world.apply(e);
        let key = self.requests.apply(e).or(changed).or_else(|| self.cards.apply(e, &self.world))?;
        Some(Patch { cursor: e.seq, value: self.item(&key), key })
    }

    /// What's at `key` now (`None`: nothing, or a card that has closed).
    pub fn item(&self, key: &Key) -> Option<Item> {
        match key {
            Key::Request(seq) => self.requests.get(*seq).map(|r| Item::Request(r.clone())),
            Key::Card(seq) => self.cards.get(*seq).map(|c| Item::Card(c.clone())),
            Key::Entity(k) => self.world.entity(k).map(|e| Item::Entity(e.clone())),
        }
    }

    /// The card at `key`, if it's in the inbox.
    pub fn card(&self, key: &Key) -> Option<&Card> {
        match key {
            Key::Card(seq) => self.cards.get(*seq),
            Key::Request(_) | Key::Entity(_) => None,
        }
    }

    pub fn entity(&self, key: &EntityKey) -> Option<&Entity> {
        self.world.entity(key)
    }

    /// The message at `key`: something said or heard.
    pub fn message(&self, key: &Key) -> Option<&Message> {
        if let Key::Request(seq) = key { self.world.message(*seq) } else { None }
    }

    /// When the next card's time comes (a hold ending, a snooze over), if any's will.
    pub fn next_time(&self) -> Option<i64> {
        self.cards.next_time()
    }

    /// The card whose time came first, if one's has come by `now`.
    pub fn next_due(&self, now: i64) -> Option<Due> {
        self.cards.next_due(now)
    }

    /// The last event taken in.
    pub fn cursor(&self) -> u64 {
        self.cursor
    }

    pub fn view(&self) -> View {
        View {
            cursor: self.cursor,
            cards: self.cards.all(),
            requests: self.requests.newest(),
            entities: self.world.entities(),
        }
    }
}

/// The key of what `e` changes in the view, if anything, without applying it.
pub fn touches(e: &Event) -> Option<Key> {
    Some(match &e.kind {
        Kind::Said { .. } => Key::Request(e.seq),
        Kind::Heard { .. } => return None,
        Kind::Claimed { entity } => Key::Entity(entity.key.clone()),
        Kind::Reported { person, .. } => Key::Entity(person.clone()),
        Kind::CardUp { .. } => Key::Card(e.seq),
        Kind::CardOpened { card }
        | Kind::CardAnswered { card, .. }
        | Kind::CardUnheld { card }
        | Kind::CardClosed { card, .. }
        | Kind::CardSnoozed { card, .. }
        | Kind::CardWoke { card }
        | Kind::CardUnsnoozed { card }
        | Kind::CardField { card, .. } => Key::Card(*card),
    })
}
