//! Worker events in (turned into signals or task updates), prompts out.

use super::{Core, Result};
use crate::pool::WorkerEvent;
use crate::prompt;
use monism_agents::{AgentError, StartOptions};
use monism_protocol::{
    CardBy, CardTone, Check, CheckStatus, Fact, FactTone, NewSignal, NextStep, Priority, Report, Signal, SignalKind,
    Source, Task, TaskId, TaskStatus, one_line,
};
use monism_store::NewCard;
use std::collections::BTreeSet;

/// What a tool use is about, in one line.
pub(super) fn describe_tool_use(tool: &str, input: &serde_json::Value) -> String {
    let detail = ["command", "file_path", "path", "url", "pattern"]
        .iter()
        .find_map(|k| input.get(*k).and_then(serde_json::Value::as_str))
        .map_or_else(|| input.to_string(), str::to_string);
    format!("{tool}: {}", one_line(&detail, 120))
}

impl Core {
    pub(super) async fn signal(
        &self,
        source: Source,
        task: &Task,
        kind: SignalKind,
        summary: String,
    ) -> Result<Signal> {
        let new = NewSignal {
            source,
            sender: format!("{}", task.id),
            priority: crate::triage::priority_of(&kind),
            kind,
            task_id: Some(task.id),
            situation_id: Some(task.situation_id),
            summary: one_line(&summary, 200),
        };
        Ok(self.store.insert_signal(&new, self.now()).await?)
    }

    pub(super) fn touch(&self, task: &mut Task) {
        let now = self.now();
        task.last_activity_at = now;
        task.updated_at = now;
        task.silent_flagged = false;
    }

    /// Apply worker events: task bookkeeping, and signals for what needs handling.
    pub async fn ingest(&mut self, events: Vec<(TaskId, WorkerEvent)>) -> Result<()> {
        let mut active = BTreeSet::new();
        // Workers whose model answered: proof their agent has usage.
        let mut answered = BTreeSet::new();
        for (task_id, ev) in events {
            if let WorkerEvent::Activity(activity) = &ev {
                let entry = serde_json::json!({"task": task_id, "event": ev});
                self.store.append_log(self.now(), "worker_event", Some(task_id), &entry).await?;
                active.insert(task_id);
                let model_answered = match activity {
                    crate::pool::Activity::ToolUse { .. } => true,
                    // Claude Code says "You've hit your limit" as text, too.
                    crate::pool::Activity::Text { text } => monism_agents::UsageLimit::from_message(text).is_none(),
                    _ => false,
                };
                if model_answered {
                    answered.insert(task_id);
                }
                continue;
            }
            if let WorkerEvent::Drift { message_type, reason, agent_version, tested_version } = &ev {
                // Not a problem for the task (the tolerant reader handled it), but a sign the
                // protocol model needs updating.
                tracing::warn!(task = %task_id, %message_type, ?agent_version, %tested_version, %reason, "agent protocol drift");
                let entry = serde_json::json!({"task": task_id, "event": ev});
                self.store.append_log(self.now(), "protocol_drift", Some(task_id), &entry).await?;
                continue;
            }
            let mut task = match self.store.task(task_id).await {
                Ok(t) => t,
                Err(monism_store::StoreError::NotFound(_)) => continue,
                Err(e) => return Err(e.into()),
            };
            let entry = serde_json::json!({"task": task_id, "event": ev});
            self.store.append_log(self.now(), "worker_event", Some(task_id), &entry).await?;
            self.touch(&mut task);
            match ev {
                WorkerEvent::Activity(_) | WorkerEvent::Drift { .. } => {}
                WorkerEvent::Started { native_id, .. } => {
                    task.native_session_id = Some(native_id);
                    if task.status == TaskStatus::Starting {
                        task.status = TaskStatus::Running;
                    }
                    self.store.update_task(&task).await?;
                }
                WorkerEvent::Permission { request_id, tool, input, description } => {
                    task.status = TaskStatus::AwaitingDecision;
                    self.store.update_task(&task).await?;
                    let summary = format!("{} wants {}", task.id, describe_tool_use(&tool, &input));
                    let kind = SignalKind::PermissionRequest { request_id, tool, input, description };
                    self.signal(Source::Worker, &task, kind, summary).await?;
                }
                WorkerEvent::TurnEnded(end) => {
                    if let Some(id) = end.native_id.clone() {
                        task.native_session_id = Some(id);
                    }
                    if let Some(used) = &end.used {
                        let of = monism_store::UsageOf {
                            who: "worker".into(),
                            agent: Some(task.backend.clone()),
                            task_id: Some(task.id),
                            signal_id: task.signal_id,
                            step: "turn".into(),
                            context_chars: None,
                        };
                        self.store.record_usage(&of, used, self.now()).await?;
                    }
                    if let Some(out) = &end.out_of_usage
                        && task.status.is_open()
                    {
                        // Nothing happened this turn: wait for usage, then ask again.
                        self.store.update_task(&task).await?;
                        let agent = task.backend.clone();
                        self.ran_out(&agent, out.resets_at, &out.message).await?;
                        self.queue_task(task).await?;
                        continue;
                    }
                    task.pending_prompt = None;
                    self.store.update_task(&task).await?;
                    if task.status.is_open() {
                        self.signal_turn_end(&task, end.clone()).await?;
                    }
                    if !end.is_error {
                        answered.insert(task_id);
                    }
                }
                WorkerEvent::Exited { code, stderr_tail, expected } => {
                    if expected || !task.status.is_open() {
                        continue;
                    }
                    let last_lines: Vec<&str> = stderr_tail.lines().rev().take(5).collect();
                    let detail = one_line(&last_lines.into_iter().rev().collect::<Vec<_>>().join(" "), 300);
                    let summary = format!("{} exited", task.id);
                    self.signal(Source::System, &task, SignalKind::WorkerExited { code, detail }, summary).await?;
                }
            }
        }
        for id in active {
            let mut task = self.store.task(id).await?;
            self.touch(&mut task);
            self.store.update_task(&task).await?;
        }
        let mut agents: Vec<String> = vec![];
        for id in answered {
            let agent = self.store.task(id).await?.backend;
            if !agents.contains(&agent) {
                agents.push(agent);
            }
        }
        for agent in agents {
            self.usage_back(&agent).await?;
        }
        Ok(())
    }

    async fn signal_turn_end(&self, task: &Task, end: crate::pool::TurnEnd) -> Result<()> {
        let parsed = end.structured.clone().map(serde_json::from_value::<Report>);
        let reason = match parsed {
            Some(Ok(report)) if !report.summary.trim().is_empty() => {
                let summary = format!("{} {}: {}", task.id, report.status, report.summary);
                self.signal(Source::Worker, task, SignalKind::WorkerReport { report }, summary).await?;
                return Ok(());
            }
            Some(Ok(_)) => "report had an empty summary".to_string(),
            Some(Err(e)) => format!("report didn't match the format: {e}"),
            None if end.is_error => format!("turn ended in an error: {}", end.result.unwrap_or_default()),
            None => "no report".to_string(),
        };
        let summary = format!("{} ended a turn without a report", task.id);
        self.signal(Source::Worker, task, SignalKind::WorkerNoReport { reason: one_line(&reason, 300) }, summary)
            .await?;
        Ok(())
    }

    pub(super) fn worker_options(&self, task: &Task, prompt: String) -> StartOptions {
        let mut opts = StartOptions::new(&task.repo, prompt);
        // The agent's own model, else the workers' default.
        opts.model = self.cfg.agent(&task.backend).and_then(|a| a.model).or_else(|| self.cfg.worker.model.clone());
        opts.output_schema = Some(Report::json_schema());
        opts.append_system_prompt = Some(prompt::WORKER_SYSTEM.into());
        opts.allowed_tools.clone_from(&self.cfg.worker.allowed_tools);
        opts
    }

    pub(super) fn first_prompt(task: &Task) -> String {
        format!("Task: {}\n\n{}", task.title, task.instructions)
    }

    /// Ask the task's worker `text`; if its agent is out of usage, the task waits and is asked
    /// when usage is back.
    pub(super) async fn prompt_worker(&mut self, mut task: Task, text: &str) -> Result<()> {
        task.pending_prompt = (!text.trim().is_empty()).then(|| text.to_string());
        if self.is_out(&task.backend).await? {
            self.store.update_task(&task).await?;
            return self.queue_task(task).await;
        }
        self.send_prompt(task, text).await
    }

    /// Send `text` to the task's worker now: to the live session, or by resuming its session
    /// (after a restart), or by starting fresh if it never got a session id.
    pub(super) async fn send_prompt(&mut self, mut task: Task, text: &str) -> Result<()> {
        let result = if self.pool.is_live(task.id) {
            self.pool.prompt(task.id, text).await
        } else {
            let (resume, prompt) = match &task.native_session_id {
                Some(id) => (Some(id.clone()), text.to_string()),
                None if text.trim().is_empty() => (None, Self::first_prompt(&task)),
                None => (None, format!("{}\n\n{text}", Self::first_prompt(&task))),
            };
            let mut opts = self.worker_options(&task, prompt);
            opts.resume = resume;
            self.pool.start(task.id, &task.backend, opts).await
        };
        self.touch(&mut task);
        match result {
            Ok(()) => {
                task.status = TaskStatus::Running;
                task.blocker = None;
            }
            Err(e) => self.fail_task(&mut task, &e),
        }
        self.store.update_task(&task).await?;
        self.task_card(&task, None).await
    }

    /// The cards rules put up for a task, called whenever its state changes: done (with its
    /// proof), blocked, failed. Each change shows the card again, even if you dismissed an earlier
    /// one; a task that's moving again takes its blocked or failed card away.
    pub(super) async fn task_card(&mut self, task: &Task, report: Option<&Report>) -> Result<()> {
        let now = self.now();
        // The worker's own checks, facts and next steps, when it reported them.
        let mut checks = report.map(|r| r.checks.clone()).unwrap_or_default();
        let mut facts = report.map(|r| r.facts.clone()).unwrap_or_default();
        let mut actions = report.map(|r| r.next.clone()).unwrap_or_default();
        if matches!(task.status, TaskStatus::Blocked | TaskStatus::Failed) {
            // Carrying on comes first; the worker's own suggestions after.
            actions.splice(0..0, self.continue_steps(task).await?);
        }
        let mut links = vec![];
        let (state, tone, priority, title, body) = match task.status {
            TaskStatus::Done => {
                match &task.proof {
                    Some(p) if is_link(p) => links.push(p.clone()),
                    // Proof as text: one check, with the whole text as its evidence.
                    Some(p) if checks.is_empty() => checks.push(Check {
                        name: "proof".into(),
                        status: CheckStatus::Pass,
                        summary: Some(one_line(p, 100)),
                        detail: (p.chars().count() > 100 || p.contains('\n')).then(|| p.clone()),
                        url: None,
                    }),
                    Some(_) => {}
                    None if checks.is_empty() => {
                        facts.push(Fact {
                            label: "proof".into(),
                            value: "none given".into(),
                            tone: Some(FactTone::Warn),
                        });
                    }
                    None => {}
                }
                let tone = if task.unverified { CardTone::Info } else { CardTone::Done };
                ("done", tone, Priority::P2, task.title.clone(), task.summary.clone())
            }
            TaskStatus::Blocked => {
                ("blocked", CardTone::Alert, Priority::P1, format!("{}: blocked", task.title), task.blocker.clone())
            }
            TaskStatus::Failed => {
                ("failed", CardTone::Alert, Priority::P1, format!("{}: failed", task.title), task.blocker.clone())
            }
            _ => return self.clear_task_alerts(task).await,
        };
        // Side work ranks a step below main work.
        let priority = if self.cfg.is_side_project(&task.repo) { priority.lower() } else { priority };
        // The repo's project; or, for work run in a whole code folder, the project it names.
        let project = match crate::projects::project_name(&task.repo) {
            Some(p) => Some(p),
            None => {
                let rest = format!(
                    "{} {} {}",
                    task.summary.as_deref().unwrap_or_default(),
                    task.proof.as_deref().unwrap_or_default(),
                    links.join(" ")
                );
                crate::projects::named_in(&task.title, &rest, &self.project_names())
            }
        };
        let github = crate::refs::github_repo(&task.repo);
        // The PRs and issues it's about: what the worker named, its proof, its title.
        let mut refs = vec![];
        let named = report.map(|r| r.refs.join(" ")).unwrap_or_default();
        let proof = task.proof.clone().unwrap_or_default();
        for r in crate::refs::find(&format!("{named} {proof} {} {}", links.join(" "), task.title), github.as_deref()) {
            crate::refs::add(&mut refs, r);
        }
        // A follow-up in another project is a card of its own, saying where it came from.
        let (own, elsewhere): (Vec<NextStep>, Vec<NextStep>) =
            actions.into_iter().partition(|a| a.continue_on.is_some() || self.step_project(a, &project).is_none());
        for step in elsewhere {
            self.finding_card(task, step).await?;
        }
        let card = NewCard {
            key: Some(format!("task:{}:{state}", task.id)),
            title,
            body,
            tone,
            task_id: Some(task.id),
            situation_id: Some(task.situation_id),
            priority,
            links,
            checks,
            facts,
            actions: own,
            visual: None,
            signal_id: None,
            keep: false,
            project,
            refs,
            origin: None,
            by: CardBy::Rule,
        };
        self.store.show_card(&card, now).await?;
        if task.status == TaskStatus::Done { self.clear_task_alerts(task).await } else { Ok(()) }
    }

    /// The project a next step is in, when it isn't `own` (the card's): its repo path or name,
    /// or the repo of the PR or issue it links to.
    fn step_project(&self, step: &NextStep, own: &Option<String>) -> Option<String> {
        let named = step
            .project
            .as_deref()
            .filter(|p| !p.trim().is_empty())
            .map(|p| crate::projects::project_name(p).unwrap_or_else(|| crate::projects::repo_name(p)));
        let linked = step
            .url
            .as_deref()
            .and_then(|u| crate::refs::find(u, None).into_iter().next())
            .and_then(|r| r.repo)
            .map(|r| crate::projects::repo_name(&r));
        named.or(linked).filter(|p| own.as_ref() != Some(p))
    }

    /// A follow-up a worker suggested in another project: its own card, in that project, saying
    /// which work it came up in. Shown once: dismissing it puts it away for good.
    async fn finding_card(&mut self, task: &Task, step: NextStep) -> Result<()> {
        let project = self.step_project(&step, &None);
        let side = project.as_deref().is_some_and(|p| self.cfg.is_side_project(p));
        let mut refs = vec![];
        for r in crate::refs::find(step.url.as_deref().unwrap_or_default(), None) {
            crate::refs::add(&mut refs, r);
        }
        let label: String =
            step.label.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
        let card = NewCard {
            key: Some(format!("task:{}:next:{label}", task.id)),
            title: step.label.clone(),
            body: step.detail.clone(),
            tone: CardTone::Info,
            task_id: Some(task.id),
            situation_id: Some(task.situation_id),
            priority: if side { Priority::P3 } else { Priority::P2 },
            links: vec![],
            checks: vec![],
            facts: vec![],
            actions: vec![step],
            visual: None,
            signal_id: None,
            keep: false,
            project,
            refs,
            origin: Some(task.title.clone()),
            by: CardBy::Rule,
        };
        self.store.ensure_card(&card, self.now()).await?;
        Ok(())
    }

    async fn clear_task_alerts(&mut self, task: &Task) -> Result<()> {
        for state in ["blocked", "failed"] {
            self.store.dismiss_card_key(&format!("task:{}:{state}", task.id), self.now()).await?;
        }
        Ok(())
    }

    pub(super) fn fail_task(&mut self, task: &mut Task, e: &AgentError) {
        task.status = TaskStatus::Failed;
        task.blocker = Some(format!("couldn't reach the worker: {}", error_chain(e)));
        self.notify(Priority::P1, format!("{} failed: {}", task.id, one_line(&task.title, 60)), e.to_string());
    }
}

/// A proof that's a link (a PR, a CI run) rather than a command and its result.
fn is_link(proof: &str) -> bool {
    let p = proof.trim();
    (p.starts_with("https://") || p.starts_with("http://")) && !p.contains(char::is_whitespace)
}

/// An error and its causes, on one line.
pub(super) fn error_chain(e: &dyn std::error::Error) -> String {
    let mut out = e.to_string();
    let mut source = e.source();
    while let Some(s) = source {
        out.push_str(": ");
        out.push_str(&s.to_string());
        source = s.source();
    }
    out
}
