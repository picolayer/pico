//! What the hub keeps of what Pico does: what became of each thing you said, the tasks it started,
//! their runs, and the cards they leave. What does the work ([`Engine`](crate::Engine)) asks for
//! what's next and says how it went; every fact is checked and kept here, under the hub's one
//! lock, those that belong together all at once. So whatever stops, and whenever, what's in the
//! log is enough to carry on.

use crate::events::{Actor, Does, Kind, RunEnd};
use crate::hub::{Hub, Inner, Refused};
use crate::lead::Step;
use crate::outcome::{self, Ended};
use crate::permission::Question;
use crate::projects::{self, Project};
use crate::words::line;
use crate::work::{Job, Permission};
use crate::worktree::Worktree;
use anyhow::Result;
use pico_protocol::check::{MAX_NAME, MAX_TITLE};
use pico_protocol::{
    Answer, Attachment, Block, CardContent, CardKind, CardState, Entity, EntityBody, EntityKey, Handling, Key, Problem,
    ProblemCode, Request, Task, TaskState, Text,
};
use std::collections::BTreeSet;
use std::sync::Arc;
use tokio::sync::watch;

/// The most work one thing you said starts.
const MAX_STARTS: usize = 8;

/// Why a lead's step couldn't be carried out.
#[derive(Debug, thiserror::Error)]
pub enum BadStep {
    /// It named something that isn't there, or did nothing: what's wrong with it, for the lead.
    #[error("{0}")]
    Invalid(String),
    #[error("couldn't keep it: {0:#}")]
    Store(#[from] anyhow::Error),
}

/// Something you said, whole.
#[derive(Clone, Debug)]
pub struct Asked {
    pub seq: u64,
    pub text: String,
    pub files: Vec<Attachment>,
    /// The people and things you mentioned, by name.
    pub about: Vec<String>,
}

impl Asked {
    /// What the folder with copies of its files is called.
    pub fn name(&self) -> String {
        Key::Message(self.seq).to_string()
    }
}

/// A run just started: which, and all its task holds.
#[derive(Clone, Debug)]
pub struct Started {
    pub run: u64,
    pub job: Job,
    /// What you said that started the task.
    pub asked: Asked,
}

/// What a run going needs to hear.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct News {
    /// Its task was stopped.
    pub stopped: bool,
    /// Your answers to what it asked.
    pub answers: Vec<(String, Permission)>,
}

impl Inner {
    /// What your `answer` to card `card` does, if it's some work's card.
    pub(crate) fn follows(&self, card: u64, answer: &Answer) -> Vec<Kind> {
        let Some(asks) = self.model.cards.asks(card) else { return vec![] };
        let task = asks.task;
        let does = match answer {
            Answer::Chose { option } => asks.options.get(option),
            Answer::Done | Answer::Threat => None,
        };
        let answered = |allow: bool, whole_task: bool| {
            asks.permission.as_ref().map(|w| Kind::PermissionAnswered {
                run: w.run,
                ask: w.ask.clone(),
                allow,
                kind: if whole_task { w.kind.clone() } else { None },
            })
        };
        let over = self.model.work.job(task).is_none_or(|j| j.task.state.is_over());
        let stop = (!over).then_some(Kind::TaskStopped { task });
        let choice = self.model.cards.get(card).is_some_and(|c| c.content.kind == CardKind::Choice);
        match does {
            Some(Does::Tell { text }) => vec![Kind::TaskTold { task, text: Arc::clone(text) }],
            Some(Does::Stop) => stop.into_iter().collect(),
            Some(Does::Allow) => answered(true, false).into_iter().collect(),
            Some(Does::AllowKind) => answered(true, true).into_iter().collect(),
            Some(Does::Deny) => answered(false, false).into_iter().collect(),
            // Someone tried to steer it: it goes no further.
            None if *answer == Answer::Threat => stop.into_iter().collect(),
            // Put away without a choice: a permission isn't given, and work waiting on you stops.
            None if asks.permission.is_some() => answered(false, false).into_iter().collect(),
            None if choice => stop.into_iter().collect(),
            None => vec![],
        }
    }

    /// Task `task`'s cards go: what they asked is no longer the question. One you've answered, its
    /// answer still held, stays when `but_held`, for the answer to count.
    fn expire(&self, task: u64, but_held: bool) -> Vec<(Actor, Kind)> {
        self.model
            .cards
            .of_task(task)
            .into_iter()
            .filter(|c| !(but_held && matches!(c.state, CardState::Held { .. })))
            .map(|c| (Actor::Pico, Kind::CardExpired { card: c.seq }))
            .collect()
    }

    /// Task `task` stops, its cards gone.
    fn stop(&self, actor: Actor, task: u64) -> Vec<(Actor, Kind)> {
        let mut facts = self.expire(task, false);
        facts.push((actor, Kind::TaskStopped { task }));
        facts
    }
}

impl Hub {
    /// The last event in the log, as it moves.
    pub(crate) fn news(&self) -> watch::Receiver<u64> {
        self.news.subscribe()
    }

    /// From here on Pico acts on what you say, or (off) only keeps it. What you said while it
    /// only kept it stays that way.
    pub fn act(&self, on: bool) -> Result<()> {
        let mut inner = self.inner();
        if inner.model.requests.acting() == on {
            return Ok(());
        }
        let mut facts = vec![(Actor::Pico, Kind::Acting { on })];
        // Nothing will get to what's waiting: it's said so, for you to try again once something can.
        if !on {
            let message = "Pico isn't set to act on what you say";
            let why = Problem { code: ProblemCode::NoAgent, message: message.into() };
            let waiting = inner.model.requests.waiting();
            facts.extend(waiting.map(|request| (Actor::Pico, Kind::NotHandled { request, why: why.clone() })));
        }
        self.commit_all(&mut inner, facts, self.now())
    }

    /// The runs going when the hub last stopped were cut off with it: said so, for their tasks to
    /// go on. Before any other starts.
    pub(crate) fn cut_off_runs(&self) -> Result<()> {
        let live = self.inner().model.work.live();
        live.into_iter().try_for_each(|run| self.end_run(run, RunEnd::CutOff.into()))
    }

    /// What you said that's waited longest to be dealt with.
    pub(crate) fn next_asked(&self) -> Result<Option<Asked>> {
        let next = self.inner().model.requests.next_waiting().cloned();
        next.map(|r| self.asked(&r)).transpose()
    }

    fn asked(&self, r: &Request) -> Result<Asked> {
        let text = match &r.text {
            Text::Whole(t) => t.to_string(),
            Text::Kept { hash, preview, .. } => self.texts.get(hash)?.unwrap_or_else(|| preview.to_string()),
        };
        let inner = self.inner();
        let about = r.about.iter().filter_map(|k| inner.model.entity(k)).map(|e| name_of(e).to_string()).collect();
        Ok(Asked { seq: r.seq, text, files: r.files.clone(), about })
    }

    /// The newest `n` tasks, newest first, and any older one not over.
    pub(crate) fn jobs(&self, n: usize) -> Vec<Job> {
        let inner = self.inner();
        inner
            .model
            .work
            .newest()
            .enumerate()
            .filter(|(i, j)| *i < n || !j.task.state.is_over())
            .map(|(_, j)| j.clone())
            .collect()
    }

    /// "Stop", said alone, stops everything at once: a rule, not something to think about.
    pub(crate) fn stop_if_asked(&self, inner: &mut Inner, request: u64) -> Result<()> {
        let asked = inner.model.requests.get(request);
        let stop = asked.is_some_and(|r| {
            r.handling == Some(Handling::Waiting) && r.files.is_empty() && means_stop(r.text.preview())
        });
        if !stop {
            return Ok(());
        }
        let open: Vec<u64> = inner.model.work.open().map(|j| j.task.seq).collect();
        let mut facts: Vec<(Actor, Kind)> = open.iter().flat_map(|t| inner.stop(Actor::You, *t)).collect();
        // What you said before it and Pico hasn't got to goes no further either.
        let before: Vec<u64> = inner.model.requests.waiting().filter(|r| *r != request).collect();
        let reply = if open.is_empty() && before.is_empty() { "Nothing was going." } else { "Stopped." };
        for request in before.into_iter().chain([request]) {
            facts.push((Actor::Pico, Kind::Handled { request, reply: Some(reply.into()) }));
        }
        self.commit_all(inner, facts, self.now())
    }

    /// What the lead made of `request`: all of it kept, or (something in it can't be) none.
    /// Nothing, if it was dealt with meanwhile.
    pub(crate) fn handled(&self, request: u64, step: Step, known: &[Project]) -> Result<(), BadStep> {
        let invalid = |why: String| Err(BadStep::Invalid(why));
        let reply = step.reply.as_deref().map(str::trim).filter(|r| !r.is_empty());
        if reply.is_none() && step.start.is_empty() && step.tell.is_empty() && step.stop.is_empty() {
            return invalid("it does nothing: reply, at least".into());
        }
        if step.start.len() > MAX_STARTS {
            return invalid(format!("it starts {} pieces of work; {MAX_STARTS} at most", step.start.len()));
        }
        let mut reply = reply.map(Text::from);
        if let Some(r) = &mut reply {
            pico_protocol::check::body("the reply", r).map_err(BadStep::Invalid)?;
            self.texts.keep(r)?;
        }
        let mut inner = self.inner();
        if inner.model.requests.get(request).is_none_or(|r| r.handling != Some(Handling::Waiting)) {
            return Ok(());
        }
        let mut facts = vec![];
        let mut claimed: BTreeSet<EntityKey> = BTreeSet::new();
        for s in step.start {
            let project = match s.project.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
                None => None,
                Some(said) => match projects::named(said, known) {
                    Some(p) => Some(p),
                    None => return invalid(format!("there's no one project {said:?}: name one as PROJECTS does")),
                },
            };
            let Some(title) = line(&s.title, MAX_TITLE) else { return invalid("work needs a title".into()) };
            if s.instructions.trim().is_empty() {
                return invalid(format!("{title:?} has no instructions"));
            }
            let entity = project.and_then(entity_of);
            if let Some(e) = &entity
                && inner.model.entity(&e.key).is_none()
                && claimed.insert(e.key.clone())
            {
                facts.push((Actor::Pico, Kind::Claimed { entity: e.clone() }));
            }
            facts.push((
                Actor::Pico,
                Kind::TaskStarted {
                    title: title.into(),
                    instructions: s.instructions.trim().into(),
                    request,
                    repo: project.map(|p| p.path.clone()),
                    project: entity.map(|e| e.key),
                },
            ));
        }
        for t in step.tell {
            let Some(job) = known_job(&inner, &t.task) else { return invalid(format!("there's no work {}", t.task)) };
            if t.text.trim().is_empty() {
                return invalid(format!("{} is told nothing", t.task));
            }
            let task = job.task.seq;
            // Its question or result is behind it once it goes on; what a run asks now isn't.
            if job.live().is_none() {
                facts.extend(inner.expire(task, true));
            }
            let text = format!("The user said more about this: {}", t.text.trim());
            facts.push((Actor::Pico, Kind::TaskTold { task, text: text.into() }));
        }
        for key in step.stop {
            let Some(job) = known_job(&inner, &key) else { return invalid(format!("there's no work {key}")) };
            if !job.task.state.is_over() {
                facts.extend(inner.stop(Actor::Pico, job.task.seq));
            }
        }
        facts.push((Actor::Pico, Kind::Handled { request, reply }));
        Ok(self.commit_all(&mut inner, facts, self.now())?)
    }

    /// `request` couldn't be dealt with: why.
    pub(crate) fn not_handled(&self, request: u64, why: Problem) -> Result<()> {
        let mut inner = self.inner();
        if inner.model.requests.get(request).is_some_and(|r| r.handling == Some(Handling::Waiting)) {
            self.commit(&mut inner, Actor::Pico, Kind::NotHandled { request, why }, self.now())?;
        }
        Ok(())
    }

    /// Try again with what you said, at `key`, that couldn't be dealt with.
    pub fn retry(&self, key: &Key) -> Result<Request, Refused> {
        let mut inner = self.inner();
        let Key::Message(seq) = key else { return Err(Refused::NotFound(key.clone())) };
        let request = inner.model.requests.get(*seq).ok_or_else(|| Refused::NotFound(key.clone()))?;
        if !matches!(request.handling, Some(Handling::Failed { .. })) {
            return Err(Refused::NotFailed(key.clone()));
        }
        self.commit(&mut inner, Actor::You, Kind::Retried { request: *seq }, self.now())?;
        inner.model.requests.get(*seq).cloned().ok_or_else(|| Refused::NotFound(key.clone()))
    }

    /// Stop the task at `key`: a run on it ends, and its cards go.
    pub fn stop_task(&self, key: &Key) -> Result<Task, Refused> {
        let mut inner = self.inner();
        let Key::Task(seq) = key else { return Err(Refused::NotFound(key.clone())) };
        let job = inner.model.work.job(*seq).ok_or_else(|| Refused::NotFound(key.clone()))?;
        if job.task.state.is_over() {
            return Err(Refused::Over(key.clone()));
        }
        let facts = inner.stop(Actor::You, *seq);
        self.commit_all(&mut inner, facts, self.now())?;
        inner.model.work.job(*seq).map(|j| j.task.clone()).ok_or_else(|| Refused::NotFound(key.clone()))
    }

    /// Start the next run, for the task waiting longest, unless `max` are going.
    pub(crate) fn start_run(&self, max: usize) -> Result<Option<Started>> {
        let (run, job, request) = {
            let mut inner = self.inner();
            if inner.model.work.live().len() >= max {
                return Ok(None);
            }
            let Some(task) = inner.model.work.next_ready().map(|j| j.task.seq) else { return Ok(None) };
            let run = self.commit(&mut inner, Actor::Pico, Kind::RunStarted { task }, self.now())?.seq;
            let Some(job) = inner.model.work.job(task).cloned() else { return Ok(None) };
            let request = inner.model.requests.get(job.request).cloned();
            (run, job, request)
        };
        // Read outside the lock: a long text is a file.
        let asked = match &request {
            Some(r) => self.asked(r)?,
            None => Asked { seq: job.request, text: String::new(), files: vec![], about: vec![] },
        };
        Ok(Some(Started { run, job, asked }))
    }

    /// Task `task` works in `worktree` from here on.
    pub(crate) fn place(&self, task: u64, worktree: Worktree) -> Result<()> {
        self.commit(&mut self.inner(), Actor::Pico, Kind::TaskPlaced { task, worktree }, self.now()).map(drop)
    }

    /// The kinds of command allowed for as long as the task run `run` is on goes on.
    pub(crate) fn allowed(&self, run: u64) -> BTreeSet<String> {
        self.inner().model.work.job_of(run).map(|j| j.allowed.clone()).unwrap_or_default()
    }

    /// Run `run` wants to do something only you can allow (it calls it `ask`): a card asks you, and
    /// the answer comes with its [`News`]. Asked nothing once the run is over or its task stopped.
    pub(crate) fn ask(&self, run: u64, ask: &str, question: &Question) -> Result<()> {
        let mut inner = self.inner();
        let Some(job) = inner.model.work.job_of(run).filter(|j| j.live() == Some(run)) else { return Ok(()) };
        if job.task.state == TaskState::Stopped {
            return Ok(());
        }
        let (card, asks) = outcome::permission(job, run, ask, question);
        let card = fit(card);
        self.commit(&mut inner, Actor::Pico, Kind::CardUp { card, asks: Some(asks) }, self.now()).map(drop)
    }

    /// What run `run`, waiting on answers to `asks`, needs to hear.
    pub(crate) fn news_for(&self, run: u64, asks: &[String]) -> News {
        let inner = self.inner();
        let work = &inner.model.work;
        News {
            stopped: work.job_of(run).is_none_or(|j| j.task.state == TaskState::Stopped),
            answers: asks.iter().filter_map(|a| Some((a.clone(), work.answer(run, a)?))).collect(),
        }
    }

    /// Run `run` is over: what it asked goes, and its task goes on, or leaves you a card.
    pub(crate) fn end_run(&self, run: u64, mut ended: Ended) -> Result<()> {
        // Its card is made, and its long texts kept as files, before the lock.
        let Some(job) = self.inner().model.work.job_of(run).cloned() else { return Ok(()) };
        if job.task.state == TaskState::Stopped {
            ended.end = RunEnd::Stopped;
        }
        let mut card = outcome::card(&job, &ended).map(|(card, asks)| (fit(card), asks));
        for block in card.iter_mut().flat_map(|(c, _)| &mut c.blocks) {
            if let Block::Text { text } = block {
                self.texts.keep(text)?;
            }
        }
        let mut inner = self.inner();
        let Some(job) = inner.model.work.job_of(run).filter(|j| j.live() == Some(run)) else { return Ok(()) };
        // Stopped meanwhile: whatever it says.
        if job.task.state == TaskState::Stopped {
            ended.end = RunEnd::Stopped;
        }
        let (task, after) = (job.task.seq, job.after(&ended.end));
        let mut facts = inner.expire(task, false);
        facts.push((Actor::Pico, Kind::RunEnded { run, end: ended.end }));
        if !matches!(after, TaskState::Queued | TaskState::Stopped)
            && let Some((card, asks)) = card
        {
            facts.push((Actor::Pico, Kind::CardUp { card, asks: Some(asks) }));
        }
        self.commit_all(&mut inner, facts, self.now())
    }
}

/// `card`, or, if something in it isn't fit for one, as much of it as is: a card goes up whatever
/// an agent wrote.
fn fit(card: CardContent) -> CardContent {
    let Some(problem) = card.problem() else { return card };
    tracing::error!("a card's content went, {problem}: {}", card.title);
    let options = card.options.into_iter().map(|o| pico_protocol::CardOption { detail: None, ..o }).collect();
    CardContent { blocks: vec![], summary: None, why: None, options, ..card }
}

fn known_job<'a>(inner: &'a Inner, key: &str) -> Option<&'a Job> {
    match key.trim().parse() {
        Ok(Key::Task(seq)) => inner.model.work.job(seq),
        _ => None,
    }
}

/// `project`, as cards are about it: by its folder's name.
fn entity_of(project: &Project) -> Option<Entity> {
    let name = line(&project.path.file_name()?.to_string_lossy(), MAX_NAME)?;
    let key = format!("project:{}", name.replace(char::is_whitespace, "-")).parse().ok()?;
    Some(Entity { key, body: EntityBody::Project { name: name.into(), part_of: None, url: None } })
}

fn name_of(e: &Entity) -> &str {
    match &e.body {
        EntityBody::Person { name, .. }
        | EntityBody::Project { name, .. }
        | EntityBody::Context { name }
        | EntityBody::Extension { name, .. } => name,
        EntityBody::Ref { title, .. } => title,
    }
}

/// Something you said that means "stop everything", and nothing else.
fn means_stop(text: &str) -> bool {
    let said = text.trim().trim_end_matches(['!', '.']).to_lowercase();
    matches!(said.as_str(), "stop" | "stop all" | "stop everything")
}

#[cfg(test)]
mod tests {
    #[test]
    fn stop_means_everything_only_when_said_alone() {
        for said in ["stop", "  STOP! ", "Stop everything."] {
            assert!(super::means_stop(said), "{said}");
        }
        assert!(!super::means_stop("stop the flaky test from failing"));
    }
}
