//! Worker events in (turned into signals or task updates), prompts out.

use super::{Core, Result};
use crate::pool::WorkerEvent;
use crate::prompt;
use monism_agents::{AgentError, StartOptions};
use monism_protocol::{NewSignal, Priority, Report, Signal, SignalKind, Source, Task, TaskId, TaskStatus, one_line};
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
        for (task_id, ev) in events {
            if let WorkerEvent::Activity(_) = &ev {
                let entry = serde_json::json!({"task": task_id, "event": ev});
                self.store.append_log(self.now(), "worker_event", Some(task_id), &entry).await?;
                active.insert(task_id);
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
                    self.store.update_task(&task).await?;
                    if task.status.is_open() {
                        self.signal_turn_end(&task, end).await?;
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
        opts.model.clone_from(&self.cfg.worker.model);
        opts.output_schema = Some(Report::json_schema());
        opts.append_system_prompt = Some(prompt::WORKER_SYSTEM.into());
        opts.allowed_tools.clone_from(&self.cfg.worker.allowed_tools);
        opts
    }

    pub(super) fn first_prompt(task: &Task) -> String {
        format!("Task: {}\n\n{}", task.title, task.instructions)
    }

    /// Send `text` to the task's worker: to the live session, or by resuming its session (after a
    /// restart), or by starting fresh if it never got a session id.
    pub(super) async fn prompt_worker(&mut self, mut task: Task, text: &str) -> Result<()> {
        let result = if self.pool.is_live(task.id) {
            self.pool.prompt(task.id, text).await
        } else {
            let (resume, prompt) = match &task.native_session_id {
                Some(id) => (Some(id.clone()), text.to_string()),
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
        Ok(())
    }

    pub(super) fn fail_task(&mut self, task: &mut Task, e: &AgentError) {
        task.status = TaskStatus::Failed;
        task.blocker = Some(format!("couldn't reach the worker: {}", error_chain(e)));
        self.notify(Priority::P1, format!("{} failed: {}", task.id, one_line(&task.title, 60)), e.to_string());
    }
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
