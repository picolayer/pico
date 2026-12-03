//! The model step: build the request from the store, call the model, and execute the tool calls
//! it makes, refusing any the step isn't allowed (enforced here, not by the prompt).

use super::{Core, CoreError, Result, Trigger};
use crate::model::{Action, LeadRequest, all_tools, tools};
use crate::prompt::{self, Context};
use monism_protocol::{DecisionKind, Priority, SituationStatus, one_line};
use monism_store::{NewDecision, NewTask};
use serde_json::json;

impl Core {
    pub(super) async fn lead_step(&mut self, t: &Trigger, context: Context<'_>) -> Result<()> {
        let s = &t.signal;
        let trusted = s.source.is_trusted();
        let recommending = matches!(context, Context::Recommend { .. });
        let tools: Vec<_> = all_tools()
            .into_iter()
            .filter(|spec| trusted || !tools::ACTING.contains(&spec.name.as_str()))
            .filter(|spec| (spec.name == tools::RECOMMEND) == recommending || spec.name == tools::UPDATE_SITUATION)
            .collect();
        let message = match context {
            Context::Message(text) => Some(text.to_string()),
            _ => None,
        };
        let text = prompt::context(&self.store, self.now(), &self.cfg, &context).await?;
        let req = LeadRequest { system: prompt::LEAD_SYSTEM.into(), context: text, tools, message };
        let allowed: Vec<String> = req.tools.iter().map(|t| t.name.clone()).collect();

        let started = std::time::Instant::now();
        let stepped = self.model.step(&req).await;
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let response = match stepped {
            Ok(r) => r,
            Err(e) => {
                let entry = json!({"signal": s.id, "trigger": context.name(), "error": super::workers::error_chain(&e), "ms": ms});
                self.store.append_log(self.now(), "lead_error", s.task_id, &entry).await?;
                let saved =
                    if message_triggered(&context) { " Your message is saved; say it again to retry." } else { "" };
                self.store
                    .insert_message(&format!("I couldn't reach the model: {e}.{saved}"), Some(s.id), self.now())
                    .await?;
                return Ok(());
            }
        };
        // Everything needed to replay or judge the step: what the model saw and what it did.
        let entry = json!({
            "signal": s.id,
            "trigger": context.name(),
            "tools": allowed,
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
        for call in response.calls {
            if !allowed.contains(&call.name) {
                // An untrusted step can't act, whatever the model says.
                let entry = json!({"signal": s.id, "source": s.source, "call": call});
                self.store.append_log(self.now(), "refused_tool", s.task_id, &entry).await?;
                continue;
            }
            let result = match Action::parse(&call) {
                Ok(action) => self.execute(action, t).await,
                Err(source) => Err(CoreError::BadToolCall { tool: call.name.clone(), source }),
            };
            if let Err(e) = result {
                let text = format!("Couldn't {}: {e}", call.name.replace('_', " "));
                self.store.insert_message(&text, Some(s.id), self.now()).await?;
            }
        }
        Ok(())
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
