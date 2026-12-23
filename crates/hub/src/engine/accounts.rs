//! The accounts the agents run on: asked for when that's wanted, learned from what runs say as they
//! go, and signed in to again when you ask.

use super::agent::{missing, problem};
use super::{Engine, stopped};
use crate::backends;
use crate::events::By;
use crate::hub::{Hub, blocking};
use pico_agents::Event;
use pico_protocol::{AgentId, Login, ProblemCode, Seen};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;

/// How long signing in may take: it's done in a browser, by you.
const SIGN_IN_TIME: Duration = Duration::from_secs(600);

impl Engine {
    /// Keep what's known of the agents' accounts: asked now when it's of `old`, and whenever a
    /// client wants to know; and sign in to those you ask to.
    pub(super) async fn accounts(self: &Arc<Self>, mut stopping: watch::Receiver<bool>, old: bool) {
        let (mut news, mut looks) = (self.hub.news(), self.hub.looks());
        if old {
            looks.mark_changed();
        }
        let mut signing_in: JoinSet<AgentId> = JoinSet::new();
        let mut going = BTreeSet::new();
        loop {
            news.borrow_and_update();
            for agent in blocking(&self.hub, Hub::signing_in).await.unwrap_or_default() {
                if going.insert(agent) {
                    let engine = Arc::clone(self);
                    signing_in.spawn(async move {
                        engine.sign_in(agent).await;
                        agent
                    });
                }
            }
            tokio::select! {
                () = stopped(&mut stopping) => return,
                changed = news.changed() => if changed.is_err() { return },
                changed = looks.changed() => {
                    if changed.is_err() {
                        return;
                    }
                    self.look().await;
                }
                Some(Ok(agent)) = signing_in.join_next() => {
                    going.remove(&agent);
                }
            }
        }
    }

    /// Ask each agent's program whose account it's signed in to, and what's left of its plan.
    pub(super) async fn look(&self) {
        futures::future::join_all(AgentId::ALL.map(|agent| self.look_at(agent))).await;
    }

    async fn look_at(&self, agent: AgentId) {
        let seen = match self.agents.get(&agent) {
            Some(backend) => backends::seen(backend.account(&self.env).await),
            None => Some((Seen { login: Login::Missing, ..Seen::default() }, vec![])),
        };
        let Some((seen, windows)) = seen else { return };
        self.keep(move |hub| {
            hub.agent_seen(agent, seen.clone())?;
            hub.usage_seen(agent, windows.clone())
        })
        .await;
    }

    /// Sign in to `agent`, in its program's own way.
    async fn sign_in(&self, agent: AgentId) {
        let problem = match self.agents.get(&agent) {
            None => Some(missing(agent)),
            Some(backend) => match tokio::time::timeout(SIGN_IN_TIME, backend.sign_in(&self.env)).await {
                Ok(Ok(())) => None,
                Ok(Err(e)) if e.is_missing() => Some(missing(agent)),
                Ok(Err(e)) => Some(problem(ProblemCode::AgentFailed, &e.to_string())),
                Err(_) => Some(problem(ProblemCode::AgentFailed, "It wasn't finished in 10 minutes")),
            },
        };
        self.look_at(agent).await;
        self.keep(move |hub| hub.sign_in_ended(agent, problem.clone())).await;
    }

    /// What an agent under way says of itself, not of its work: kept.
    pub(super) async fn learn(&self, by: &By, event: Event) {
        let agent = by.agent;
        let kept = match event {
            Event::Windows(w) => blocking(&self.hub, move |hub| hub.usage_seen(agent, backends::windows(&w))).await,
            // With nothing chosen, what it runs on is its own default.
            Event::Started { model, effort, .. } if by.model.is_none() => {
                let effort = effort.filter(|_| by.effort.is_none());
                blocking(&self.hub, move |hub| hub.default_seen(agent, model.as_deref(), effort.as_deref())).await
            }
            Event::Drift(d) => {
                tracing::warn!(?d, "{agent} spoke a newer protocol");
                return;
            }
            _ => return,
        };
        if let Err(e) = kept.flatten() {
            tracing::error!("couldn't keep what {agent} said of itself: {e:#}");
        }
    }
}
