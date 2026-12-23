//! Everything clients show, built from the log: what you said, the cards in the inbox, and the
//! entities they're about. Each event changes at most one item, named by its key.

use crate::accounts::Accounts;
use crate::cards::{Cards, Due};
use crate::events::{Event, Kind};
use crate::requests::Requests;
use crate::spend::Spend;
use crate::work::Work;
use crate::world::World;
use pico_protocol::{AgentId, Card, Entity, EntityKey, Item, Key, Message, Patch, Settings, View};
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub struct Model {
    pub requests: Requests,
    pub cards: Cards,
    pub work: Work,
    pub accounts: Accounts,
    pub spend: Spend,
    pub settings: Settings,
    world: World,
    cursor: u64,
    /// The last event that touched each item, both ways: what a client catching up needs, in the
    /// order it needs it, without reading the log.
    touched: HashMap<Key, u64>,
    last_changes: BTreeMap<u64, Key>,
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
        if let Some(key) = self.touches(e) {
            if let Some(before) = self.touched.insert(key.clone(), e.seq) {
                self.last_changes.remove(&before);
            }
            self.last_changes.insert(e.seq, key);
        }
        if let Kind::SettingChanged { change } = &e.kind {
            self.settings.apply(change);
            return Some(self.patch(e.seq, Key::Settings));
        }
        let changed = self.world.apply(e);
        let key = self
            .requests
            .apply(e)
            .or(changed)
            .or_else(|| self.work.apply(e))
            .or_else(|| self.cards.apply(e, &self.world))
            .or_else(|| self.accounts.apply(e, self.settings.agents.resume));
        if let Kind::RunEnded { run, end, .. } = &e.kind
            && let Some(by) = self.work.by(*run)
        {
            self.accounts.went_well(by.agent, end);
        }
        self.spend.apply(e, &self.work);
        key.map(|key| self.patch(e.seq, key))
    }

    /// What's at `key` now, as the change event `cursor` made.
    fn patch(&self, cursor: u64, key: Key) -> Patch {
        Patch { cursor, value: self.item(&key), key }
    }

    /// What's at `key` now (`None`: nothing, or a card that has closed).
    pub fn item(&self, key: &Key) -> Option<Item> {
        match key {
            Key::Message(seq) => self.requests.get(*seq).map(|r| Item::Request(r.clone())),
            Key::Card(seq) => self.cards.get(*seq).map(|c| Item::Card(c.clone())),
            Key::Task(seq) => self.work.job(*seq).map(|j| Item::Task(j.task.clone())),
            Key::Agent(id) => Some(Item::Agent(self.accounts.get(*id).agent.clone())),
            Key::Entity(k) => self.world.entity(k).map(|e| Item::Entity(e.clone())),
            Key::Settings => Some(Item::Settings(self.settings.clone())),
            // A run shows in its task.
            Key::Run(_) => None,
        }
    }

    /// The card at `key`, if it's in the inbox.
    pub fn card(&self, key: &Key) -> Option<&Card> {
        match key {
            Key::Card(seq) => self.cards.get(*seq),
            Key::Message(_) | Key::Task(_) | Key::Run(_) | Key::Agent(_) | Key::Entity(_) | Key::Settings => None,
        }
    }

    pub fn entity(&self, key: &EntityKey) -> Option<&Entity> {
        self.world.entity(key)
    }

    /// The message at `key`: something said or heard.
    pub fn message(&self, key: &Key) -> Option<&Message> {
        if let Key::Message(seq) = key { self.world.message(*seq) } else { None }
    }

    /// When the next time comes for something by itself (a hold ending, a snooze over, usage
    /// back), if any will.
    pub fn next_time(&self) -> Option<i64> {
        self.cards.next_time().into_iter().chain(self.accounts.next_time(self.settings.agents.resume)).min()
    }

    /// The card whose time came first, if one's has come by `now`.
    pub fn next_due(&self, now: i64) -> Option<Due> {
        self.cards.next_due(now)
    }

    /// The agent whose usage is back by `now`, if one's is.
    pub fn next_back(&self, now: i64) -> Option<AgentId> {
        self.accounts.next_due(now, self.settings.agents.resume)
    }

    /// What changed after `cursor`: each item touched since, as it is now, in the order of its
    /// last change.
    pub fn since(&self, cursor: u64) -> Vec<Patch> {
        self.last_changes.range(cursor.saturating_add(1)..).map(|(seq, key)| self.patch(*seq, key.clone())).collect()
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
            tasks: self.work.view(),
            entities: self.world.entities(),
            agents: self.accounts.known().cloned().collect(),
            settings: self.settings.clone(),
        }
    }

    /// The key of what `e` changes in the view, if anything.
    fn touches(&self, e: &Event) -> Option<Key> {
        Some(match &e.kind {
            Kind::Said { .. } => Key::Message(e.seq),
            Kind::Handled { request, .. } | Kind::NotHandled { request, .. } | Kind::Retried { request } => {
                Key::Message(*request)
            }
            Kind::Heard { .. } | Kind::Acting { .. } | Kind::LeadRan { .. } | Kind::Attended { .. } => return None,
            Kind::SettingChanged { .. } => Key::Settings,
            Kind::Waiting { what, .. } => what.clone(),
            Kind::AgentSeen { agent, .. }
            | Kind::UsageSeen { agent, .. }
            | Kind::OutOfUsage { agent, .. }
            | Kind::UsageBack { agent }
            | Kind::SignInAsked { agent }
            | Kind::SignInEnded { agent, .. } => Key::Agent(*agent),
            Kind::Claimed { entity } => Key::Entity(entity.key.clone()),
            Kind::Reported { person, .. } => Key::Entity(person.clone()),
            Kind::TaskStarted { .. } => Key::Task(e.seq),
            Kind::TaskTold { task, .. }
            | Kind::TaskStopped { task }
            | Kind::TaskPlaced { task, .. }
            | Kind::TaskNow { task }
            | Kind::RunStarted { task, .. } => Key::Task(*task),
            Kind::RunEnded { run, .. } | Kind::PermissionAnswered { run, .. } => {
                self.work.job_of(*run)?.task.key.clone()
            }
            Kind::CardUp { .. } => Key::Card(e.seq),
            Kind::CardOpened { card }
            | Kind::CardAnswered { card, .. }
            | Kind::CardUnheld { card }
            | Kind::CardClosed { card, .. }
            | Kind::CardExpired { card }
            | Kind::CardSnoozed { card, .. }
            | Kind::CardWoke { card }
            | Kind::CardUnsnoozed { card }
            | Kind::CardField { card, .. } => Key::Card(*card),
        })
    }
}
