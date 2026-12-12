//! What cards are about and where they came from, built from the log: the entities (people,
//! projects, contexts, PRs and issues), each as last claimed, and the messages, as they were said.

use crate::events::{Event, Kind};
use pico_protocol::{Entity, EntityKey, Heard, Key, Message};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

#[derive(Default)]
pub struct World {
    entities: BTreeMap<EntityKey, Entity>,
    /// Every message, by the number of the event that said or heard it.
    messages: HashMap<u64, Message>,
}

impl World {
    /// Take in one event; the key of the entity it changed, if it changed one.
    pub fn apply(&mut self, e: &Event) -> Option<Key> {
        match &e.kind {
            Kind::Said { text } => {
                let heard = Heard {
                    source: "pico".into(),
                    conversation: None,
                    name: "you".into(),
                    person: None,
                    text: Arc::clone(text),
                    at: Some(e.at),
                    url: None,
                };
                self.messages.insert(e.seq, Message { key: Key::Request(e.seq), heard });
                None
            }
            Kind::Heard { message } => {
                let mut heard = message.clone();
                heard.at = heard.at.or(Some(e.at));
                self.messages.insert(e.seq, Message { key: Key::Request(e.seq), heard });
                None
            }
            Kind::Claimed { entity } => {
                self.entities.insert(entity.key.clone(), entity.clone());
                Some(Key::Entity(entity.key.clone()))
            }
            _ => None,
        }
    }

    pub fn entity(&self, key: &EntityKey) -> Option<&Entity> {
        self.entities.get(key)
    }

    /// The message said or heard as event `seq`.
    pub fn message(&self, seq: u64) -> Option<&Message> {
        self.messages.get(&seq)
    }

    /// Every entity, by key.
    pub fn entities(&self) -> Vec<Entity> {
        self.entities.values().cloned().collect()
    }
}
