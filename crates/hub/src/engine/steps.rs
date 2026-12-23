//! The lead's steps: what you said, taken one at a time, and what becomes of it.

use super::agent::{Wrong, end, exited, problem, structured};
use super::{Engine, Stopping, stopped, unpack};
use crate::backends;
use crate::doing::{Asked, BadStep};
use crate::events::By;
use crate::hub::{Hub, blocking};
use crate::lead::{self, Step};
use crate::projects::{self, Project};
use anyhow::Context as _;
use pico_agents::Event;
use pico_protocol::{Problem, ProblemCode};
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// How long the lead may take over one thing you said.
const STEP_TIME: Duration = Duration::from_secs(180);
/// How many of the newest tasks the lead is told of, besides those not over.
const TOLD_JOBS: usize = 30;

impl Engine {
    /// Take what you said, one at a time, the oldest first.
    pub(super) async fn lead(&self, mut stopping: watch::Receiver<bool>) {
        let mut news = self.hub.news();
        loop {
            news.borrow_and_update();
            match blocking(&self.hub, Hub::next_asked).await.flatten() {
                Ok(Some((asked, by))) => {
                    if self.take(&asked, &by, &mut stopping).await.is_err() {
                        return;
                    }
                }
                Ok(None) => tokio::select! {
                    () = stopped(&mut stopping) => return,
                    changed = news.changed() => if changed.is_err() { return },
                },
                Err(e) => {
                    tracing::error!("couldn't read what was said: {e:#}");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
    }

    /// Decide what becomes of `asked`, and have the hub carry it out.
    async fn take(&self, asked: &Asked, by: &By, stopping: &mut watch::Receiver<bool>) -> Result<(), Stopping> {
        let mut wrong: Option<String> = None;
        // Once more when what it decided can't be done, told why.
        for _ in 0..2 {
            let (step, known) = match self.step(asked, by, wrong.as_deref(), stopping).await? {
                Ok(s) => s,
                Err(Wrong::Failed(why)) => return self.fail(asked.seq, why).await,
                // It still waits, for an agent that can.
                Err(Wrong::Refused(why)) => {
                    let agent = by.agent;
                    self.keep(move |hub| hub.refused(agent, why)).await;
                    return Ok(());
                }
            };
            let request = asked.seq;
            let handled = blocking(&self.hub, move |hub| hub.handled(request, step, &known)).await;
            match handled.map_err(BadStep::Store).flatten() {
                Ok(()) => return Ok(()),
                Err(BadStep::Invalid(why)) => {
                    tracing::warn!("a step that can't be done: {why}");
                    wrong = Some(why);
                }
                Err(BadStep::Store(e)) => {
                    return self.fail(request, problem(ProblemCode::Store, &format!("{e:#}"))).await;
                }
            }
        }
        let why = wrong.unwrap_or_default();
        self.fail(asked.seq, problem(ProblemCode::AgentFailed, &format!("It couldn't be made sense of: {why}"))).await
    }

    async fn fail(&self, request: u64, why: Problem) -> Result<(), Stopping> {
        self.keep(move |hub| hub.not_handled(request, why.clone())).await;
        Ok(())
    }

    /// One step of the lead's: what it decided, and the projects it was told of. `wrong` is what
    /// couldn't be done of its last try.
    async fn step(
        &self,
        asked: &Asked,
        by: &By,
        wrong: Option<&str>,
        stopping: &mut watch::Receiver<bool>,
    ) -> Result<Result<(Step, Vec<Project>), Wrong>, Stopping> {
        let (places, env, told) = (self.places.clone(), self.env.clone(), asked.clone());
        let wrong = wrong.map(str::to_string);
        let ready = blocking(&self.hub, move |hub| {
            let cwd = places.work.join("lead");
            std::fs::create_dir_all(&cwd).with_context(|| format!("making {}", cwd.display()))?;
            let files = unpack(hub, &told, &places.work)?;
            let known = projects::discover(&places.code);
            let mut prompt = lead::prompt(&told, &hub.jobs(TOLD_JOBS), &known, &files);
            if let Some(wrong) = wrong {
                prompt
                    .push_str(&format!("\nYour last answer to this couldn't be carried out: {wrong}. Answer again.\n"));
            }
            anyhow::Ok((lead::options(&cwd, places.home.as_deref(), &places.data, &env, prompt), known))
        });
        let failed = |why| Ok(Err(Wrong::Failed(why)));
        let (opts, known) = match ready.await.flatten() {
            Ok(r) => r,
            Err(e) => return failed(problem(ProblemCode::Internal, &format!("{e:#}"))),
        };
        let since = Instant::now();
        let (session, mut events) = match self.start(by, opts).await {
            Ok(s) => s,
            Err(why) => return failed(why),
        };
        let turn = async {
            loop {
                match events.recv().await {
                    Some(Event::TurnEnded(o)) => return Ok(o),
                    Some(Event::Permission(p)) => {
                        let _ = p.deny("You can only look: use Read, Glob and Grep, in the user's home folder.");
                    }
                    Some(Event::Exited { stderr_tail, .. }) => {
                        events.close();
                        return Err(exited(by.agent, &stderr_tail));
                    }
                    Some(event) => self.learn(by, event).await,
                    None => return Err(exited(by.agent, "")),
                }
            }
        };
        let turn = tokio::select! {
            () = stopped(stopping) => None,
            t = tokio::time::timeout(STEP_TIME, turn) => Some(t),
        };
        let unfinished = end(session, events).await;
        let finished = match &turn {
            Some(Ok(Ok(o))) => o.usage.as_ref(),
            _ => unfinished.as_ref(),
        };
        let (request, by) = (asked.seq, by.clone());
        let used = finished.map(backends::used).unwrap_or_default();
        let ms = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.keep(move |hub| hub.lead_ran(request, by.clone(), ms, used.clone())).await;
        match turn {
            None => Err(Stopping),
            Some(Err(_)) => failed(problem(ProblemCode::AgentFailed, "It took longer than 3 minutes")),
            Some(Ok(Err(why))) => failed(why),
            Some(Ok(Ok(o))) => Ok(structured::<Step>(o).map(|step| (step, known))),
        }
    }
}
