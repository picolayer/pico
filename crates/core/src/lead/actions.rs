//! The model step: build the request from the store, call the model, and execute the tool calls
//! it makes, refusing any the step isn't allowed (enforced here, not by the prompt).

use super::{Core, CoreError, Result, Trigger};
use crate::model::{Action, LeadRequest, Progress, Reply, ToolUsed, all_tools, tools};
use crate::prompt::{self, Context};
use pico_protocol::{
    ActivityKind, CardBy, CardTone, DecisionKind, Priority, ReplyDraft, SignalKind, SituationStatus, SlackWhy, one_line,
};
use pico_store::{NewCard, NewDecision, NewTask};
use serde_json::json;

/// What a tool the model used means, for the panel: reading which file, searching for what.
fn describe_tool(tool: &ToolUsed) -> (ActivityKind, Option<String>) {
    let field = |k: &str| tool.input.get(k).and_then(serde_json::Value::as_str).map(str::to_string);
    match tool.name.as_str() {
        "Read" => (ActivityKind::Reading, field("file_path")),
        "Glob" | "Grep" => (ActivityKind::Searching, field("pattern")),
        "LS" => (ActivityKind::Searching, field("path")),
        _ => (ActivityKind::Thinking, Some(tool.name.clone())),
    }
}

/// Longest reply shown as a line above your prompt; longer ones become cards.
const SHORT_REPLY: usize = 120;

/// A card's title and body from reply text: the first sentence (or the whole text, if short) as
/// the title, the rest as the body.
fn headline(text: &str) -> (String, Option<String>) {
    let text = text.trim();
    if text.chars().count() <= 90 {
        return (text.to_string(), None);
    }
    let cut = text.find(". ").map_or(text.len(), |i| i + 1);
    let (first, rest) = text.split_at(cut);
    let rest = rest.trim();
    if first.chars().count() <= 90 {
        return (first.to_string(), (!rest.is_empty()).then(|| rest.to_string()));
    }
    // A long first sentence: the title is its start, up to a word, and the body carries on from
    // there, so nothing is lost.
    let limit = first.char_indices().nth(85).map_or(first.len(), |(i, _)| i);
    let at = first[..limit].rfind(' ').filter(|&i| i > 40).unwrap_or(limit);
    let (start, more) = first.split_at(at);
    let body = format!("…{}{}{rest}", more.trim(), if rest.is_empty() { "" } else { " " });
    (format!("{}…", start.trim_end()), Some(body))
}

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
    replies: Vec<Reply>,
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
        let stepped = self.lead_step_attempts(t, context).await;
        self.activity.clear();
        stepped
    }

    async fn lead_step_attempts(&mut self, t: &Trigger, context: Context<'_>) -> Result<()> {
        let mut last_attempt: Option<Attempt> = None;
        for attempt in 0..LEAD_ATTEMPTS {
            let Some(outcome) = self.lead_attempt(t, &context, attempt, last_attempt.as_ref()).await? else {
                return Ok(()); // the model couldn't be reached; you've been told
            };
            if outcome.failures.is_empty() {
                for r in outcome.replies {
                    self.post_reply(r, &t.signal).await?;
                }
                return Ok(());
            }
            let entry = json!({
                "signal": t.signal.id,
                "attempt": attempt,
                "failures": outcome.failures,
                "dropped_replies": outcome.replies.iter().map(|r| &r.text).collect::<Vec<_>>(),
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
        // Drafting a reply is only for a Slack message.
        let slack = matches!(context, Context::Slack(m) if m.why != SlackWhy::Mine);
        let tools: Vec<_> = all_tools()
            .into_iter()
            .filter(|spec| trusted || !tools::ACTING.contains(&spec.name.as_str()))
            .filter(|spec| (spec.name == tools::RECOMMEND) == recommending || spec.name == tools::UPDATE_SITUATION)
            .filter(|spec| spec.name != tools::DRAFT_REPLY || slack)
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
        // Say what's happening: thinking, then whatever the model reports doing (reading a file).
        let kind = if previous.is_some() { ActivityKind::Retrying } else { ActivityKind::Thinking };
        self.activity.set(s.id, kind, None, self.now());
        let (activity, clock, signal) = (self.activity.clone(), self.clock.clone(), s.id);
        let progress = Progress::new(move |tool| {
            let (kind, detail) = describe_tool(&tool);
            activity.set(signal, kind, detail, clock.now());
        });
        // Only steps you started may look at your files: a worker's text could ask for anything.
        // Images that came with a Slack message: looked at, whoever sent them (they can't act).
        let images = match context {
            Context::Slack(m) => m.files.iter().filter_map(|f| f.path.as_ref().map(std::path::PathBuf::from)).collect(),
            _ => vec![],
        };
        let req = LeadRequest {
            system: prompt::LEAD_SYSTEM.into(),
            context: text,
            tools,
            message,
            may_read_files: trusted,
            images,
            progress,
        };
        let allowed: Vec<String> = req.tools.iter().map(|t| t.name.clone()).collect();

        let started = std::time::Instant::now();
        let stepped = self.model.step(&req).await;
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let response = match stepped {
            Ok(r) => r,
            Err(crate::model::ModelError::UsageLimit(limit)) => {
                let entry = json!({"signal": s.id, "trigger": context.name(), "out_of_usage": limit.message, "ms": ms});
                self.store.append_log(self.now(), "lead_error", s.task_id, &entry).await?;
                return Err(CoreError::OutOfUsage(limit));
            }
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
        // What the model did; in developer mode, everything needed to replay or judge the step
        // (what it saw, often tens of KB).
        let developer = self.developer.on();
        let entry = json!({
            "signal": s.id,
            "trigger": context.name(),
            "attempt": attempt,
            "tools": allowed,
            "may_read_files": req.may_read_files,
            "message": if developer { req.message.clone() } else { None },
            "context": if developer { Some(&req.context) } else { None },
            "context_chars": req.context.chars().count(),
            "calls": response.calls,
            "text": response.text,
            "model": response.model,
            "stop_reason": response.stop_reason,
            "usage": response.usage,
            "cost_usd": response.cost_usd,
            "spent": response.spent,
            "account": response.account,
            "ms": ms,
        });
        self.store.append_log(self.now(), "lead_step", s.task_id, &entry).await?;
        if let Some(spent) = &response.spent {
            let of = pico_store::UsageOf {
                who: "lead".into(),
                agent: response.account.clone(),
                task_id: s.task_id,
                signal_id: Some(s.id),
                step: context.name().into(),
                context_chars: Some(u64::try_from(req.context.len() + req.system.len()).unwrap_or(u64::MAX)),
                system1: Some(crate::spend::system1(response.calls.iter().map(|c| c.name.as_str()))),
            };
            let spent = pico_protocol::StepUse { duration_ms: spent.duration_ms.or(Some(ms)), ..spent.clone() };
            self.store.record_usage(&of, &spent, self.now()).await?;
        }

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
                Ok(Action::Reply(r)) => outcome.replies.push(r),
                Ok(action @ (Action::StartWorker(_) | Action::ShowCard(_) | Action::AskUser(_))) => {
                    let (kind, detail) = match &action {
                        Action::StartWorker(a) => (ActivityKind::HandingOff, Some(a.title.clone())),
                        Action::ShowCard(a) => (ActivityKind::Carding, Some(a.title.clone())),
                        _ => (ActivityKind::Asking, None),
                    };
                    self.activity.set(s.id, kind, detail, self.now());
                    match self.execute(action, t).await {
                        Ok(()) => outcome.done.push(what),
                        Err(e) => outcome.failures.push(format!("{what}: {e}")),
                    }
                }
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

    /// Say a reply: short ones above your prompt; anything with substance (a visual, more than a
    /// short sentence) as a card that answers your message, where it has room and stays.
    async fn post_reply(&mut self, r: Reply, s: &pico_protocol::Signal) -> Result<()> {
        if r.visual.is_none() && r.text.chars().count() <= SHORT_REPLY {
            self.store.insert_reply(&r.text, None, Some(s.id), self.now()).await?;
            return Ok(());
        }
        let (title, body) = headline(&r.text);
        let project = self.project_of(s.task_id).await?;
        let card = NewCard {
            key: None,
            title,
            body,
            tone: CardTone::Info,
            task_id: s.task_id,
            situation_id: s.situation_id,
            priority: Priority::P2,
            links: vec![],
            checks: vec![],
            facts: vec![],
            actions: vec![],
            visual: r.visual,
            signal_id: Some(s.id),
            keep: false,
            project,
            refs: vec![],
            origin: None,
            reply: None,
            artifacts: vec![],
            by: CardBy::Lead,
        };
        self.store.show_card(&card, self.now()).await?;
        Ok(())
    }

    /// The project of `task`, by its repo's name.
    async fn project_of(&self, task: Option<pico_protocol::TaskId>) -> Result<Option<String>> {
        match task {
            Some(id) => Ok(crate::projects::project_name(&self.store.task(id).await?.repo)),
            None => Ok(None),
        }
    }

    /// A message from a source you treat as adversarial (`who`): a card in quarantine with its
    /// words as text, and no model call, draft or action.
    pub(super) async fn quarantine_message(
        &mut self,
        t: &Trigger,
        m: &pico_protocol::SlackMessage,
        who: &str,
    ) -> Result<()> {
        let card = NewCard {
            key: Some(format!("slack:{}:{}", m.channel, m.ts)),
            title: one_line(&format!("{}: {}", m.from, m.text), 160),
            body: Some(format!("{who} is treated as adversarial: shown here, never read by the lead or acted on.")),
            tone: CardTone::Alert,
            task_id: None,
            situation_id: t.signal.situation_id,
            priority: Priority::P3,
            links: vec![],
            checks: vec![],
            facts: vec![],
            actions: vec![],
            visual: None,
            signal_id: Some(t.signal.id),
            keep: false,
            project: None,
            refs: vec![],
            origin: None,
            reply: None,
            artifacts: vec![],
            by: CardBy::Rule,
        };
        let shown = self.store.show_card(&card, self.now()).await?;
        self.quarantine(shown.id, &format!("{who} is treated as adversarial")).await
    }

    /// Card `id` looks like an attack (`why`): it goes to quarantine.
    pub(super) async fn quarantine(&mut self, id: pico_protocol::CardId, why: &str) -> Result<()> {
        let card = self.store.set_card_danger(id, Some(&one_line(why, 160)), self.now()).await?;
        let entry = json!({"card": card.id, "title": card.title, "danger": card.danger});
        self.store.append_log(self.now(), "quarantined", card.task_id, &entry).await?;
        Ok(())
    }

    /// The PRs and issues `texts` name, each once, in order: a bare `#123` or `GH-123` is in
    /// `repo` (`owner/name` on GitHub), else in the GitHub repo of `project`.
    fn refs_in(
        &mut self,
        texts: &[String],
        project: Option<&str>,
        repo: Option<String>,
    ) -> Vec<pico_protocol::WorkRef> {
        let repo = repo.or_else(|| {
            let path = self.repo_of_project(project?)?;
            crate::refs::github_repo(&path)
        });
        let mut refs = vec![];
        for r in crate::refs::find(&texts.join("\n"), repo.as_deref()) {
            crate::refs::add(&mut refs, r);
        }
        refs
    }

    /// Record a task and start its worker. A worker that can't start fails the task (with its card);
    /// one whose agent is out of usage waits for it.
    /// It goes on the agent it was meant for if that one may take it and has usage for it, else
    /// on another that does (see [`Core::pick_agent`]).
    pub(super) async fn start_task(&mut self, new: &NewTask, checkout: super::Checkout) -> Result<pico_protocol::Task> {
        let work = self.work(new.situation_id, &new.repo, new.context.as_deref()).await?;
        let backend = self.pick_agent(&new.backend, &work).await?;
        if backend != new.backend {
            let entry = json!({"title": new.title, "from": new.backend, "to": backend});
            self.store.append_log(self.now(), "agent_picked", None, &entry).await?;
        }
        let new = NewTask { backend, ..new.clone() };
        let mut task = self.store.insert_task(&new, self.now()).await?;
        self.give_worktree(&mut task, checkout).await?;
        // In your checkout, one at a time.
        if let Some(holder) = self.checkout_holder(&task).await? {
            self.wait_for_checkout(task.clone(), holder).await?;
            return Ok(self.store.task(task.id).await?);
        }
        if self.must_wait(&task).await? {
            self.queue_task(task.clone()).await?;
            return Ok(self.store.task(task.id).await?);
        }
        let learned = crate::learned::for_others(&self.store).await?;
        let zone = crate::zone::load(&self.store).await?;
        let models = crate::models::load(&self.store).await?;
        let opts = self.worker_options(&task, Self::first_prompt(&task), learned.as_deref(), &zone, &models);
        if let Err(e) = self.launch(&task, opts).await {
            self.fail_task(&mut task, &e);
            self.store.update_task(&task).await?;
            self.task_card(&task, None).await?;
        }
        Ok(task)
    }

    async fn execute(&mut self, action: Action, t: &Trigger) -> Result<()> {
        let s = &t.signal;
        let now = self.now();
        match action {
            Action::StartWorker(a) => {
                // Carrying on with a finished task's change: in its worktree, in its repo.
                let earlier = match a.continue_in {
                    Some(id) => {
                        let t = self.store.task(id).await?;
                        if t.status.is_open() || self.pool.is_live(t.id) {
                            return Err(CoreError::Invalid(format!(
                                "{id} is still going: message_worker it instead of continue_in"
                            )));
                        }
                        Some(t)
                    }
                    None => None,
                };
                let repo = a
                    .repo
                    .filter(|r| !r.trim().is_empty())
                    .or_else(|| earlier.as_ref().map(|t| t.repo.clone()))
                    .or_else(|| self.cfg.default_repo.clone())
                    .ok_or_else(|| CoreError::Invalid("no repo given and no default_repo configured".into()))?;
                // Asked twice: the same work already going in the same repo isn't started again.
                if earlier.is_none()
                    && let Some(going) = self.store.tasks().await?.into_iter().find(|t| {
                        // Going, or waiting its turn or on you; blocked work may be started afresh.
                        matches!(
                            t.status,
                            pico_protocol::TaskStatus::Starting
                                | pico_protocol::TaskStatus::Running
                                | pico_protocol::TaskStatus::Idle
                                | pico_protocol::TaskStatus::Queued
                                | pico_protocol::TaskStatus::AwaitingDecision
                        ) && t.repo == repo
                            && crate::brief::same_words(&t.title, &a.title)
                    })
                {
                    return Err(CoreError::Invalid(format!(
                        "{} \"{}\" is already doing this: don't start it again. Tell the user in a few words \
                         that it's on it (name it by what it does), or message_worker it with what's new",
                        going.id, going.title
                    )));
                }
                let situation = match a.situation_id {
                    Some(id) => self.store.situation(id).await?,
                    None => self.store.insert_situation(&a.title, Priority::P2, now).await?,
                };
                let backend = match a.agent.filter(|a| !a.trim().is_empty()) {
                    Some(name) => {
                        self.cfg.agent(&name).ok_or_else(|| CoreError::Invalid(format!("no agent named {name}")))?.name
                    }
                    None => crate::models::default_agent(&self.cfg, &crate::models::load(&self.store).await?),
                };
                let new = NewTask {
                    situation_id: situation.id,
                    title: a.title,
                    repo,
                    instructions: a.instructions,
                    backend,
                    signal_id: Some(s.id),
                    context: a.context.filter(|c| !c.trim().is_empty()).map(|c| c.trim().to_string()),
                };
                let checkout = match earlier.and_then(|t| t.worktree) {
                    Some(w) => super::Checkout::Reuse(w),
                    None => super::Checkout::asked(a.checkout.as_deref(), a.base),
                };
                self.start_task(&new, checkout).await?;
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
                task.status = pico_protocol::TaskStatus::Stopped;
                task.updated_at = now;
                self.store.update_task(&task).await?;
            }
            Action::AskUser(a) => {
                if a.options.len() < 2 {
                    return Err(CoreError::Invalid("a question needs at least two options".into()));
                }
                let recommendation = a.recommendation.filter(|r| a.options.contains(r));
                let choices = crate::lead::choices_for(&a.options, &a.choices);
                let card = NewDecision {
                    task_id: s.task_id,
                    situation_id: a.situation_id.or(s.situation_id),
                    kind: DecisionKind::LeadQuestion,
                    question: a.question.clone(),
                    context: a.context.filter(|c| !c.trim().is_empty()),
                    options: a.options,
                    choices,
                    recommendation,
                    recommendation_reason: a.reason,
                    scope: pico_protocol::Scope::Once,
                    priority: Priority::P1,
                };
                let d = self.store.insert_decision(&card, now).await?;
                self.notify_decision(&d, "");
            }
            Action::FlagRisk(a) => {
                let harm = one_line(&a.harm, 60);
                let safer = a.safer.filter(|s| !s.trim().is_empty());
                let without = format!("Do it without {harm}");
                let (as_asked, not) = ("Do it as asked".to_string(), "Don't do it".to_string());
                let mut options = vec![];
                let mut choices = vec![];
                if let Some(safer) = &safer {
                    options.push(without.clone());
                    choices.push(pico_protocol::Choice {
                        option: without.clone(),
                        does: one_line(safer, 200),
                        pros: vec!["gets the rest done".into(), format!("leaves out {harm}")],
                        cons: vec![],
                        one_way: false,
                    });
                }
                options.push(as_asked.clone());
                choices.push(pico_protocol::Choice {
                    option: as_asked.clone(),
                    does: one_line(&a.request, 200),
                    pros: vec!["exactly what was asked".into()],
                    cons: vec![format!("includes {harm}")],
                    one_way: true,
                });
                options.push(not.clone());
                choices.push(pico_protocol::Choice {
                    option: not.clone(),
                    does: "Nothing is done.".into(),
                    pros: vec!["no risk".into()],
                    cons: vec!["the request isn't done".into()],
                    one_way: false,
                });
                let card = NewDecision {
                    task_id: s.task_id,
                    situation_id: s.situation_id,
                    kind: DecisionKind::LeadQuestion,
                    question: format!("Held: {}?", one_line(&a.request, 90).trim_end_matches(['.', '?'])),
                    context: Some(format!(
                        "{} Nothing was done. Or say how to change it (Ask about this…).",
                        one_line(&a.why, 300)
                    )),
                    recommendation_reason: Some(
                        if safer.is_some() {
                            "it leaves out what could do harm"
                        } else {
                            "nothing of it is safe as asked"
                        }
                        .into(),
                    ),
                    recommendation: Some(if safer.is_some() { without } else { not }),
                    options,
                    choices,
                    scope: pico_protocol::Scope::Once,
                    priority: Priority::P1,
                };
                let d = self.store.insert_decision(&card, now).await?;
                self.store
                    .append_log(now, "risk_flagged", s.task_id, &json!({ "decision": d.id, "why": a.why }))
                    .await?;
                self.notify_decision(&d, &format!("Held: {}", one_line(&a.request, 70)));
            }
            Action::Reply(a) => self.post_reply(a, s).await?,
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
            Action::ShowCard(a) => {
                let task_id = a.task_id.or(s.task_id);
                let naming = crate::projects::Naming::load(&self.store).await?;
                let learned = match &s.kind {
                    SignalKind::SlackMessage { message: m } => {
                        naming.place(&format!("slack:{}", m.channel)).map(str::to_string)
                    }
                    _ => None,
                };
                let known = self.project_names();
                // Slack is where it came from, which the card shows; not a project.
                let guess = a.project.filter(|p| !p.trim().is_empty() && !crate::projects::is_source(p, &known));
                let project = match (learned, guess) {
                    (Some(p), _) => Some(p),
                    (None, Some(p)) => Some(naming.name(&one_line(&p, 40), &known)),
                    (None, None) => self.project_of(task_id).await?,
                };
                let github = match task_id {
                    Some(id) => crate::refs::github_repo(&self.store.task(id).await?.repo),
                    None => None,
                };
                let mut named = vec![a.refs.join(" "), a.links.join(" ")];
                // A card about a Slack message: also what it and its thread name (a PR's post).
                if let SignalKind::SlackMessage { message: m } = &s.kind {
                    named.extend([a.title.clone(), a.body.clone().unwrap_or_default()]);
                    named.extend(a.actions.iter().filter_map(|x| x.url.clone()));
                    named.push(m.text.clone());
                    named.extend(m.earlier.iter().cloned());
                }
                let refs = self.refs_in(&named, project.as_deref(), github);
                let card = NewCard {
                    key: None,
                    title: one_line(&a.title, 160),
                    body: a.body.filter(|b| !b.trim().is_empty()),
                    tone: a.tone.unwrap_or(CardTone::Info),
                    task_id,
                    situation_id: a.situation_id.or(s.situation_id),
                    priority: a.priority.unwrap_or(Priority::P2),
                    links: a.links,
                    checks: vec![],
                    facts: a.facts,
                    actions: a.actions,
                    visual: a.visual,
                    signal_id: Some(s.id),
                    keep: a.keep,
                    project,
                    refs,
                    origin: None,
                    reply: None,
                    artifacts: vec![],
                    by: CardBy::Lead,
                };
                let shown = match a.card_id {
                    Some(id) => self.store.update_card(id, &card, now).await?,
                    None => self.store.show_card(&card, now).await?,
                };
                if let Some(why) = a.danger.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
                    self.quarantine(shown.id, why).await?;
                }
            }
            Action::DismissCard(a) => {
                let card = self.store.dismiss_card(a.card_id, now).await?;
                if let Some(note) = a.note.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
                    let entry = json!({"card": card.id, "title": card.title, "why": one_line(note, 200)});
                    self.store.append_log(now, "card_resolved", card.task_id, &entry).await?;
                }
            }
            Action::MergeCards(a) => {
                self.merge_cards(a.into, &a.cards, &a.title, a.body.as_deref()).await?;
            }
            Action::UseMac(a) => {
                let act = crate::mac::MacAct::parse(a.action, &a.target).map_err(CoreError::Invalid)?;
                let mac = self.mac.clone();
                let doing = act.clone();
                tokio::task::spawn_blocking(move || mac.run(&doing))
                    .await
                    .map_err(|e| CoreError::Invalid(e.to_string()))?
                    .map_err(|e| CoreError::Invalid(format!("couldn't do it: {e}")))?;
                // Plain that Pico touched this Mac: a note now (the island shows it), and the log.
                let said = act.said();
                self.notifier.send(&pico_protocol::Notification {
                    priority: Priority::P3,
                    title: format!("On your Mac: {said}"),
                    body: String::new(),
                    about: None,
                    suggest: None,
                    batched: false,
                });
                self.store.append_log(now, "mac_action", s.task_id, &json!({ "did": said, "signal": s.id })).await?;
            }
            Action::DraftReply(a) => {
                let SignalKind::SlackMessage { message: m } = &s.kind else {
                    return Err(CoreError::Invalid("draft_reply answers a Slack message, and this isn't one".into()));
                };
                if a.draft.trim().is_empty() {
                    return Err(CoreError::Invalid("the draft is empty".into()));
                }
                // In a DM the reply goes where they wrote; in a channel, in the message's thread.
                let thread_ts = match m.why {
                    SlackWhy::Dm => m.thread_ts.clone(),
                    _ => Some(m.thread_ts.clone().unwrap_or_else(|| m.ts.clone())),
                };
                let priority = a.priority.unwrap_or(Priority::P1);
                let title = one_line(&a.title, 160);
                let card = NewCard {
                    key: Some(format!("slack:{}:{}", m.channel, m.ts)),
                    title: title.clone(),
                    body: a.body.filter(|b| !b.trim().is_empty()),
                    tone: CardTone::Info,
                    task_id: None,
                    situation_id: s.situation_id,
                    priority,
                    links: vec![],
                    checks: vec![],
                    facts: vec![],
                    actions: a.actions,
                    visual: None,
                    signal_id: Some(s.id),
                    keep: false,
                    project: {
                        // Where you put this channel's messages before, else the lead's guess, else
                        // the project the message names (a link to one of your repos). Slack is
                        // where it came from, not a project.
                        let naming = crate::projects::Naming::load(&self.store).await?;
                        let known = self.project_names();
                        match naming.place(&format!("slack:{}", m.channel)) {
                            Some(p) => Some(p.to_string()),
                            None => a
                                .project
                                .filter(|p| !p.trim().is_empty() && !crate::projects::is_source(p, &known))
                                .map(|p| naming.name(&one_line(&p, 40), &known))
                                .or_else(|| crate::projects::named_in(&a.title, &m.text, &known)),
                        }
                    },
                    refs: vec![],
                    origin: None,
                    reply: Some(ReplyDraft {
                        via: "slack".into(),
                        to: m.from.clone(),
                        place: m.place.clone(),
                        said: m.text.clone(),
                        draft: a.draft.trim().to_string(),
                        url: m.url.clone(),
                        channel: m.channel.clone(),
                        thread_ts,
                        sent_at: None,
                        about: None,
                        edited: None,
                        sends_at: None,
                        failed: None,
                    }),
                    artifacts: vec![],
                    by: CardBy::Lead,
                };
                // The PRs and issues it's about: what the lead named, and what the message and
                // its thread name (asked to review under a PR's post, the post names the PR).
                let mut named = vec![a.refs.join(" "), card.title.clone(), card.body.clone().unwrap_or_default()];
                named.extend(card.actions.iter().filter_map(|x| x.url.clone()));
                named.push(m.text.clone());
                named.extend(m.earlier.iter().cloned());
                let card = NewCard { refs: self.refs_in(&named, card.project.as_deref(), None), ..card };
                let shown = self.store.show_card(&card, now).await?;
                if let Some(why) = a.danger.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
                    self.quarantine(shown.id, why).await?;
                }
                self.notify_about(priority, Some(shown.id.to_string()), title, format!("{} in {}", m.from, m.place));
            }
            Action::CloseDecision(a) => {
                let outcome = format!("{} (settled outside Pico)", one_line(&a.outcome, 200));
                crate::intake::answer(&self.store, now, a.decision_id, &outcome, None, None)
                    .await
                    .map_err(|e| CoreError::Invalid(e.to_string()))?;
            }
            Action::SetProjectSetup(a) => {
                let all = crate::worktree::setups(&self.store).await?;
                let names = [a.project.trim().to_string()];
                let mut setup =
                    crate::worktree::setup_for(&all, &names).cloned().unwrap_or(pico_protocol::ProjectSetup {
                        project: names[0].clone(),
                        worktrees: true,
                        copy: vec![],
                        script: String::new(),
                        landing: pico_protocol::Landing::Auto,
                    });
                if let Some(script) = a.script {
                    setup.script = script;
                }
                if let Some(copy) = a.copy {
                    setup.copy = copy;
                }
                if let Some(on) = a.worktrees {
                    setup.worktrees = on;
                }
                if let Some(landing) = a.landing {
                    setup.landing = landing;
                }
                crate::worktree::set_setup(&self.store, setup).await?;
            }
            Action::RenameProject(a) => {
                let mut naming = crate::projects::Naming::load(&self.store).await?;
                naming.rename(&a.from, &a.to);
                naming.save(&self.store).await?;
            }
            Action::Schedule(a) => {
                let time = |t: Option<&str>| -> Result<Option<pico_protocol::Time>> {
                    t.map(str::trim).filter(|t| !t.is_empty()).map_or(Ok(None), |t| {
                        chrono::DateTime::parse_from_rfc3339(t)
                            .map(|t| Some(t.with_timezone(&chrono::Utc)))
                            .map_err(|_| CoreError::Invalid(format!("{t:?} isn't an RFC 3339 time")))
                    })
                };
                let at =
                    time(a.at.as_deref())?.or_else(|| a.in_minutes.map(|m| now + chrono::TimeDelta::minutes(m.into())));
                let until = time(a.until.as_deref())?;
                let wait = a.wait_for.filter(|w| w.from.is_some() || w.place.is_some() || w.contains.is_some());
                if at.is_none() && wait.is_none() {
                    return Err(CoreError::Invalid("schedule needs a time (at, in_minutes) or wait_for".into()));
                }
                if a.what.trim().is_empty() {
                    return Err(CoreError::Invalid("schedule needs what to do then".into()));
                }
                let mut later = crate::later::Later::load(&self.store).await?;
                later.schedule(now, &a.what, at, wait, until);
                later.save(&self.store).await?;
            }
            Action::Remember(a) => {
                if a.rule.trim().is_empty() {
                    return Err(CoreError::Invalid("the rule is empty".into()));
                }
                // Learned from what the user said (their message, answer, or why they put a card away).
                let from = match &s.kind {
                    SignalKind::UserMessage { text } => Some(format!("you said: {}", one_line(text, 160))),
                    SignalKind::DecisionAnswered { answer, .. } => {
                        Some(format!("you answered: {}", one_line(answer, 160)))
                    }
                    _ => None,
                };
                let learned =
                    crate::learned::remember(&self.store, now, &a.rule, a.team, a.replaces, from.as_deref()).await?;
                let entry = json!({"id": learned.id, "rule": learned.rule, "team": learned.team, "signal": s.id});
                self.store.append_log(now, "learned", s.task_id, &entry).await?;
            }
            Action::RememberPerson(a) => {
                // Only the user's own words say what someone may do.
                let from_user = matches!(s.kind, SignalKind::UserMessage { .. } | SignalKind::DecisionAnswered { .. });
                let learn = crate::people::Learn {
                    person: a.person.clone(),
                    github: a.github.clone(),
                    title: a.title.clone(),
                    goal: a.goal.clone(),
                    current_goal: a.current_goal.clone(),
                    focus: a.focus.clone(),
                    expertise: a.expertise.clone(),
                    prefers: a.prefers.clone(),
                    style: a.style.clone(),
                    delegate: a.delegate.clone(),
                    delegates_to_you: a.delegates_to_you.clone(),
                    access: a.access.clone(),
                };
                let person = crate::people::learn(&self.store, now, &learn, from_user).await.map_err(|e| match e {
                    crate::people::LearnError::Store(e) => CoreError::Store(e),
                    crate::people::LearnError::Invalid(why) => CoreError::Invalid(why),
                })?;
                let entry = json!({"person": person.id, "name": person.name, "signal": s.id});
                self.store.append_log(now, "learned_person", s.task_id, &entry).await?;
            }
            Action::Forget(a) => {
                if !crate::learned::forget(&self.store, a.id).await? {
                    return Err(CoreError::Invalid(format!("there's no rule {}", a.id)));
                }
                self.store.append_log(now, "unlearned", s.task_id, &json!({"id": a.id, "signal": s.id})).await?;
            }
            Action::CameraMode(a) => {
                let modes = crate::camera::set(&self.store, &a.name, a.symbol.as_deref(), &a.prompt, a.remove)
                    .await
                    .map_err(|e| match e {
                        crate::camera::CameraError::Store(e) => CoreError::Store(e),
                        crate::camera::CameraError::Invalid(why) => CoreError::Invalid(why),
                    })?;
                let entry = json!({"name": a.name, "removed": a.remove, "modes": modes.len(), "signal": s.id});
                self.store.append_log(now, "camera_mode", s.task_id, &entry).await?;
            }
            Action::CancelScheduled(a) => {
                let mut later = crate::later::Later::load(&self.store).await?;
                let key = format!("s{}", a.id.trim().trim_start_matches('s'));
                if !later.cancel(&key) {
                    return Err(CoreError::Invalid(format!("nothing scheduled is {}", a.id)));
                }
                later.save(&self.store).await?;
            }
            Action::SetSpace(a) => {
                let mut naming = crate::projects::Naming::load(&self.store).await?;
                let project = naming.name(&a.project, &self.project_names());
                naming.set_space(&project, &one_line(&a.space, 40));
                naming.save(&self.store).await?;
            }
            Action::MoveToProject(a) => {
                let project = one_line(&a.project, 40);
                match (a.card_id, a.decision_id) {
                    (Some(id), _) => {
                        crate::projects::move_card(&self.store, id, &project, now).await?;
                    }
                    (None, Some(id)) => crate::projects::move_decision(&self.store, id, &project).await?,
                    (None, None) => {
                        return Err(CoreError::Invalid("move_to_project needs a card_id or a decision_id".into()));
                    }
                }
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

#[cfg(test)]
mod tests {
    use super::headline;

    #[test]
    fn a_long_reply_as_a_card_keeps_every_word() {
        let text = "Not me directly, but your claude.ai Slack connector has been linked before, so workers can \
                    read Slack when they run. Want me to check?";
        let (title, body) = headline(text);
        assert!(title.ends_with('…') && title.chars().count() <= 90, "{title}");
        let body = body.expect("the rest");
        assert!(body.starts_with('…'), "{body}");
        let joined = format!("{} {}", title.trim_end_matches('…'), body.trim_start_matches('…'));
        assert_eq!(joined, text);
    }

    #[test]
    fn a_short_first_sentence_is_the_title() {
        let (title, body) = headline(
            "Slack is connected. Workers can read channels you're in, but can't post; that needs a bot token.",
        );
        assert_eq!(title, "Slack is connected.");
        assert_eq!(
            body.as_deref(),
            Some("Workers can read channels you're in, but can't post; that needs a bot token.")
        );
    }
}
