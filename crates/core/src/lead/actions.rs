//! The model step: build the request from the store, call the model, and execute the tool calls
//! it makes, refusing any the step isn't allowed (enforced here, not by the prompt).

use super::{Core, CoreError, Result, Trigger};
use crate::model::{Action, LeadRequest, all_tools, tools};
use crate::prompt::{self, Context};
use monism_protocol::{DecisionKind, Priority, SituationStatus, one_line};
use monism_store::{NewDecision, NewTask};
use serde_json::json;

/// How many times a step is tried when its actions fail.
const LEAD_ATTEMPTS: usize = 2;

/// What one attempt at a step did.
#[derive(Debug, Default)]
struct Attempt {
    /// Actions that worked, e.g. "start worker".
    done: Vec<String>,
    /// "start worker: no repo given ...".
    failures: Vec<String>,
    /// Replies the model wrote, held until the actions succeed.
    replies: Vec<String>,
}

impl Attempt {
    /// Shown to the model on the next attempt, after the usual context.
    fn retry_note(&self) -> String {
        let mut out = String::from("\nYOUR LAST ATTEMPT AT THIS FAILED\n");
        for f in &self.failures {
            out.push_str(&format!("- failed: {f}\n"));
        }
        for d in &self.done {
            out.push_str(&format!("- already done, don't repeat: {d}\n"));
        }
        out.push_str("Nothing you replied was shown. Act again (differently), or tell the user what you need.\n");
        out
    }
}

impl Core {
    /// One model step for trigger `t`. Actions run in order; replies are held back until they
    /// have all succeeded, since the model wrote them assuming they would. If one fails, the
    /// step is tried once more with the failure in front of the model, and the held replies are
    /// dropped; if that fails too, you get the errors.
    pub(super) async fn lead_step(&mut self, t: &Trigger, context: Context<'_>) -> Result<()> {
        let mut last_attempt: Option<Attempt> = None;
        for attempt in 0..LEAD_ATTEMPTS {
            let Some(outcome) = self.lead_attempt(t, &context, attempt, last_attempt.as_ref()).await? else {
                return Ok(()); // the model couldn't be reached; you've been told
            };
            if outcome.failures.is_empty() {
                for text in outcome.replies {
                    self.store.insert_message(&text, Some(t.signal.id), self.now()).await?;
                }
                return Ok(());
            }
            let entry = json!({
                "signal": t.signal.id,
                "attempt": attempt,
                "failures": outcome.failures,
                "dropped_replies": outcome.replies,
            });
            self.store.append_log(self.now(), "lead_actions_failed", t.signal.task_id, &entry).await?;
            last_attempt = Some(outcome);
        }
        for failure in last_attempt.map(|a| a.failures).unwrap_or_default() {
            self.store.insert_message(&format!("Couldn't {failure}"), Some(t.signal.id), self.now()).await?;
        }
        Ok(())
    }

    /// Ask the model once and run what it decides, except replies, which come back to the caller.
    /// `None` if the model couldn't be reached.
    async fn lead_attempt(
        &mut self,
        t: &Trigger,
        context: &Context<'_>,
        attempt: usize,
        previous: Option<&Attempt>,
    ) -> Result<Option<Attempt>> {
        let s = &t.signal;
        let trusted = s.source.is_trusted();
        let recommending = matches!(context, Context::Recommend { .. });
        let tools: Vec<_> = all_tools()
            .into_iter()
            .filter(|spec| trusted || !tools::ACTING.contains(&spec.name.as_str()))
            .filter(|spec| (spec.name == tools::RECOMMEND) == recommending || spec.name == tools::UPDATE_SITUATION)
            .collect();
        let message = match context {
            Context::Message(text) => Some((*text).to_string()),
            _ => None,
        };
        let projects = self.projects.get().to_vec();
        let mut text = prompt::context(&self.store, self.now(), &self.cfg, &projects, context).await?;
        if let Some(previous) = previous {
            text.push_str(&previous.retry_note());
        }
        // Only steps you started may look at your files: a worker's text could ask for anything.
        let req =
            LeadRequest { system: prompt::LEAD_SYSTEM.into(), context: text, tools, message, may_read_files: trusted };
        let allowed: Vec<String> = req.tools.iter().map(|t| t.name.clone()).collect();

        let started = std::time::Instant::now();
        let stepped = self.model.step(&req).await;
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let response = match stepped {
            Ok(r) => r,
            Err(e) => {
                let entry = json!({"signal": s.id, "trigger": context.name(), "attempt": attempt, "error": super::workers::error_chain(&e), "ms": ms});
                self.store.append_log(self.now(), "lead_error", s.task_id, &entry).await?;
                let saved =
                    if message_triggered(context) { " Your message is saved; say it again to retry." } else { "" };
                self.store
                    .insert_message(&format!("I couldn't reach the model: {e}.{saved}"), Some(s.id), self.now())
                    .await?;
                return Ok(None);
            }
        };
        // Everything needed to replay or judge the step: what the model saw and what it did.
        let entry = json!({
            "signal": s.id,
            "trigger": context.name(),
            "attempt": attempt,
            "tools": allowed,
            "may_read_files": req.may_read_files,
            "message": req.message,
            "context": req.context,
            "calls": response.calls,
            "text": response.text,
            "model": response.model,
            "stop_reason": response.stop_reason,
            "usage": response.usage,
            "cost_usd": response.cost_usd,
            "ms": ms,
        });
        self.store.append_log(self.now(), "lead_step", s.task_id, &entry).await?;

        let mut outcome = Attempt::default();
        for call in response.calls {
            if !allowed.contains(&call.name) {
                // An untrusted step can't act, whatever the model says.
                let entry = json!({"signal": s.id, "source": s.source, "call": call});
                self.store.append_log(self.now(), "refused_tool", s.task_id, &entry).await?;
                continue;
            }
            let what = call.name.replace('_', " ");
            match Action::parse(&call) {
                Ok(Action::Reply(r)) => outcome.replies.push(r.text),
                Ok(action) => match self.execute(action, t).await {
                    Ok(()) => outcome.done.push(what),
                    Err(e) => outcome.failures.push(format!("{what}: {e}")),
                },
                Err(source) => {
                    outcome
                        .failures
                        .push(format!("{what}: {}", CoreError::BadToolCall { tool: call.name.clone(), source }));
                }
            }
        }
        Ok(Some(outcome))
    }

    async fn execute(&mut self, action: Action, t: &Trigger) -> Result<()> {
        let s = &t.signal;
        let now = self.now();
        match action {
            Action::StartWorker(a) => {
                let repo = a
                    .repo
                    .filter(|r| !r.trim().is_empty())
                    .or_else(|| self.cfg.default_repo.clone())
                    .ok_or_else(|| CoreError::Invalid("no repo given and no default_repo configured".into()))?;
                let situation = match a.situation_id {
                    Some(id) => self.store.situation(id).await?,
                    None => self.store.insert_situation(&a.title, Priority::P2, now).await?,
                };
                let backend = self.cfg.worker.backend.clone();
                let new = NewTask {
                    situation_id: situation.id,
                    title: a.title,
                    repo,
                    instructions: a.instructions,
                    backend: backend.clone(),
                };
                let mut task = self.store.insert_task(&new, now).await?;
                let opts = self.worker_options(&task, Self::first_prompt(&task));
                if let Err(e) = self.pool.start(task.id, &backend, opts).await {
                    self.fail_task(&mut task, &e);
                    self.store.update_task(&task).await?;
                }
            }
            Action::MessageWorker(a) => {
                let task = self.store.task(a.task_id).await?;
                if !task.status.is_open() {
                    return Err(CoreError::Invalid(format!("{} is {}", task.id, task.status)));
                }
                self.prompt_worker(task, &a.text).await?;
            }
            Action::StopWorker(a) => {
                let mut task = self.store.task(a.task_id).await?;
                self.pool.stop(task.id).await;
                task.status = monism_protocol::TaskStatus::Stopped;
                task.updated_at = now;
                self.store.update_task(&task).await?;
            }
            Action::AskUser(a) => {
                if a.options.len() < 2 {
                    return Err(CoreError::Invalid("a question needs at least two options".into()));
                }
                let recommendation = a.recommendation.filter(|r| a.options.contains(r));
                let card = NewDecision {
                    task_id: s.task_id,
                    situation_id: a.situation_id.or(s.situation_id),
                    kind: DecisionKind::LeadQuestion,
                    question: a.question.clone(),
                    options: a.options,
                    recommendation,
                    recommendation_reason: a.reason,
                    scope: monism_protocol::Scope::Once,
                    priority: Priority::P1,
                };
                let d = self.store.insert_decision(&card, now).await?;
                self.notify(Priority::P1, format!("{}: {}", d.id, one_line(&a.question, 80)), String::new());
            }
            Action::Reply(a) => {
                self.store.insert_message(&a.text, Some(s.id), now).await?;
            }
            Action::UpdateSituation(a) => {
                let mut sit = self.store.situation(a.situation_id).await?;
                if let Some(title) = a.title {
                    sit.title = title;
                }
                if let Some(understanding) = a.understanding {
                    sit.understanding = understanding;
                }
                if a.resolved == Some(true) {
                    sit.status = SituationStatus::Resolved;
                }
                sit.updated_at = now;
                self.store.update_situation(&sit).await?;
            }
            Action::Recommend(a) => {
                let d = self.store.decision(a.decision_id).await?;
                if !d.options.contains(&a.option) {
                    return Err(CoreError::Invalid(format!("{:?} is not an option of {}", a.option, d.id)));
                }
                self.store.set_recommendation(d.id, &a.option, Some(&a.reason)).await?;
            }
        }
        Ok(())
    }
}

fn message_triggered(context: &Context<'_>) -> bool {
    matches!(context, Context::Message(_))
}
