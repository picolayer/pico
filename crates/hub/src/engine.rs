//! What does the work: the lead, taking what you said one at a time, and the runs, side by side,
//! each an agent on one task. What there is to do is read from the hub, looked at again whenever
//! the log moves, and how it went is kept there; nothing here has to outlive a restart.

mod accounts;

use crate::agents::Refusal;
use crate::backends::{self, Backends, Programs};
use crate::brief;
use crate::doing::{Asked, BadStep, Started};
use crate::events::{By, RunEnd};
use crate::hub::{Hub, blocking};
use crate::lead::{self, Step};
use crate::login;
use crate::outcome::Ended;
use crate::permission::{Own, Verdict, verdict};
use crate::projects::{self, Project};
use crate::report::{Report, schema_of};
use crate::store::Kept;
use crate::words::slug;
use crate::work::Permission;
use crate::worktree::{Git, Progress};
use anyhow::{Context as _, Result};
use pico_agents::{AgentError, Event, Events, PermissionRequest, Session, StartOptions, TurnOutcome, TurnUsage};
use pico_protocol::{AgentId, Problem, ProblemCode};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tokio::task::JoinSet;

/// The most runs going at once.
const MAX_RUNS: usize = 6;
/// How long the lead may take over one thing you said.
const STEP_TIME: Duration = Duration::from_secs(180);
/// How long a stopped agent has to be gone (it's killed after 3 s).
const GONE: Duration = Duration::from_secs(5);
/// How many of the newest tasks the lead is told of, besides those not over.
const TOLD_JOBS: usize = 30;
/// An agent's last words are worth reading past this many characters: findings, an explanation.
const WRITEUP: usize = 280;

/// Where the engine works.
#[derive(Clone, Debug)]
pub struct Places {
    /// Worktrees, tasks' own folders and copies of attached files go in here.
    pub work: PathBuf,
    /// The hub's own folder, which no agent may read.
    pub data: PathBuf,
    /// Where the lead may look.
    pub home: Option<PathBuf>,
    /// Where your projects are.
    pub code: Vec<PathBuf>,
}

impl Places {
    /// The usual ones, for a hub keeping its files in `data` and working in `work`.
    pub fn usual(data: PathBuf, work: PathBuf) -> Places {
        let home = dirs::home_dir();
        let code = home.as_deref().map(projects::usual_code_dirs).unwrap_or_default();
        Places { work, data, home, code }
    }
}

/// The lead and the runs, for one hub.
pub struct Engine {
    hub: Arc<Hub>,
    agents: Backends,
    places: Places,
    /// What agents (and git) get in their environment: your login shell's `PATH`.
    env: Vec<(String, String)>,
}

/// The hub is stopping: what's under way is left, to go on when it's back.
struct Stopping;

/// Why an agent's turn came to nothing.
enum Wrong {
    /// Its agent could do no more for now.
    Refused(Refusal),
    /// Something else, for you to know of.
    Failed(Problem),
}

impl Engine {
    pub fn new(hub: Arc<Hub>, agents: Backends, places: Places) -> Engine {
        Engine { hub, agents, places, env: vec![] }
    }

    /// With the agents on this Mac. Asks your login shell for its `PATH`: blocking, for up to 5 s.
    pub fn with(hub: Arc<Hub>, programs: &Programs, places: Places) -> Engine {
        let env = login::login_env();
        Engine { agents: programs.backends(&env), env, ..Engine::new(hub, Backends::new(), places) }
    }

    /// Do what there is to do, until `stopping`; back once every agent is gone.
    pub async fn run(self, mut stopping: watch::Receiver<bool>) {
        let engine = Arc::new(self);
        engine.keep(|hub| hub.cut_off_runs()).await;
        // So was signing in: its program went with the hub.
        engine.keep(|hub| hub.signing_in().into_iter().try_for_each(|a| hub.sign_in_ended(a, None))).await;
        // Who does something depends on which agents there are: found out before anything starts,
        // when it was never known.
        let known = blocking(&engine.hub, Hub::knows_agents).await.unwrap_or(false);
        if !known {
            tokio::select! {
                () = stopped(&mut stopping) => return,
                () = engine.look() => {}
            }
        }
        tokio::join!(engine.lead(stopping.clone()), engine.runs(stopping.clone()), engine.accounts(stopping, known));
    }

    /// Take what you said, one at a time, the oldest first.
    async fn lead(&self, mut stopping: watch::Receiver<bool>) {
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

    /// Keep every task that can go on going, each run on its own.
    async fn runs(self: &Arc<Self>, mut stopping: watch::Receiver<bool>) {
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

    /// Start what `by` says.
    async fn start(&self, by: &By, mut opts: StartOptions) -> Result<(Box<dyn Session>, Events), Problem> {
        opts.model = by.model.as_deref().map(Into::into);
        opts.effort = by.effort.as_deref().map(Into::into);
        let Some(agent) = self.agents.get(&by.agent) else { return Err(missing(by.agent)) };
        agent.start(opts).await.map_err(|e| not_started(by.agent, &e))
    }

    /// Have the hub keep something that can't be lost, trying again while it can't be (a full disk).
    async fn keep(&self, f: impl Fn(&Hub) -> Result<()> + Clone + Send + 'static) {
        for wait in [1, 5, 30, 0] {
            match blocking(&self.hub, f.clone()).await.flatten() {
                Ok(()) => return,
                Err(e) => tracing::error!("couldn't keep how it went: {e:#}"),
            }
            tokio::time::sleep(Duration::from_secs(wait)).await;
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

/// Copies of what you attached to `asked`, under their own names, for agents to read: their paths.
fn unpack(hub: &Hub, asked: &Asked, work: &Path) -> Result<Vec<String>> {
    let folder = work.join("asked").join(asked.name());
    std::fs::create_dir_all(&folder).with_context(|| format!("making {}", folder.display()))?;
    let mut paths: Vec<String> = vec![];
    for (i, file) in asked.files.iter().enumerate() {
        let taken = asked.files[..i].iter().any(|f| f.name.eq_ignore_ascii_case(&file.name));
        let name = if taken { format!("{}-{}", i + 1, file.name) } else { file.name.to_string() };
        let to = folder.join(name);
        paths.push(to.display().to_string());
        if to.metadata().is_ok_and(|m| m.len() == file.bytes) {
            continue;
        }
        let copied = match hub.file(&file.hash)? {
            Some(Kept::File(mut from, _)) => {
                std::fs::File::create(&to).and_then(|mut f| std::io::copy(&mut from, &mut f))
            }
            Some(Kept::Bytes(b)) => std::fs::write(&to, &b).map(|()| b.len() as u64),
            None => anyhow::bail!("{} isn't kept any more", file.name),
        };
        copied.with_context(|| format!("copying {}", file.name))?;
    }
    Ok(paths)
}

/// The hub is stopping.
async fn stopped(stopping: &mut watch::Receiver<bool>) {
    // Its sender gone is as good.
    let _ = stopping.wait_for(|s| *s).await;
}

/// End an agent, and be back once it and all it started are gone (one that went by itself has
/// its `events` closed already): what a turn that never ended had used.
async fn end(session: Box<dyn Session>, mut events: Events) -> Option<TurnUsage> {
    session.stop().await;
    let gone = async {
        loop {
            match events.recv().await {
                Some(Event::Exited { unfinished, .. }) => return unfinished,
                Some(_) => {}
                None => return None,
            }
        }
    };
    let gone = tokio::time::timeout(GONE, gone).await;
    gone.unwrap_or_else(|_| {
        tracing::warn!("an agent didn't go when stopped");
        None
    })
}

/// What an agent's turn was to end with, or why it didn't.
fn structured<T: serde::de::DeserializeOwned>(outcome: TurnOutcome) -> Result<T, Wrong> {
    if let Some(trouble) = &outcome.trouble {
        return Err(Wrong::Refused(backends::refusal(trouble)));
    }
    let said = outcome.result.unwrap_or_default();
    let why = match outcome.structured {
        Some(json) => match serde_json::from_value(json) {
            Ok(answer) => return Ok(answer),
            Err(e) => format!("Its answer wasn't in the form asked for: {e}"),
        },
        None if outcome.is_error && !said.trim().is_empty() => said.trim().to_string(),
        None => "It ended without an answer".into(),
    };
    Err(Wrong::Failed(problem(ProblemCode::AgentFailed, &why)))
}

fn missing(agent: AgentId) -> Problem {
    problem(ProblemCode::NoAgent, &format!("{} isn't installed on this Mac, or Pico can't find it", agent.name()))
}

fn not_started(agent: AgentId, e: &AgentError) -> Problem {
    match e {
        e if e.is_missing() => missing(agent),
        AgentError::Spawn { program, source } => {
            problem(ProblemCode::NoAgent, &format!("{program} couldn't start: {source}"))
        }
        e => problem(ProblemCode::AgentFailed, &e.to_string()),
    }
}

/// An agent that went before it was done, `stderr` its last words.
fn exited(agent: AgentId, stderr: &str) -> Problem {
    let stopped = format!("{} stopped before it was done", agent.name());
    problem(
        ProblemCode::AgentFailed,
        &match stderr.trim() {
            "" => stopped,
            said => format!("{stopped}: {said}"),
        },
    )
}

fn problem(code: ProblemCode, message: &str) -> Problem {
    Problem { code, message: message.into() }
}
