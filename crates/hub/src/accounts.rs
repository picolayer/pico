//! The agents Pico can run, and the account each is signed in to: what's left of its plan, whether
//! it's out of usage and until when. Built from the log, times included: a window starts over when
//! an event says its time came, never by looking at a clock.

use crate::events::{Actor, Event, Kind, RunEnd};
use pico_protocol::{Agent, AgentId, Key, Out};

pub struct Accounts([Account; AgentId::ALL.len()]);

pub struct Account {
    pub agent: Agent,
    /// Something is known of it.
    known: bool,
    /// What it had when it was refused was full: room in every window means it's back.
    was_full: bool,
    /// Back, but nothing has gone well on it since: one thing at a time, until something does.
    pub trying: bool,
}

impl Default for Accounts {
    fn default() -> Accounts {
        Accounts(AgentId::ALL.map(|id| Account { agent: Agent::new(id), known: false, was_full: false, trying: false }))
    }
}

impl Accounts {
    /// Take in one event; the agent it changed, if it changed one. `resume`: work that waited for
    /// usage goes on by itself.
    pub fn apply(&mut self, e: &Event, resume: bool) -> Option<Key> {
        let id = match &e.kind {
            Kind::AgentSeen { agent, .. }
            | Kind::UsageSeen { agent, .. }
            | Kind::OutOfUsage { agent, .. }
            | Kind::UsageBack { agent }
            | Kind::SignInAsked { agent }
            | Kind::SignInEnded { agent, .. } => *agent,
            _ => return None,
        };
        let account = self.get_mut(id);
        let Account { agent, known, was_full, trying } = account;
        *known = true;
        match &e.kind {
            Kind::AgentSeen { seen, .. } => {
                // Another account's plan: nothing of this one's holds for it.
                if seen.who.is_some() && agent.seen.who.is_some() && seen.who != agent.seen.who {
                    (agent.windows, agent.windows_at, agent.out) = (vec![], None, None);
                }
                agent.seen = seen.clone();
            }
            Kind::UsageSeen { windows, .. } => {
                agent.windows.clone_from(windows);
                agent.windows_at = Some(e.at);
                if !is_full(agent) {
                    *trying = false;
                    if *was_full {
                        agent.out = None;
                    }
                }
            }
            Kind::OutOfUsage { until, known, .. } => {
                agent.out = Some(Out { until: *until, known: *known, back: false });
                *was_full = is_full(agent);
                *trying = false;
            }
            Kind::UsageBack { .. } => {
                for w in agent.windows.iter_mut().filter(|w| w.resets_at.is_some_and(|at| at <= e.at)) {
                    (w.used, w.resets_at) = (0, None);
                }
                let yours = e.actor == Actor::You;
                if let Some(out) = &mut agent.out
                    && (yours || out.until <= e.at)
                {
                    out.back = true;
                    if yours || resume {
                        agent.out = None;
                        *trying = true;
                    }
                }
            }
            Kind::SignInAsked { .. } => (agent.signing_in, agent.problem) = (true, None),
            Kind::SignInEnded { problem, .. } => {
                (agent.signing_in, agent.problem) = (false, problem.clone());
            }
            _ => {}
        }
        Some(Key::Agent(id))
    }

    /// Something run on `agent` went well: what waits for it needn't go one at a time.
    pub fn went_well(&mut self, agent: AgentId, end: &RunEnd) {
        if matches!(end, RunEnd::Reported { .. }) {
            self.get_mut(agent).trying = false;
        }
    }

    pub fn get(&self, id: AgentId) -> &Account {
        &self.0[id as usize]
    }

    fn get_mut(&mut self, id: AgentId) -> &mut Account {
        &mut self.0[id as usize]
    }

    pub fn all(&self) -> impl Iterator<Item = &Agent> {
        self.0.iter().map(|a| &a.agent)
    }

    /// Those something is known of.
    pub fn known(&self) -> impl Iterator<Item = &Agent> {
        self.0.iter().filter(|a| a.known).map(|a| &a.agent)
    }

    /// When the next window starts over, or what's out is tried again, if any will be. `resume`:
    /// by itself.
    pub fn next_time(&self, resume: bool) -> Option<i64> {
        self.all().filter_map(|a| next_time(a, resume)).min()
    }

    /// The agent whose time came first, if one's has come by `now`.
    pub fn next_due(&self, now: i64, resume: bool) -> Option<AgentId> {
        let due = self.all().filter_map(|a| Some((next_time(a, resume)?, a.id)));
        due.filter(|(at, _)| *at <= now).min().map(|(_, agent)| agent)
    }
}

fn next_time(a: &Agent, resume: bool) -> Option<i64> {
    // One that's back and waits for your word is due as soon as it needn't.
    let out = a.out.filter(|o| resume || !o.back).map(|o| o.until);
    a.windows.iter().filter_map(|w| w.resets_at).chain(out).min()
}

fn is_full(a: &Agent) -> bool {
    a.windows.iter().any(|w| w.used >= 100)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pico_protocol::{Login, Seen, Window};

    const CLAUDE: AgentId = AgentId::Claude;

    fn event(at: i64, actor: Actor, kind: Kind) -> Event {
        Event { seq: 1, id: String::new(), at, actor, kind }
    }

    /// Claude Code's account once `kinds` happened, each at its time.
    fn after(resume: bool, kinds: impl IntoIterator<Item = (i64, Actor, Kind)>) -> Accounts {
        let mut accounts = Accounts::default();
        for (at, actor, kind) in kinds {
            accounts.apply(&event(at, actor, kind), resume);
        }
        accounts
    }

    fn windows(five_hours: u8, resets_at: i64) -> Kind {
        let window = |minutes, used, at| Window { minutes, used, resets_at: Some(at) };
        Kind::UsageSeen { agent: CLAUDE, windows: vec![window(300, five_hours, resets_at), window(10_080, 40, 9_000)] }
    }

    fn out(until: i64) -> Kind {
        Kind::OutOfUsage { agent: CLAUDE, until, known: true }
    }

    #[test]
    fn a_window_starts_over_when_its_time_comes_and_not_before() {
        let accounts = after(true, [(1, Actor::Pico, windows(60, 500))]);
        assert_eq!((accounts.next_time(true), accounts.next_due(499, true)), (Some(500), None));
        assert_eq!(accounts.next_due(500, true), Some(CLAUDE));
        let accounts =
            after(true, [(1, Actor::Pico, windows(60, 500)), (500, Actor::Pico, Kind::UsageBack { agent: CLAUDE })]);
        let agent = &accounts.get(CLAUDE).agent;
        assert_eq!(agent.windows.iter().map(|w| w.used).collect::<Vec<_>>(), [0, 40]);
        assert_eq!(accounts.next_time(true), Some(9_000));
    }

    #[test]
    fn out_of_usage_ends_at_its_time_and_one_thing_is_tried_first() {
        let back = Kind::UsageBack { agent: CLAUDE };
        let mut accounts =
            after(true, [(1, Actor::Pico, windows(100, 500)), (2, Actor::Pico, out(500)), (500, Actor::Pico, back)]);
        let account = accounts.get(CLAUDE);
        assert!(account.agent.out.is_none() && account.trying);
        accounts.apply(&event(501, Actor::Pico, windows(1, 900)), true);
        assert!(!accounts.get(CLAUDE).trying);
    }

    #[test]
    fn with_going_on_by_itself_off_it_waits_for_your_word() {
        let back = |at, actor| (at, actor, Kind::UsageBack { agent: CLAUDE });
        let accounts = after(false, [(2, Actor::Pico, out(500)), back(500, Actor::Pico)]);
        assert_eq!(accounts.get(CLAUDE).agent.out, Some(Out { until: 500, known: true, back: true }));
        assert_eq!(accounts.next_time(false), None);
        assert_eq!(accounts.next_due(501, true), Some(CLAUDE), "due at once when it's switched on");
        let accounts = after(false, [(2, Actor::Pico, out(500)), back(3, Actor::You)]);
        assert_eq!(accounts.get(CLAUDE).agent.out, None, "your word is enough before its time too");
    }

    #[test]
    fn room_in_every_window_ends_it_early_only_if_a_full_one_was_why() {
        let kinds = |full| {
            [(1, Actor::Pico, windows(full, 500)), (2, Actor::Pico, out(500)), (3, Actor::Pico, windows(5, 500))]
        };
        assert_eq!(after(true, kinds(100)).get(CLAUDE).agent.out, None);
        assert!(after(true, kinds(50)).get(CLAUDE).agent.out.is_some(), "it's out of something else");
    }

    #[test]
    fn another_account_starts_with_nothing_known_of_its_plan() {
        let seen = |who: &str| {
            let seen = Seen { login: Login::SignedIn, who: Some(who.into()), ..Seen::default() };
            Kind::AgentSeen { agent: CLAUDE, seen }
        };
        let accounts = after(
            true,
            [
                (1, Actor::Pico, seen("ana@example.com")),
                (2, Actor::Pico, windows(100, 500)),
                (3, Actor::Pico, out(500)),
                (4, Actor::Pico, seen("sam@example.com")),
            ],
        );
        let agent = &accounts.get(CLAUDE).agent;
        assert!(agent.windows.is_empty() && agent.out.is_none());
    }
}
