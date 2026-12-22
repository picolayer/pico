//! The cards in the inbox: built from the log, one event at a time. A card is up until you
//! answer it, held while the answer can be taken back, then closed and gone from the inbox (its
//! outcome stays in the log). Snoozed, it's later: out of sight until its time, then up again.

use crate::events::{Asks, Event, Kind};
use crate::world::World;
use pico_protocol::{Answer, Card, CardState, EntityKey, Key, card_order};
use std::collections::{BTreeMap, HashMap};

/// A field's name on a card: its extension's id and its own (`ci/status`).
fn field_name(extension: &EntityKey, field: &str) -> String {
    let id = extension.to_string();
    format!("{}/{field}", id.strip_prefix("extension:").unwrap_or(&id))
}

#[derive(Default)]
pub struct Cards {
    /// Every card not closed yet, by the sequence number of the event that put it up.
    open: HashMap<u64, Card>,
    /// The work behind those that are from some, and what their options do.
    asks: HashMap<u64, Asks>,
}

/// What's due for a card whose time has come, named by its sequence number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Due {
    /// Its hold is over: it closes with this answer.
    Close(u64, Answer),
    /// Its snooze is over: it's up again.
    Wake(u64),
}

impl Cards {
    /// Take in one event (`world` as of it); the key of the card it changed, if it changed one.
    pub fn apply(&mut self, e: &Event, world: &World) -> Option<Key> {
        let card = match &e.kind {
            Kind::CardUp { card, asks } => {
                // Its messages as they were said: they never change.
                let sources = card
                    .from
                    .iter()
                    .filter_map(|k| if let Key::Message(seq) = k { world.message(*seq).cloned() } else { None })
                    .collect();
                let up = Card {
                    key: Key::Card(e.seq),
                    seq: e.seq,
                    at: e.at,
                    state: CardState::Up { new: true },
                    content: card.clone(),
                    sources,
                    fields: BTreeMap::new(),
                    task: asks.as_ref().map(|a| Key::Task(a.task)),
                };
                self.open.insert(e.seq, up);
                if let Some(asks) = asks {
                    self.asks.insert(e.seq, asks.clone());
                }
                e.seq
            }
            Kind::CardOpened { card } => {
                if let CardState::Up { new } = &mut self.open.get_mut(card)?.state {
                    *new = false;
                }
                *card
            }
            Kind::CardAnswered { card, answer, until } => {
                self.open.get_mut(card)?.state = CardState::Held { answer: answer.clone(), until: *until };
                *card
            }
            // Answering it, or bringing it back yourself, was seeing it.
            Kind::CardUnheld { card } | Kind::CardUnsnoozed { card } => {
                self.open.get_mut(card)?.state = CardState::Up { new: false };
                *card
            }
            Kind::CardClosed { card, .. } | Kind::CardExpired { card } => {
                self.asks.remove(card);
                self.open.remove(card)?;
                *card
            }
            Kind::CardSnoozed { card, until } => {
                self.open.get_mut(card)?.state = CardState::Later { until: *until };
                *card
            }
            Kind::CardField { card, extension, field, value } => {
                let fields = &mut self.open.get_mut(card)?.fields;
                let name = field_name(extension, field);
                match value {
                    Some(v) => fields.insert(name, v.clone()),
                    None => fields.remove(&name),
                };
                *card
            }
            // Back as if it had just come: you haven't seen it since.
            Kind::CardWoke { card } => {
                self.open.get_mut(card)?.state = CardState::Up { new: true };
                *card
            }
            _ => return None,
        };
        Some(Key::Card(card))
    }

    /// The card put up by event `seq`, if it's in the inbox.
    pub fn get(&self, seq: u64) -> Option<&Card> {
        self.open.get(&seq)
    }

    /// The work behind card `seq`, if it's from some.
    pub fn asks(&self, seq: u64) -> Option<&Asks> {
        self.asks.get(&seq)
    }

    /// The cards in the inbox from task `task`, oldest first.
    pub fn of_task(&self, task: u64) -> Vec<&Card> {
        let mut cards: Vec<&Card> =
            self.asks.iter().filter(|(_, a)| a.task == task).filter_map(|(seq, _)| self.open.get(seq)).collect();
        cards.sort_by_key(|c| c.seq);
        cards
    }

    /// Every card in the inbox, in the order it shows them.
    pub fn all(&self) -> Vec<Card> {
        let mut all: Vec<Card> = self.open.values().cloned().collect();
        all.sort_by(card_order);
        all
    }

    /// The card whose time came first, if one's has come by `now`: a hold over, or a snooze.
    pub fn next_due(&self, now: i64) -> Option<Due> {
        self.open
            .values()
            .filter_map(|c| match &c.state {
                CardState::Held { answer, until } if *until <= now => {
                    Some((*until, c.seq, Due::Close(c.seq, answer.clone())))
                }
                CardState::Later { until: Some(until) } if *until <= now => Some((*until, c.seq, Due::Wake(c.seq))),
                _ => None,
            })
            .min_by_key(|&(until, seq, _)| (until, seq))
            .map(|(.., due)| due)
    }

    /// When the next card's time comes (a hold ending, a snooze over), if any's will.
    pub fn next_time(&self) -> Option<i64> {
        self.open
            .values()
            .filter_map(|c| match c.state {
                CardState::Held { until, .. } | CardState::Later { until: Some(until) } => Some(until),
                CardState::Up { .. } | CardState::Later { until: None } => None,
            })
            .min()
    }
}
