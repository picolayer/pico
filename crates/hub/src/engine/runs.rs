//! The runs: each an agent on one task, side by side, from its start to what it left.

use super::agent::{Wrong, end, exited, problem, structured};
use super::{Engine, Places, Stopping, stopped, unpack};
use crate::backends;
use crate::brief;
use crate::doing::Started;
use crate::events::{By, RunEnd};
use crate::hub::{Hub, blocking};
use crate::outcome::Ended;
use crate::permission::{Own, Verdict, verdict};
use crate::report::{Report, schema_of};
use crate::words::slug;
use crate::work::Permission;
use crate::worktree::{Git, Progress};
use anyhow::{Context as _, Result};
use pico_agents::{Event, Events, PermissionRequest, StartOptions};
use pico_protocol::ProblemCode;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;

/// The most runs going at once.
const MAX_RUNS: usize = 6;
/// An agent's last words are worth reading past this many characters: findings, an explanation.
const WRITEUP: usize = 280;

impl Engine {
    /// Keep every task that can go on going, each run on its own.
    pub(super) async fn runs(self: &Arc<Self>, mut stopping: watch::Receiver<bool>) {
        let mut news = self.hub.news();
        let mut going = JoinSet::new();
        loop {
            news.borrow_and_update();
            match blocking(&self.hub, |hub| hub.start_run(MAX_RUNS)).await.flatten() {
                Ok(Some(started)) => {
                    going.spawn(Arc::clone(self).carry_out(started, stopping.clone()));
                    continue;
                }
                Ok(None) => {}
                Err(e) => {
                    tracing::error!("couldn't start a run: {e:#}");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
            tokio::select! {
                () = stopped(&mut stopping) => break,
                changed = news.changed() => if changed.is_err() { break },
                Some(_) = going.join_next() => {}
            }
        }
        while going.join_next().await.is_some() {}
    }

    /// One run, from its start to what it left.
    async fn carry_out(self: Arc<Self>, started: Started, stopping: watch::Receiver<bool>) {
        let run = started.run;
        // Of its own, so that a bug in it ends this run, not the task's chances.
        let work = tokio::spawn({
            let engine = Arc::clone(&self);
            async move { engine.work(started, stopping).await }
        });
        let ended = match work.await {
            Ok(Ok(ended)) => ended,
            Ok(Err(Stopping)) => return,
            Err(e) => RunEnd::Failed { why: problem(ProblemCode::Internal, &e.to_string()) }.into(),
        };
        self.keep(move |hub| hub.end_run(run, ended.clone())).await;
    }

    async fn work(&self, started: Started, mut stopping: watch::Receiver<bool>) -> Result<Ended, Stopping> {
        let (run, by) = (started.run, started.by.clone());
        let failed = |why| Ok(RunEnd::Failed { why }.into());
        let (places, env) = (self.places.clone(), self.env.clone());
        let ready = blocking(&self.hub, move |hub| ready(hub, &started, &places, env)).await.flatten();
        let (opts, own) = match ready {
            Ok(r) => r,
            Err(e) => return failed(problem(ProblemCode::Internal, &format!("{e:#}"))),
        };
        // From before it starts: an answer or a stop can't come between.
        let mut news = self.hub.news();
        let (session, mut events) = match self.start(&by, opts).await {
            Ok(s) => s,
            Err(why) => return failed(why),
        };
        let ended = self.follow(run, &by, &own, &mut events, &mut news, &mut stopping).await;
        let unfinished = end(session, events).await;
        let mut ended = ended?;
        if ended.used.is_empty() {
            ended.used = unfinished.as_ref().map(backends::used).unwrap_or_default();
        }
        if let Some(w) = own.worktree {
            let git = Git { env: self.env.clone() };
            let looked = blocking(&self.hub, move |_| {
                let progress = git.progress(&w);
                if progress == Some(Progress::default()) {
                    git.tidy(&w);
                }
                progress
            });
            ended.progress = looked.await.ok().flatten();
        }
        Ok(ended)
    }

    /// Follow run `run` to its end, asking you what only you can allow.
    async fn follow(
        &self,
        run: u64,
        by: &By,
        own: &Own,
        events: &mut Events,
        news: &mut watch::Receiver<u64>,
        stopping: &mut watch::Receiver<bool>,
    ) -> Result<Ended, Stopping> {
        let mut asked: HashMap<String, PermissionRequest> = HashMap::new();
        let mut last_words: Option<String> = None;
        let failed = |why| Ok(RunEnd::Failed { why }.into());
        loop {
            let event = tokio::select! {
                () = stopped(stopping) => return Err(Stopping),
                event = events.recv() => event,
                changed = news.changed() => {
                    if changed.is_err() {
                        return Err(Stopping);
                    }
                    let asks: Vec<String> = asked.keys().cloned().collect();
                    let Ok(heard) = blocking(&self.hub, move |hub| hub.news_for(run, &asks)).await else { continue };
                    if heard.stopped {
                        return Ok(RunEnd::Stopped.into());
                    }
                    for (ask, answer) in heard.answers {
                        let Some(request) = asked.remove(&ask) else { continue };
                        // Gone meanwhile: its end is the next event.
                        let _ = match answer {
                            Permission::Allowed => request.allow(),
                            Permission::Denied => request.deny(
                                "The user didn't allow this. Find another way without it, or report what it stops.",
                            ),
                        };
                    }
                    continue;
                }
            };
            match event {
                Some(Event::Permission(request)) => {
                    let (ask, tool, input, own) =
                        (request.id.clone(), request.tool.clone(), request.input.clone(), own.clone());
                    let said = blocking(&self.hub, move |hub| {
                        let v = verdict(&tool, &input, &own, &hub.allowed(run));
                        if let Verdict::Ask(question) = &v {
                            hub.ask(run, &ask, question)?;
                        }
                        anyhow::Ok(v)
                    });
                    let _ = match said.await.flatten() {
                        Ok(Verdict::Allow) => request.allow(),
                        Ok(Verdict::Deny(why)) => request.deny(why),
                        Ok(Verdict::Ask(_)) => {
                            asked.insert(request.id.clone(), request);
                            Ok(())
                        }
                        Err(e) => request.deny(format!("The user couldn't be asked: {e:#}")),
                    };
                }
                Some(Event::Text(text)) => last_words = Some(text),
                Some(Event::TurnEnded(outcome)) => {
                    let used = outcome.usage.as_ref().map(backends::used).unwrap_or_default();
                    let ended = match structured::<Report>(outcome) {
                        Ok(report) => {
                            let report = Box::new(report);
                            let writeup = last_words.filter(|t| t.chars().count() >= WRITEUP);
                            Ended { writeup, ..RunEnd::Reported { report }.into() }
                        }
                        Err(Wrong::Refused(why)) => Ended { refused: Some(why), ..RunEnd::Paused.into() },
                        Err(Wrong::Failed(why)) => RunEnd::Failed { why }.into(),
                    };
                    return Ok(Ended { used, ..ended });
                }
                Some(Event::Exited { stderr_tail, unfinished, .. }) => {
                    events.close();
                    let used = unfinished.as_ref().map(backends::used).unwrap_or_default();
                    return Ok(Ended { used, ..RunEnd::Failed { why: exited(by.agent, &stderr_tail) }.into() });
                }
                Some(event) => self.learn(by, event).await,
                None => return failed(exited(by.agent, "")),
            }
        }
    }
}

/// Everything a run needs in place, and what starts its agent.
fn ready(hub: &Hub, started: &Started, places: &Places, env: Vec<(String, String)>) -> Result<(StartOptions, Own)> {
    let job = &started.job;
    let name = format!("{}-{}", job.task.key, slug(&job.task.title));
    let folder = places.work.join("tasks").join(&name);
    std::fs::create_dir_all(&folder).with_context(|| format!("making {}", folder.display()))?;
    let git = Git { env: env.clone() };
    let worktree = match (&job.worktree, &job.repo) {
        (Some(w), _) => {
            git.restore(w).map_err(anyhow::Error::msg).context("putting its worktree back")?;
            Some(w.clone())
        }
        (None, Some(repo)) => {
            let made = git.make(&places.work.join("worktrees"), repo, &name).map_err(anyhow::Error::msg);
            let made = made.with_context(|| format!("making a worktree of {}", repo.display()))?;
            let made = made.with_context(|| format!("{} has nothing committed yet", repo.display()))?;
            hub.place(job.task.seq, made.clone())?;
            Some(made)
        }
        (None, None) => None,
    };
    let files = unpack(hub, &started.asked, &places.work)?;
    let mut prompt = brief::prompt(job, &started.asked.text, &files);
    prompt.push_str(&format!(
        "\nAnything you make for the user that isn't part of the repo goes in {}.\n",
        folder.display()
    ));

    let hooks = worktree.as_ref().is_some_and(|w| git.has_hooks(&w.path));
    let own = Own { folder: folder.clone(), worktree, hooks, private: places.data.clone() };
    let mut o = StartOptions::new(own.worktree.as_ref().map_or(&folder, |w| &w.dir), prompt);
    o.output_schema = Some(schema_of::<Report>());
    o.ephemeral = true;
    o.add_dirs = vec![folder];
    o.read_dirs = vec![places.work.join("asked").join(started.asked.name())];
    o.allowed_commands = own.commands().iter().map(ToString::to_string).collect();
    o.private = vec![own.private.clone()];
    o.untouched = own.untouched().map(Path::to_path_buf).into_iter().collect();
    o.env = env;
    let mut rules = brief::RULES.to_string();
    if let Some(w) = &own.worktree {
        rules = format!("{rules}\n\n{}", brief::IN_A_WORKTREE);
        o.read_dirs.extend(git.common_dir(&w.path));
    }
    o.append_system_prompt = Some(rules);
    Ok((o, own))
}
