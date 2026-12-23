//! What the hub keeps of its agents (whose accounts they are, what's left of their plans, whether
//! they're out of usage), and what starts next on which of them, or why it waits.

use crate::doing::{Asked, Started};
use crate::events::{Actor, By, Kind, Used};
use crate::hub::{Hub, Inner, Refused};
use crate::pick::{Ask, Pick, pick};
use crate::spend::MAX_DAYS;
use anyhow::Result;
use pico_protocol::{
    Agent, AgentId, AgentSettings, Attended, EntityBody, Key, Login, MAX_LOOK_MS, Problem, Seen, Spending, Task, Waits,
    Window,
};
use std::sync::Arc;
use tokio::sync::watch;

/// How long until an account out of usage is tried again when nothing says when it's back.
const RETRY_MS: i64 = 15 * 60 * 1000;
/// Two reports of when a window starts over that differ by less say the same.
const SAME_TIME_MS: i64 = 2 * 60 * 1000;

/// Why an agent could do no more for now, whatever it was doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Its account is out of usage, until then when it said (ms since the epoch).
    OutOfUsage {
        resets_at: Option<i64>,
    },
    SignedOut,
}

impl Inner {
    /// The facts of agent `agent` refusing to go on for `why`.
    pub(crate) fn refused(&self, agent: AgentId, why: Refusal, now: i64) -> Vec<(Actor, Kind)> {
        let Agent { seen, windows, out, .. } = &self.model.accounts.get(agent).agent;
        let fact = match why {
            Refusal::SignedOut => (seen.login != Login::SignedOut).then(|| signed_out(agent, seen)),
            Refusal::OutOfUsage { resets_at } => {
                let full = windows.iter().filter(|w| w.used >= 100).filter_map(|w| w.resets_at).max();
                let known = resets_at.or(full).filter(|at| *at > now);
                let until = known.unwrap_or(now + RETRY_MS);
                // Said already, by something else that ran into it.
                let said = out.is_some_and(|o| !o.back && o.until >= until);
                (!said).then_some(Kind::OutOfUsage { agent, until, known: known.is_some() })
            }
        };
        fact.map(|f| (Actor::Pico, f)).into_iter().collect()
    }

    /// Whether something may start on `agent` now: when it's only being tried again, one at a time.
    fn may_start(&self, agent: AgentId) -> bool {
        let work = &self.model.work;
        !self.model.accounts.get(agent).trying
            || !work.live().any(|run| work.by(run).is_some_and(|by| by.agent == agent))
    }
}

/// `agent` turned out to be signed out: whose account it was is still known.
fn signed_out(agent: AgentId, seen: &Seen) -> Kind {
    Kind::AgentSeen { agent, seen: Seen { login: Login::SignedOut, ..seen.clone() } }
}

/// What starts `what` waiting for `on`, or no longer, unless that's how it `was`.
fn waiting(what: Key, was: Option<Waits>, on: Option<Waits>) -> Option<(Actor, Kind)> {
    (was != on).then_some((Actor::Pico, Kind::Waiting { what, on }))
}

impl Hub {
    /// What you said that's waited longest to be dealt with, and what deals with it: none when
    /// nothing waits but on an agent (it's said so).
    pub(crate) fn next_asked(&self) -> Result<Option<(Asked, By)>> {
        let next = {
            let mut inner = self.inner();
            let model = &inner.model;
            let Some(next) = model.requests.next_waiting().cloned() else { return Ok(None) };
            let picked = pick(Ask::Lead, model.agents(), &model.accounts);
            let on = if let Pick::Wait(w) = &picked { Some(*w) } else { None };
            let was = |seq| model.requests.get(seq).and_then(|r| r.waits);
            let facts = model.requests.waiting().filter_map(|r| waiting(Key::Message(r), was(r), on)).collect();
            self.commit_all(&mut inner, facts, self.now())?;
            match picked {
                Pick::Run(by) if inner.may_start(by.agent) => Some((next, by)),
                _ => None,
            }
        };
        next.map(|(r, by)| Ok((self.asked(&r)?, by))).transpose()
    }

    /// Start the next run, for the most urgent task that an agent can take, unless `max` are going.
    /// Those that must wait for an agent say so from here on.
    pub(crate) fn start_run(&self, max: usize) -> Result<Option<Started>> {
        let (run, by, job, request) = {
            let mut inner = self.inner();
            let model = &inner.model;
            let settings = model.agents();
            let mut room = model.work.live().len() < max;
            let mut next = None;
            let mut facts = vec![];
            for job in model.work.ready() {
                let critical = job.is_critical(settings.critical);
                let picked = pick(Ask::Work { project: job.project.as_ref(), critical }, settings, &model.accounts);
                let on = if let Pick::Wait(w) = &picked { Some(*w) } else { None };
                facts.extend(waiting(job.task.key.clone(), job.task.waits, on));
                if let Pick::Run(by) = picked
                    && room
                    && inner.may_start(by.agent)
                {
                    room = false;
                    next = Some((job.task.seq, by));
                }
            }
            self.commit_all(&mut inner, facts, self.now())?;
            let Some((task, by)) = next else { return Ok(None) };
            let started = Kind::RunStarted { task, by: Some(by.clone()) };
            let run = self.commit(&mut inner, Actor::Pico, started, self.now())?.seq;
            let Some(job) = inner.model.work.job(task).cloned() else { return Ok(None) };
            let request = inner.model.requests.get(job.request).cloned();
            (run, by, job, request)
        };
        // Read outside the lock: a long text is a file.
        let asked = match &request {
            Some(r) => self.asked(r)?,
            None => Asked { seq: job.request, text: String::new(), files: vec![], about: vec![] },
        };
        Ok(Some(Started { run, by, job, asked }))
    }

    /// Agent `agent` could do no more for now, for `why`: what's for it waits.
    pub(crate) fn refused(&self, agent: AgentId, why: Refusal) -> Result<()> {
        let mut inner = self.inner();
        let facts = inner.refused(agent, why, self.now());
        self.commit_all(&mut inner, facts, self.now())
    }

    /// What `agent`'s program says of itself now. What it doesn't say of its own defaults stays as
    /// a run last showed it.
    pub(crate) fn agent_seen(&self, agent: AgentId, mut seen: Seen) -> Result<()> {
        let mut inner = self.inner();
        let known = &inner.model.accounts.get(agent).agent.seen;
        seen.model = seen.model.or_else(|| known.model.clone());
        seen.effort = seen.effort.or_else(|| known.effort.clone());
        if *known != seen {
            self.commit(&mut inner, Actor::Pico, Kind::AgentSeen { agent, seen }, self.now())?;
        }
        Ok(())
    }

    /// `agent` runs on `model`, thinking as hard as `effort`, with nothing chosen.
    pub(crate) fn default_seen(&self, agent: AgentId, model: Option<&str>, effort: Option<&str>) -> Result<()> {
        let seen = {
            let known = self.inner().model.accounts.get(agent).agent.seen.clone();
            let (model, effort) = (model.map(Into::into), effort.map(Into::into));
            Seen { model: model.or(known.model), effort: effort.or(known.effort), ..known }
        };
        self.agent_seen(agent, seen)
    }

    /// The lead ran on `request`: with what, for how long, and what that used.
    pub(crate) fn lead_ran(&self, request: u64, by: By, ms: u64, used: Vec<Used>) -> Result<()> {
        self.commit(&mut self.inner(), Actor::Pico, Kind::LeadRan { request, by, ms, used }, self.now()).map(drop)
    }

    /// Ask the agents' programs whose accounts they're signed in to, and what's left of their
    /// plans, soon.
    pub fn look(&self) {
        self.looks.send_modify(|n| *n += 1);
    }

    /// Each time that's asked for.
    pub(crate) fn looks(&self) -> watch::Receiver<u64> {
        self.looks.subscribe()
    }

    /// Where `agent`'s plan stands now.
    pub(crate) fn usage_seen(&self, agent: AgentId, mut windows: Vec<Window>) -> Result<()> {
        let now = self.now();
        for w in windows.iter_mut().filter(|w| w.resets_at.is_some_and(|at| at <= now)) {
            (w.used, w.resets_at) = (0, None);
        }
        windows.sort_by_key(|w| w.minutes);
        let mut inner = self.inner();
        let known = &inner.model.accounts.get(agent).agent.windows;
        if !windows.is_empty() && !same(known, &windows) {
            self.commit(&mut inner, Actor::Pico, Kind::UsageSeen { agent, windows }, now)?;
        }
        Ok(())
    }

    /// Which agent does what, from here on.
    pub fn set_agents(&self, settings: AgentSettings) -> Result<(), Refused> {
        if let Some(problem) = settings.problem() {
            return Err(Refused::Invalid(problem));
        }
        self.commit(&mut self.inner(), Actor::You, Kind::AgentsSet { settings }, self.now())?;
        Ok(())
    }

    /// Go on with what waits for `agent`'s usage, whatever is known of it.
    pub fn resume(&self, agent: AgentId) -> Result<Agent> {
        let mut inner = self.inner();
        if inner.model.accounts.get(agent).agent.out.is_some() {
            self.commit(&mut inner, Actor::You, Kind::UsageBack { agent }, self.now())?;
        }
        Ok(inner.model.accounts.get(agent).agent.clone())
    }

    /// Sign in to `agent` again: its own sign-in opens, for you to finish.
    pub fn sign_in(&self, agent: AgentId) -> Result<Agent> {
        let mut inner = self.inner();
        if !inner.model.accounts.get(agent).agent.signing_in {
            self.commit(&mut inner, Actor::You, Kind::SignInAsked { agent }, self.now())?;
        }
        Ok(inner.model.accounts.get(agent).agent.clone())
    }

    /// Whether each agent there can be was asked for its account, ever.
    pub(crate) fn knows_agents(&self) -> bool {
        self.inner().model.accounts.all().all(|a| a.seen.login != Login::Unknown)
    }

    /// The agents to sign in to.
    pub(crate) fn signing_in(&self) -> Vec<AgentId> {
        self.inner().model.accounts.all().filter(|a| a.signing_in).map(|a| a.id).collect()
    }

    /// Signing in to `agent` is over: why it didn't work, or none.
    pub(crate) fn sign_in_ended(&self, agent: AgentId, problem: Option<Problem>) -> Result<()> {
        let mut inner = self.inner();
        if inner.model.accounts.get(agent).agent.signing_in {
            self.commit(&mut inner, Actor::Pico, Kind::SignInEnded { agent, problem }, self.now())?;
        }
        Ok(())
    }

    /// Have the task at `key` go on with what's kept for critical work.
    pub fn run_now(&self, key: &Key) -> Result<Task, Refused> {
        let mut inner = self.inner();
        let Key::Task(task) = *key else { return Err(Refused::NotFound(key.clone())) };
        let job = inner.model.work.job(task).ok_or_else(|| Refused::NotFound(key.clone()))?;
        if job.task.state.is_over() {
            return Err(Refused::Over(key.clone()));
        }
        self.commit(&mut inner, Actor::You, Kind::TaskNow { task }, self.now())?;
        inner.model.work.job(task).map(|j| j.task.clone()).ok_or_else(|| Refused::NotFound(key.clone()))
    }

    /// You spent time on something, a client saw: a card, a task, or something you said.
    pub fn attend(&self, spent: Attended) -> Result<(), Refused> {
        let Attended { on, how, ms } = spent;
        let mut inner = self.inner();
        let model = &inner.model;
        let known = match &on {
            Key::Card(seq) => model.spend.knows(*seq),
            Key::Task(seq) => model.work.job(*seq).is_some(),
            Key::Message(_) => model.message(&on).is_some(),
            Key::Run(_) | Key::Agent(_) | Key::Entity(_) => false,
        };
        if !known {
            return Err(Refused::NotFound(on));
        }
        let ms = ms.min(MAX_LOOK_MS);
        if ms > 0 {
            self.commit(&mut inner, Actor::You, Kind::Attended { on, how, ms }, self.now())?;
        }
        Ok(())
    }

    /// Where usage and time went over the last `days` (at most [`MAX_DAYS`]).
    pub fn spending(&self, days: u32) -> Spending {
        let inner = self.inner();
        let model = &inner.model;
        let name_of = |project: &_| match &model.entity(project)?.body {
            EntityBody::Project { name, .. } => Some(Arc::clone(name)),
            _ => None,
        };
        model.spend.report(days.min(MAX_DAYS), self.now(), &model.work, name_of)
    }
}

/// Whether two reports of a plan's windows say the same.
fn same(a: &[Window], b: &[Window]) -> bool {
    let close = |a: Option<i64>, b: Option<i64>| match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() < SAME_TIME_MS,
        (a, b) => a == b,
    };
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| (a.minutes, a.used) == (b.minutes, b.used) && close(a.resets_at, b.resets_at))
}
