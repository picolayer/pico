//! The work handed off, built from the log: each task, the runs on it, and what its next run is
//! told. A task has one run at a time; every run is a new agent, handed what the ones before it
//! left, and none is ever resumed.

use crate::events::{Event, Kind, RunEnd};
use crate::report::Status;
use crate::worktree::Worktree;
use pico_protocol::{EntityKey, Key, Task, TaskState, newest_tasks};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

/// How many runs in a row may end without finishing (cut off as the hub stopped, or stopping
/// part-way) before Pico stops starting another by itself.
const TRIES: usize = 3;

/// A task, with everything its next run needs.
#[derive(Clone, Debug)]
pub struct Job {
    pub task: Task,
    pub instructions: Arc<str>,
    /// What you said that started it, by its number.
    pub request: u64,
    pub repo: Option<PathBuf>,
    pub project: Option<EntityKey>,
    pub worktree: Option<Worktree>,
    /// Its runs, oldest first.
    pub runs: Vec<Run>,
    /// What its next run is told.
    told: Vec<Arc<str>>,
    /// The kinds of command allowed for as long as it goes on.
    pub allowed: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub seq: u64,
    /// What it was told, beyond the task itself.
    pub told: Vec<Arc<str>>,
    /// How it ended; none while it's going.
    pub end: Option<RunEnd>,
}

impl Job {
    /// The run on it now.
    pub fn live(&self) -> Option<u64> {
        self.runs.last().filter(|r| r.end.is_none()).map(|r| r.seq)
    }

    /// Where the task is once its run ends as `end` does.
    pub fn after(&self, end: &RunEnd) -> TaskState {
        // Something for it to do came while it ran.
        if !self.told.is_empty() {
            return TaskState::Queued;
        }
        let unfinished = |e: &RunEnd| match e {
            RunEnd::CutOff => true,
            RunEnd::Reported { report } => report.status == Status::InProgress,
            RunEnd::Failed { .. } | RunEnd::Stopped => false,
        };
        let before = self.runs.iter().rev().filter_map(|r| r.end.as_ref()).take_while(|e| unfinished(e)).count();
        match end {
            RunEnd::Stopped => TaskState::Stopped,
            e if unfinished(e) && before + 1 < TRIES => TaskState::Queued,
            RunEnd::Failed { .. } | RunEnd::CutOff => TaskState::Failed,
            RunEnd::Reported { report } => match report.status {
                Status::Done => TaskState::Done,
                Status::NeedsDecision => TaskState::Asking,
                Status::Blocked | Status::InProgress => TaskState::Blocked,
            },
        }
    }
}

/// What your answer to a run's question of permission was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Allowed,
    Denied,
}

#[derive(Default)]
pub struct Work {
    jobs: BTreeMap<u64, Job>,
    /// Which task each run is on.
    runs: HashMap<u64, u64>,
    /// Tasks whose next run can start, oldest first.
    ready: BTreeSet<u64>,
    /// Your answers to what the runs going now asked.
    answers: HashMap<u64, HashMap<String, Permission>>,
}

impl Work {
    /// Take in one event; the key of the task it changed, if it changed one.
    pub fn apply(&mut self, e: &Event) -> Option<Key> {
        let seq = match &e.kind {
            Kind::TaskStarted { title, instructions, request, repo, project } => {
                let name = project.as_ref().map(|p| p.to_string());
                let task = Task {
                    key: Key::Task(e.seq),
                    seq: e.seq,
                    title: Arc::clone(title),
                    at: e.at,
                    request: Some(Key::Message(*request)),
                    project: name.as_deref().map(|p| p.strip_prefix("project:").unwrap_or(p).into()),
                    state: TaskState::Queued,
                    since: e.at,
                };
                let job = Job {
                    task,
                    instructions: Arc::clone(instructions),
                    request: *request,
                    repo: repo.clone(),
                    project: project.clone(),
                    worktree: None,
                    runs: vec![],
                    told: vec![],
                    allowed: BTreeSet::new(),
                };
                self.jobs.insert(e.seq, job);
                self.ready.insert(e.seq);
                e.seq
            }
            Kind::TaskTold { task, text } => {
                let job = self.jobs.get_mut(task)?;
                job.told.push(Arc::clone(text));
                if job.live().is_none() {
                    self.ready.insert(*task);
                    job.becomes(TaskState::Queued, e.at);
                }
                *task
            }
            Kind::TaskStopped { task } => {
                let job = self.jobs.get_mut(task)?;
                job.told.clear();
                self.ready.remove(task);
                job.becomes(TaskState::Stopped, e.at);
                *task
            }
            Kind::TaskPlaced { task, worktree } => {
                self.jobs.get_mut(task)?.worktree = Some(worktree.clone());
                *task
            }
            Kind::RunStarted { task } => {
                let job = self.jobs.get_mut(task)?;
                let told = std::mem::take(&mut job.told);
                job.runs.push(Run { seq: e.seq, told, end: None });
                self.runs.insert(e.seq, *task);
                self.ready.remove(task);
                job.becomes(TaskState::Working, e.at);
                *task
            }
            Kind::RunEnded { run, end } => {
                let task = *self.runs.get(run)?;
                self.answers.remove(run);
                let job = self.jobs.get_mut(&task)?;
                let state = job.after(end);
                let ended = job.runs.iter_mut().find(|r| r.seq == *run)?;
                ended.end = Some(end.clone());
                // What it was told isn't done yet: the next run is told it again.
                if matches!(end, RunEnd::CutOff) && state == TaskState::Queued {
                    let told = ended.told.clone();
                    job.told.splice(0..0, told);
                }
                if state == TaskState::Queued {
                    self.ready.insert(task);
                }
                job.becomes(state, e.at);
                task
            }
            Kind::PermissionAnswered { run, ask, allow, kind } => {
                let task = *self.runs.get(run)?;
                let answer = if *allow { Permission::Allowed } else { Permission::Denied };
                self.answers.entry(*run).or_default().insert(ask.clone(), answer);
                self.jobs.get_mut(&task)?.allowed.extend(kind.clone());
                task
            }
            _ => return None,
        };
        Some(Key::Task(seq))
    }

    pub fn job(&self, task: u64) -> Option<&Job> {
        self.jobs.get(&task)
    }

    /// The task the run `run` is on.
    pub fn job_of(&self, run: u64) -> Option<&Job> {
        self.jobs.get(self.runs.get(&run)?)
    }

    /// The task whose next run should start first: the one waiting longest.
    pub fn next_ready(&self) -> Option<&Job> {
        self.ready.first().and_then(|t| self.jobs.get(t))
    }

    pub fn answer(&self, run: u64, ask: &str) -> Option<Permission> {
        self.answers.get(&run)?.get(ask).copied()
    }

    /// Every run going, oldest first.
    pub fn live(&self) -> Vec<u64> {
        self.jobs.values().filter_map(Job::live).collect()
    }

    /// Every task not over, oldest first.
    pub fn open(&self) -> impl Iterator<Item = &Job> {
        self.jobs.values().filter(|j| !j.task.state.is_over())
    }

    /// Every task, newest first.
    pub fn newest(&self) -> impl Iterator<Item = &Job> {
        self.jobs.values().rev()
    }

    /// The tasks a view shows, newest first.
    pub fn view(&self) -> Vec<Task> {
        let mut tasks = self.newest().map(|j| j.task.clone()).collect();
        newest_tasks(&mut tasks);
        tasks
    }
}

impl Job {
    fn becomes(&mut self, state: TaskState, at: i64) {
        if self.task.state != state {
            self.task.state = state;
            self.task.since = at;
        }
    }
}
