//! The lead loop: plain code that takes the most urgent signal, handles it, and records the
//! result. The model is called only where interpretation is needed (your messages, answers to the
//! lead's own questions, recommendations); everything else is deterministic.
//!
//! - [`workers`]: worker events in, prompts out.
//! - [`handlers`]: one handler per signal kind.
//! - [`actions`]: the model step and the tool calls it makes.

mod actions;
mod handlers;
mod remind;
mod reserve;
mod usage;
mod workers;
mod worktrees;

pub use worktrees::Checkout;

/// The laid-out options that go with `options`, in their order and spelled as they are: an
/// agent's choices may skip one, or name an option that isn't there.
pub(crate) fn choices_for(options: &[String], choices: &[pico_protocol::Choice]) -> Vec<pico_protocol::Choice> {
    let key = |s: &str| s.trim().to_lowercase();
    options
        .iter()
        .filter_map(|o| {
            let mut c = choices.iter().find(|c| key(&c.option) == key(o))?.clone();
            c.option.clone_from(o);
            Some(c)
        })
        .collect()
}

pub use usage::LEAD;

use crate::clock::Clock;
use crate::config::Config;
use crate::intake::{self, IntakeError};
use crate::model::LeadModel;
use crate::notify::{Batcher, Notifier};
use crate::pool::{WorkerEvent, WorkerEvents, WorkerPool};
use crate::prompt;
use crate::triage::effective_priority;
use pico_agents::AgentError;
use pico_protocol::api::{Ack, AnswerResponse};
use pico_protocol::{
    AnsweredBy, Brief, Card, CardId, Decision, DecisionId, DecisionKind, Notification, Priority, Scope, Signal,
    SignalId, SignalKind, SystemAnswer, TaskId, TaskStatus, Time, one_line,
};
use pico_store::{DecisionAnswer, Store, StoreError};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Intake(#[from] IntakeError),
    #[error(transparent)]
    Agent(#[from] AgentError),
    #[error("the model's {tool} call was malformed")]
    BadToolCall {
        tool: String,
        #[source]
        source: serde_json::Error,
    },
    /// Something that makes sense to show you as is ("t3 is done").
    #[error("{0}")]
    Invalid(String),
    #[error("the lead loop did not settle after {0} steps")]
    Runaway(usize),
    /// The lead's model is out of usage: the step waits until it's back.
    #[error("the lead is out of usage: {}", .0.message)]
    OutOfUsage(pico_agents::UsageLimit),
}

pub type Result<T> = std::result::Result<T, CoreError>;

/// What the lead depends on besides the store and the workers.
pub struct Services {
    pub clock: Arc<dyn Clock>,
    pub model: Arc<dyn LeadModel>,
    pub notifier: Arc<dyn Notifier>,
    /// Where the lead says what it's doing, for live clients.
    pub activity: crate::Activity,
    /// Developer mode: the heavy logs (each step's whole context) only while it's on.
    pub developer: crate::developer::Developer,
}

pub struct Core {
    store: Store,
    pool: WorkerPool,
    events: WorkerEvents,
    cfg: Config,
    clock: Arc<dyn Clock>,
    model: Arc<dyn LeadModel>,
    notifier: Arc<dyn Notifier>,
    batch: Batcher,
    /// When the raw log was last pruned (at most once a day).
    pruned_at: Option<Time>,
    /// The git repos on this machine, for the lead's context.
    projects: crate::projects::Projects,
    activity: crate::Activity,
    /// Where `use_mac` acts: this Mac (a recording in tests).
    mac: Arc<dyn crate::mac::Mac>,
    developer: crate::developer::Developer,
    /// How much work may do without asking you.
    access: crate::access::AccessMode,
    /// When finished work's worktrees were last tidied (at most once an hour).
    tidied_at: Option<Time>,
}

impl Core {
    pub fn new(store: Store, (pool, events): (WorkerPool, WorkerEvents), services: Services, cfg: Config) -> Core {
        let Services { clock, model, notifier, activity, developer } = services;
        let batch = Batcher::new(cfg.p1_batch());
        let projects = crate::projects::Projects::new(cfg.code_dirs());
        let mac: Arc<dyn crate::mac::Mac> = Arc::new(crate::mac::ThisMac);
        Core {
            store,
            pool,
            events,
            cfg,
            clock,
            model,
            notifier,
            batch,
            tidied_at: None,
            pruned_at: None,
            projects,
            activity,
            mac,
            developer,
            access: crate::access::AccessMode::default(),
        }
    }

    /// Where `use_mac` acts (tests record instead of opening apps).
    #[must_use]
    pub fn with_mac(mut self, mac: Arc<dyn crate::mac::Mac>) -> Core {
        self.mac = mac;
        self
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    /// What the lead is doing right now (for live clients).
    pub fn activity(&self) -> crate::Activity {
        self.activity.clone()
    }

    /// Developer mode, shared with the daemon (which turns it on and off).
    pub fn developer(&self) -> crate::developer::Developer {
        self.developer.clone()
    }

    /// How much work may do without asking, shared with the daemon (which changes it).
    pub fn access(&self) -> crate::access::AccessMode {
        self.access.clone()
    }

    pub fn pool(&self) -> &WorkerPool {
        &self.pool
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    pub fn now(&self) -> Time {
        self.clock.now()
    }

    // ---------- intake ----------

    /// Something you said. "stop" stops every worker right away.
    pub async fn say(&mut self, text: &str) -> Result<Ack> {
        let (signal, ack) = intake::say(&self.store, self.now(), text).await?;
        if signal.kind == SignalKind::Stop {
            self.kill_switch(Some(signal.id)).await?;
            self.store.mark_processed(signal.id, self.now()).await?;
        }
        Ok(ack)
    }

    pub async fn answer(
        &mut self,
        decision_id: DecisionId,
        input: &str,
        scope: Option<Scope>,
        reason: Option<String>,
    ) -> Result<AnswerResponse> {
        Ok(intake::answer(&self.store, self.now(), decision_id, input, scope, reason).await?)
    }

    pub async fn brief(&self) -> Result<Brief> {
        Ok(crate::brief::build(&self.store).await?)
    }

    /// Fold cards about the same thing into card `into` (see [`crate::cards::combine`]), titled
    /// to cover them all. Each must be up (not put away), and `into` isn't one of `from`.
    pub async fn merge_cards(&self, into: CardId, from: &[CardId], title: &str, body: Option<&str>) -> Result<Card> {
        let open = self.store.open_cards().await?;
        let find = |id| {
            open.iter().find(|c| c.id == id).cloned().ok_or_else(|| CoreError::Invalid(format!("{id} isn't shown")))
        };
        let target = find(into)?;
        let mut others = vec![];
        for &id in from {
            if id != into && !others.iter().any(|c: &Card| c.id == id) {
                others.push(find(id)?);
            }
        }
        if others.is_empty() {
            return Err(CoreError::Invalid("merge_cards needs other cards to fold in".into()));
        }
        let (mut card, merged) = crate::cards::combine(&target, &others);
        let title = one_line(title, 120);
        if !title.is_empty() {
            card.title = title;
        }
        if let Some(body) = body.map(str::trim) {
            card.body = (!body.is_empty()).then(|| body.to_string());
        }
        let ids: Vec<_> = others.iter().map(|c| c.id).collect();
        Ok(self.store.merge_cards(into, &card, &merged, &ids, self.now()).await?)
    }

    // ---------- the loop ----------

    /// Wait for the next worker event (for loops that sleep until there's work).
    pub async fn next_worker_event(&mut self) -> Option<(TaskId, WorkerEvent)> {
        self.events.recv().await
    }

    /// Handle arrived worker events, then the most urgent signal. `false` when there was nothing
    /// to do.
    pub async fn step(&mut self) -> Result<bool> {
        let mut arrived = Vec::new();
        while let Ok(ev) = self.events.try_recv() {
            arrived.push(ev);
        }
        let ingested = !arrived.is_empty();
        self.ingest(arrived).await?;

        let now = self.now();
        let aging = self.cfg.aging_minutes;
        // While the lead is out of usage, what needs it waits; everything else goes on.
        let lead_waits = self.is_out(LEAD).await?;
        let mut ready = vec![];
        for s in self.store.unprocessed_signals().await? {
            if !(lead_waits && self.needs_model(&s).await?) {
                ready.push(s);
            }
        }
        let next = ready.into_iter().min_by_key(|s| (effective_priority(s.priority, s.received_at, now, aging), s.id));
        let Some(signal) = next else {
            self.flush_notifications();
            return Ok(ingested);
        };
        let model_step = self.needs_model(&signal).await?;
        match self.handle(&signal).await {
            Err(CoreError::OutOfUsage(limit)) => {
                // Not handled: it waits for usage, like everything else that needs the lead.
                self.activity.clear();
                self.ran_out(LEAD, limit.resets_at, &limit.message).await?;
                self.flush_notifications();
                return Ok(true);
            }
            Err(e) => {
                tracing::warn!(signal = %signal.id, error = %e, "handling a signal failed");
                let entry = json!({"signal": signal.id, "error": e.to_string()});
                self.store.append_log(self.now(), "error", signal.task_id, &entry).await?;
                let text = format!("I hit a problem handling \"{}\": {e}", one_line(&signal.summary, 60));
                self.store.insert_message(&text, Some(signal.id), self.now()).await?;
            }
            Ok(()) if model_step && self.limit_of(LEAD).await?.is_some() => {
                self.clear_limit(LEAD).await?; // it thought: usage is back
            }
            Ok(()) => {}
        }
        self.store.mark_processed(signal.id, self.now()).await?;
        self.flush_notifications();
        Ok(true)
    }

    /// Step until there's nothing left to do. Returns the number of steps that did something.
    pub async fn run_until_idle(&mut self) -> Result<usize> {
        const LIMIT: usize = 10_000;
        let mut n = 0;
        while self.step().await? {
            n += 1;
            if n > LIMIT {
                return Err(CoreError::Runaway(LIMIT));
            }
        }
        Ok(n)
    }

    /// Whether handling `s` needs the lead's model.
    async fn needs_model(&self, s: &Signal) -> Result<bool> {
        Ok(match &s.kind {
            SignalKind::UserMessage { .. } => true,
            SignalKind::DecisionAnswered { decision_id, .. } => {
                matches!(self.store.decision(*decision_id).await?.kind, DecisionKind::LeadQuestion)
            }
            _ => false,
        })
    }

    /// The names of your projects, for telling which one a card is about (see
    /// `projects::named_in`); saved for the brief, which reads only the store.
    pub(super) fn project_names(&mut self) -> Vec<String> {
        let mut names: Vec<String> =
            self.projects.get().iter().map(|p| crate::projects::repo_name(&p.path.display().to_string())).collect();
        names.sort();
        names.dedup();
        names
    }

    async fn remember_projects(&mut self) -> Result<()> {
        let names = self.project_names();
        let json = serde_json::to_string(&names).unwrap_or_else(|_| "[]".into());
        if self.store.meta("project_names").await?.as_deref() != Some(json.as_str()) {
            self.store.set_meta("project_names", &json).await?;
        }
        // And the space each one's folder puts it in (`Amplified/monorepo`: `Amplified`).
        let spaces = crate::projects::folder_spaces(self.projects.get());
        let json = serde_json::to_string(&spaces).unwrap_or_else(|_| "{}".into());
        if self.store.meta(crate::projects::FOLDER_SPACES).await?.as_deref() != Some(json.as_str()) {
            self.store.set_meta(crate::projects::FOLDER_SPACES, &json).await?;
        }
        Ok(())
    }

    /// Time-based checks: usage limits that may be over, silent workers, batched notifications.
    pub async fn tick(&mut self) -> Result<()> {
        self.remember_projects().await?;
        self.retry_limits().await?;
        let now = self.now();
        for mut task in self.store.tasks_with_status(&[TaskStatus::Running, TaskStatus::Starting]).await? {
            if task.silent_flagged || now - task.last_activity_at < self.cfg.silence() {
                continue;
            }
            let minutes = (now - task.last_activity_at).num_minutes();
            let summary = format!("{} quiet for {minutes} min", task.id);
            self.signal(pico_protocol::Source::System, &task, SignalKind::WorkerSilent { minutes }, summary).await?;
            task.silent_flagged = true;
            self.store.update_task(&task).await?;
        }
        self.later(now).await?;
        self.remind(now).await?;
        self.flush_notifications();
        self.release_checkouts().await?;
        self.tidy_worktrees().await?;
        self.prune_log(now).await
    }

    /// Delete raw log entries past the retention period, once a day.
    async fn prune_log(&mut self, now: Time) -> Result<()> {
        let days = self.cfg.log_retention_days;
        if days == 0 || self.pruned_at.is_some_and(|at| now - at < chrono::TimeDelta::days(1)) {
            return Ok(());
        }
        self.pruned_at = Some(now);
        let removed = self.store.prune_log(now - chrono::TimeDelta::days(days.into())).await?;
        if removed > 0 {
            tracing::info!(removed, days, "pruned old log entries");
        }
        Ok(())
    }

    /// After a restart: worker processes are gone. Expire their permission prompts and resume
    /// every task that was mid-turn from its own session id.
    pub async fn recover(&mut self) -> Result<Vec<TaskId>> {
        self.remember_projects().await?;
        self.requeue_out_of_usage().await?;
        self.recover_writeups().await?;
        for d in self.store.open_decisions().await? {
            if matches!(d.kind, DecisionKind::Permission { .. }) {
                self.expire(&d, SystemAnswer::Expired, "the worker restarted").await?;
            }
        }
        let waiting_on_me: BTreeSet<TaskId> = self
            .store
            .open_decisions()
            .await?
            .into_iter()
            .filter(|d| matches!(d.kind, DecisionKind::WorkerQuestion | DecisionKind::LeadQuestion))
            .filter_map(|d| d.task_id)
            .collect();
        let mut resumed = Vec::new();
        let mid_turn = [TaskStatus::Running, TaskStatus::Starting, TaskStatus::AwaitingDecision];
        for task in self.store.tasks_with_status(&mid_turn).await? {
            if waiting_on_me.contains(&task.id) {
                continue; // its turn had ended; it resumes when you answer
            }
            let id = task.id;
            self.prompt_worker(task, prompt::RESUME_AFTER_RESTART).await?;
            resumed.push(id);
        }
        if !resumed.is_empty() {
            let list = resumed.iter().map(|t| format!("{t}")).collect::<Vec<_>>().join(", ");
            self.store.insert_message(&format!("Restarted. Resumed {list}."), None, self.now()).await?;
        }
        // Work that waited for usage while Pico was down may be able to go now.
        self.retry_limits().await?;
        Ok(resumed)
    }

    /// Stop every worker now. Used for "stop".
    pub async fn kill_switch(&mut self, signal_id: Option<SignalId>) -> Result<Vec<TaskId>> {
        self.pool.stop_all().await;
        let now = self.now();
        let mut stopped = Vec::new();
        for mut task in self.store.tasks().await?.into_iter().filter(|t| t.status.is_open()) {
            task.status = TaskStatus::Stopped;
            task.updated_at = now;
            self.store.update_task(&task).await?;
            stopped.push(task.id);
        }
        for d in self.store.open_decisions().await? {
            if d.task_id.is_some_and(|t| stopped.contains(&t)) {
                self.expire(&d, SystemAnswer::Stopped, "you said stop").await?;
            }
        }
        self.store.append_log(now, "kill_switch", None, &json!({"stopped": stopped})).await?;
        let msg = match stopped.len() {
            0 => "Stopped. Nothing was running.".to_string(),
            1 => "Stopped 1 worker.".to_string(),
            n => format!("Stopped {n} workers."),
        };
        self.store.insert_message(&msg, signal_id, now).await?;
        Ok(stopped)
    }

    /// Close a card nobody can answer any more. A race with your own answer is fine.
    async fn expire(&self, d: &Decision, answer: SystemAnswer, reason: &str) -> Result<()> {
        let record = DecisionAnswer {
            answer: answer.to_string(),
            answered_by: AnsweredBy::Rule,
            reason: Some(reason.into()),
            scope: Scope::Once,
        };
        match self.store.answer_decision(d.id, &record, self.now()).await {
            Ok(_) | Err(StoreError::AlreadyAnswered(_)) => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    // ---------- notifications ----------

    fn notify(&mut self, priority: Priority, title: String, body: String) {
        self.notify_about(priority, None, title, body);
    }

    /// A notification about a card or decision (`c156`, `d12`): the phone opens it, and acts on
    /// it from the lock screen.
    fn notify_about(&mut self, priority: Priority, about: Option<String>, title: String, body: String) {
        let n = Notification { priority, title, body, about, suggest: None, batched: false };
        self.send_note(n);
    }

    /// A notification about decision `d`: its question, with no ids, and its suggestion (said
    /// in the body, and offered on the lock screen). `body` says where it's from.
    fn notify_decision(&mut self, d: &Decision, body: &str) {
        let suggest = d.recommendation.clone().filter(|r| d.options.contains(r));
        let body = match &suggest {
            Some(s) if body.is_empty() => format!("Suggested: {s}"),
            Some(s) => format!("Suggested: {s}\n{body}"),
            None => body.to_string(),
        };
        let n = Notification {
            priority: Priority::P1,
            title: one_line(&d.question, 80),
            body,
            about: Some(d.id.to_string()),
            suggest,
            batched: false,
        };
        self.send_note(n);
    }

    fn send_note(&mut self, n: Notification) {
        let priority = n.priority;
        match priority {
            Priority::P0 => self.notifier.send(&n),
            Priority::P1 => self.batch.push(n, self.clock.now()),
            Priority::P2 | Priority::P3 => {}
        }
    }

    fn flush_notifications(&mut self) {
        if let Some(n) = self.batch.due(self.clock.now()) {
            self.notifier.send(&n);
        }
    }
}

/// Everything in `Signal` a handler needs, so handlers can borrow `&mut Core` freely.
#[derive(Clone)]
struct Trigger {
    signal: Signal,
}
