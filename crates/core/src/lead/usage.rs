//! Agents running out of usage. Work on an agent that's out waits (queued) instead of failing;
//! when its limit resets, the most important waiting task goes first, and once it's running the
//! rest follow in order. The lead itself can run out too: then your messages wait. A card says
//! so, and offers to move the waiting work to another agent (another Claude account, Codex).
//! With auto-resume off (Settings → Agents), waiting work stays put when usage is back: its card
//! says so and offers to resume it.

use super::{Core, Result};
use crate::agents;
use crate::prompt;
use crate::usage::next_try;
use pico_protocol::{
    CardBy, CardTone, Fact, FactTone, NextStep, Priority, Task, TaskId, TaskStatus, Time, UsageLimit, one_line,
};
use pico_store::NewCard;
use serde_json::json;

/// The usage limit of the lead itself (its model's account).
pub const LEAD: &str = "lead";

fn card_key(agent: &str) -> String {
    format!("usage:{agent}")
}

/// "2:10 AM" today, "Dec 7, 5:00 PM" later, in this machine's time zone.
fn when(at: Time, now: Time) -> String {
    let (at, now) = (at.with_timezone(&chrono::Local), now.with_timezone(&chrono::Local));
    if at.date_naive() == now.date_naive() { at.format("%-I:%M %p") } else { at.format("%b %-d, %-I:%M %p") }
        .to_string()
}

impl Core {
    /// Whether waiting work resumes on its own when usage is back (Settings → Agents).
    async fn auto_resume(&self) -> Result<bool> {
        Ok(crate::usage::auto_resume(&self.store).await?)
    }

    pub(super) async fn limit_of(&self, agent: &str) -> Result<Option<UsageLimit>> {
        Ok(self.store.usage_limits().await?.into_iter().find(|l| l.agent == agent))
    }

    /// Whether work on `agent` has to wait right now (not when its limit no longer holds).
    pub(super) async fn is_out(&self, agent: &str) -> Result<bool> {
        Ok(self.limit_of(agent).await?.is_some_and(|l| crate::usage::holds(&l, self.now(), self.stale(&l).is_some())))
    }

    /// The Claude folders behind `agent`: the lead's accounts for the lead, its own for a Claude
    /// agent; none for others.
    fn claude_homes(&self, agent: &str) -> Vec<Option<std::path::PathBuf>> {
        if agent == LEAD {
            return self.cfg.claude_accounts().into_iter().map(|(_, home)| home).collect();
        }
        match self.cfg.agent(agent) {
            Some(a) if a.kind == "claude" => vec![a.home_dir()],
            _ => vec![],
        }
    }

    /// The Claude accounts signed in to `agent`'s folders now, by id.
    fn claude_accounts_of(&self, agent: &str) -> Vec<String> {
        self.claude_homes(agent).iter().filter_map(|h| crate::config::claude_account_id(h.as_deref())).collect()
    }

    /// Why `limit` no longer holds, if it doesn't (see [`crate::usage::stale`]).
    fn stale(&self, limit: &UsageLimit) -> Option<String> {
        let homes = self.claude_homes(&limit.agent);
        let ids = self.claude_accounts_of(&limit.agent);
        crate::usage::stale(limit, &homes, &ids, &pico_agents::limits::latest(), self.now())
    }

    async fn save_limit(&self, limit: UsageLimit) -> Result<()> {
        let mut limits = self.store.usage_limits().await?;
        limits.retain(|l| l.agent != limit.agent);
        limits.push(limit);
        Ok(self.store.set_usage_limits(&limits).await?)
    }

    pub(super) async fn clear_limit(&mut self, agent: &str) -> Result<()> {
        let mut limits = self.store.usage_limits().await?;
        let before = limits.len();
        limits.retain(|l| l.agent != agent);
        if limits.len() != before {
            self.store.set_usage_limits(&limits).await?;
            self.store.append_log(self.now(), "usage_back", None, &json!({"agent": agent})).await?;
        }
        self.store.dismiss_card_key(&card_key(agent), self.now()).await?;
        Ok(())
    }

    /// `agent` ran out of usage: note until when, tell you once, and show the usage card.
    pub(super) async fn ran_out(&mut self, agent: &str, resets_at: Option<u64>, message: &str) -> Result<()> {
        let now = self.now();
        let said = resets_at
            .and_then(|s| i64::try_from(s).ok())
            .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
            .or_else(|| crate::usage::reset_time(message, now));
        let limit = match self.limit_of(agent).await? {
            // Tried again and still out.
            Some(mut l) => {
                l.resets_at = said.filter(|r| *r > now).or(l.resets_at);
                l.message = message.to_string();
                l.tried_at = Some(now);
                l.accounts = self.claude_accounts_of(agent);
                l
            }
            None => {
                let said = said.filter(|r| *r > now);
                let back = said.map(|r| format!(" until {}", when(r, now))).unwrap_or_default();
                let title = if agent == LEAD {
                    format!("The lead is out of usage{back}")
                } else {
                    format!("{agent} is out of usage{back}")
                };
                let body = if agent == LEAD {
                    "Your messages wait; it reads them when usage is back.".to_string()
                } else if self.auto_resume().await? {
                    "Work on it waits, then resumes, most important first.".to_string()
                } else {
                    "Work on it waits for you to resume it.".to_string()
                };
                self.notify(Priority::P1, title, body);
                UsageLimit {
                    agent: agent.into(),
                    resets_at: said.filter(|r| *r > now),
                    since: now,
                    message: message.into(),
                    queued: vec![],
                    tried_at: None,
                    accounts: self.claude_accounts_of(agent),
                }
            }
        };
        let entry = json!({"agent": agent, "resets_at": limit.resets_at, "message": message});
        self.store.append_log(now, "out_of_usage", None, &entry).await?;
        self.save_limit(limit).await?;
        self.usage_card(agent).await
    }

    /// Put `task` aside until its agent has usage again (its `pending_prompt` is asked then).
    pub(super) async fn queue_task(&mut self, mut task: Task) -> Result<()> {
        self.pool.stop(task.id).await;
        task.status = TaskStatus::Queued;
        task.blocker = None;
        self.touch(&mut task);
        self.store.update_task(&task).await?;
        self.task_card(&task, None).await?;
        let agent = task.backend.clone();
        self.usage_card(&agent).await
    }

    /// Tasks waiting for `agent`, in the order they resume: by their situation's priority, main
    /// projects before side ones, then the oldest first.
    pub(super) async fn queued_on(&self, agent: &str) -> Result<Vec<Task>> {
        let mut ranked = vec![];
        for t in self.store.tasks_with_status(&[TaskStatus::Queued]).await? {
            if t.backend != agent || self.waits_for_checkout(t.id).await? {
                continue;
            }
            let priority = self.store.situation(t.situation_id).await?.priority;
            ranked.push(((priority, self.cfg.is_side_project(&t.repo), t.created_at, t.id), t));
        }
        ranked.sort_by_key(|(key, _)| *key);
        Ok(ranked.into_iter().map(|(_, t)| t).collect())
    }

    /// What moving a task from `from` to `to` does, in a line.
    fn move_detail(&self, from: &str, to: &str) -> String {
        let kind = |name: &str| self.cfg.agent(name).map(|a| a.kind);
        // Only agents with usage are offered: say so, so it's clear it will run.
        if kind(from).as_deref() == Some("claude") && kind(to).as_deref() == Some("claude") {
            format!("has usage now; picks up exactly where it stopped, on your {to} account")
        } else {
            format!("has usage now; picks up where it stopped, on {to}")
        }
    }

    /// The card for an agent that's out: when it's back, what waits, and where else the work could
    /// go. Keeps the limit's queue in resume order.
    /// With auto-resume off, an agent with usage again whose work still waits keeps a card too,
    /// saying so and offering to resume it.
    pub(super) async fn usage_card(&mut self, agent: &str) -> Result<()> {
        let now = self.now();
        let auto = self.auto_resume().await?;
        let queued = if agent == LEAD { vec![] } else { self.queued_on(agent).await? };
        let limit = match self.limit_of(agent).await? {
            Some(mut limit) => {
                limit.queued = queued.iter().map(|t| t.id).collect();
                self.save_limit(limit.clone()).await?;
                Some(limit)
            }
            // Usage is back, and the work waits for you; or it's down to its reserve, which
            // the work isn't critical enough for.
            None if agent != LEAD && !queued.is_empty() && (!auto || self.on_reserve(agent).await?) => None,
            None => return Ok(self.store.dismiss_card_key(&card_key(agent), now).await.map(|_| ())?),
        };
        if agent != LEAD && queued.is_empty() {
            // Nothing waits on it: nothing to show (new work on it still waits; see AGENTS).
            return Ok(self.store.dismiss_card_key(&card_key(agent), now).await.map(|_| ())?);
        }

        let back = limit
            .as_ref()
            .and_then(|l| l.resets_at)
            .map_or_else(|| "when usage is back".to_string(), |r| format!("at {}", when(r, now)));
        let reserve = crate::reserve::load(&self.store).await?;
        let on_reserve = limit.is_none() && agent != LEAD && self.on_reserve(agent).await?;
        let resets = self
            .reserve_ends(agent)
            .await?
            .map_or_else(|| "when it resets".to_string(), |r| format!("when it resets at {}", when(r, now)));
        let (title, body) = match &limit {
            _ if agent == LEAD => ("The lead is out of usage".to_string(), format!("It reads your messages {back}.")),
            None if on_reserve && auto => (
                format!("{agent} is down to its reserve"),
                format!(
                    "{} wait: it keeps its last {}% for critical work. They resume {resets}.",
                    ids(&queued),
                    reserve.percent
                ),
            ),
            None if on_reserve => (
                format!("{agent} is down to its reserve"),
                format!(
                    "{} wait: it keeps its last {}% for critical work. You resume them {resets}.",
                    ids(&queued),
                    reserve.percent
                ),
            ),
            None => (format!("{agent} has usage again"), format!("{} wait for you to resume them.", ids(&queued))),
            Some(_) if auto => (
                format!("{agent} is out of usage"),
                format!("{} wait; they resume {back}, most important first.", ids(&queued)),
            ),
            Some(_) => (
                format!("{agent} is out of usage"),
                format!("{} wait; usage is back {back}, then you resume them.", ids(&queued)),
            ),
        };
        let mut facts: Vec<Fact> = queued
            .iter()
            .enumerate()
            .map(|(i, t)| Fact { label: format!("{}. {}", i + 1, t.id), value: one_line(&t.title, 60), tone: None })
            .collect();
        if let Some(limit) = &limit {
            facts.push(Fact { label: "said".into(), value: one_line(&limit.message, 100), tone: Some(FactTone::Warn) });
        }

        let mut actions = vec![];
        if !queued.is_empty() {
            for other in self.agents_for(agent, &queued).await? {
                actions.push(NextStep {
                    label: format!("Continue on {other}"),
                    detail: Some(self.move_detail(agent, &other)),
                    instructions: None,
                    url: None,
                    after: None,
                    continue_on: Some(other),
                    project: None,
                    run: None,
                    taken: None,
                });
            }
        }
        if on_reserve {
            actions.push(NextStep {
                label: "Run now".into(),
                detail: Some("uses the reserve; most important first".into()),
                instructions: None,
                url: None,
                after: None,
                continue_on: Some(String::new()),
                project: None,
                run: None,
                taken: None,
            });
        } else if limit.is_none() {
            actions.push(NextStep {
                label: "Resume".into(),
                detail: Some("carries on where it stopped, most important first".into()),
                instructions: None,
                url: None,
                after: None,
                continue_on: Some(String::new()),
                project: None,
                run: None,
                taken: None,
            });
        } else if agent == LEAD || !queued.is_empty() {
            actions.push(NextStep {
                label: "Try now".into(),
                detail: Some(format!("in case usage is back early; otherwise it waits until {back}")),
                instructions: None,
                url: None,
                after: None,
                continue_on: Some(String::new()),
                project: None,
                run: None,
                taken: None,
            });
        }
        let card = NewCard {
            key: Some(card_key(agent)),
            title,
            body: Some(body),
            tone: CardTone::Alert,
            task_id: None,
            situation_id: None,
            priority: Priority::P1,
            links: vec![],
            checks: vec![],
            facts,
            actions,
            visual: None,
            signal_id: None,
            keep: false,
            project: Some(if agent == LEAD { "pico".into() } else { agent.to_string() }),
            refs: vec![],
            origin: None,
            reply: None,
            artifacts: vec![],
            by: CardBy::Rule,
        };
        self.store.show_card(&card, now).await?;
        Ok(())
    }

    /// The timer: for each agent whose limit should be over, try. For a worker agent, the most
    /// important waiting task goes first; the rest follow once it's running ([`Core::usage_back`]).
    /// For the lead, your oldest waiting message is tried at the next step.
    pub(super) async fn retry_limits(&mut self) -> Result<()> {
        let now = self.now();
        // Over before its time: signed in to another account, or Claude Code says it has usage.
        for limit in self.store.usage_limits().await? {
            if let Some(why) = self.stale(&limit) {
                let entry = json!({"agent": limit.agent, "why": why});
                self.store.append_log(now, "usage_stale", None, &entry).await?;
                self.limit_over(&limit.agent, &why).await?;
            }
        }
        for limit in self.store.usage_limits().await? {
            if now < next_try(&limit) || limit.agent == LEAD {
                continue; // the lead's step itself is the try (see `step`)
            }
            let mut queued = self.queued_on(&limit.agent).await?;
            // Try with work its reserve isn't kept from, if any waits (its windows may be from
            // before it ran out, so any will do for the try).
            for i in 0..queued.len() {
                if !self.held_back(&queued[i]).await? {
                    let t = queued.remove(i);
                    queued.insert(0, t);
                    break;
                }
            }
            let Some(first) = queued.into_iter().next() else {
                self.clear_limit(&limit.agent).await?;
                continue;
            };
            if !self.auto_resume().await? {
                // Should be back: new work goes; what waits, waits for you.
                self.back_for_you(&limit.agent).await?;
                continue;
            }
            let entry = json!({"agent": limit.agent, "task": first.id});
            self.store.append_log(now, "usage_try", Some(first.id), &entry).await?;
            self.save_limit(UsageLimit { tried_at: Some(now), ..limit }).await?;
            self.resume_task(first).await?;
        }
        self.release_reserved().await
    }

    /// Resume what waits on `agent`, most important first, but for what its reserve is kept
    /// from (that stays, on its card). Says which went, when any did.
    async fn resume_queued(&mut self, agent: &str, why: &str) -> Result<()> {
        let mut resumed = vec![];
        let mut kept = false;
        for t in self.queued_on(agent).await? {
            if self.held_back(&t).await? {
                kept = true;
                continue;
            }
            resumed.push(t.clone());
            self.resume_task(t).await?;
        }
        if kept {
            self.usage_card(agent).await?;
        }
        if !resumed.is_empty() {
            let text = format!("{agent} has usage again{why}; resumed {}.", ids(&resumed));
            self.store.insert_message(&text, None, self.now()).await?;
        }
        Ok(())
    }

    /// `agent`'s limit is over before its time (`why`): clear it, and resume what waits on it.
    async fn limit_over(&mut self, agent: &str, why: &str) -> Result<()> {
        if !self.auto_resume().await? {
            return self.back_for_you(agent).await;
        }
        self.clear_limit(agent).await?;
        self.resume_queued(agent, &format!(" ({why})")).await
    }

    /// `agent` is working again (one of its workers did something after we tried): resume
    /// everything waiting on it, most important first.
    pub(super) async fn usage_back(&mut self, agent: &str) -> Result<()> {
        let now = self.now();
        if !self.limit_of(agent).await?.is_some_and(|l| l.tried_at.is_some() || now >= next_try(&l)) {
            return Ok(());
        }
        if !self.auto_resume().await? {
            return self.back_for_you(agent).await;
        }
        self.clear_limit(agent).await?;
        self.resume_queued(agent, "").await
    }

    /// `agent` has usage again but auto-resume is off: clear its limit, so new work goes, and
    /// leave what waits on it to you, on its card.
    async fn back_for_you(&mut self, agent: &str) -> Result<()> {
        self.clear_limit(agent).await?;
        let queued = self.queued_on(agent).await?;
        if queued.is_empty() {
            return Ok(());
        }
        self.notify(
            Priority::P1,
            format!("{agent} has usage again"),
            format!("{} wait for you to resume them.", ids(&queued)),
        );
        self.usage_card(agent).await
    }

    /// Ask a waiting task's worker to carry on, now: what it was asked before usage ran out, or
    /// to continue. A task that never started starts.
    pub(super) async fn resume_task(&mut self, task: Task) -> Result<()> {
        let text = match (&task.native_session_id, &task.pending_prompt) {
            (Some(_), Some(p)) => format!("{}\n\n{p}", prompt::USAGE_BACK),
            (Some(_), None) => prompt::USAGE_BACK_CONTINUE.to_string(),
            (None, p) => p.clone().unwrap_or_default(),
        };
        self.send_prompt(task, &text).await
    }

    /// You picked "Continue on …" or "Try now" on a usage card: move every task waiting for
    /// `agent` to `to`, or try them all now.
    pub(super) async fn continue_waiting(&mut self, agent: &str, to: Option<&str>) -> Result<String> {
        if agent == LEAD {
            self.clear_limit(LEAD).await?;
            return Ok("Trying your messages again.".into());
        }
        let queued = self.queued_on(agent).await?;
        let list = ids(&queued);
        match to {
            None => {
                self.clear_limit(agent).await?;
                for t in queued {
                    self.resume_task(t).await?;
                }
                Ok(format!("Trying {list} again now."))
            }
            Some(to) => {
                for t in queued {
                    self.move_task(t, to).await?;
                }
                self.usage_card(agent).await?;
                Ok(format!("Moved {list} to {to}."))
            }
        }
    }

    /// Carry on with `task` on agent `to`. Another account of the same Claude Code resumes the
    /// same session; anything else starts fresh, from a handoff that says where it got to.
    pub(super) async fn move_task(&mut self, mut task: Task, to: &str) -> Result<()> {
        let from = task.backend.clone();
        let (Some(src), Some(dst)) = (self.cfg.agent(&from), self.cfg.agent(to)) else {
            return Err(super::CoreError::Invalid(format!("no agent named {to}")));
        };
        self.pool.stop(task.id).await;
        let carried = match (&task.native_session_id, src.kind.as_str(), dst.kind.as_str()) {
            (Some(session), "claude", "claude") => {
                match (agents::claude_home(src.home_dir().as_deref()), agents::claude_home(dst.home_dir().as_deref())) {
                    (Some(a), Some(b)) => agents::copy_claude_session(session, &a, &b).unwrap_or_else(|e| {
                        tracing::warn!(error = %e, "couldn't copy the session to {to}");
                        false
                    }),
                    _ => false,
                }
            }
            _ => false,
        };
        let entry = json!({"task": task.id, "from": from, "to": to, "same_session": carried});
        self.store.append_log(self.now(), "task_moved", Some(task.id), &entry).await?;
        let why = match task.status {
            TaskStatus::Queued => format!("{from} ran out of usage"),
            _ => task.blocker.clone().map_or_else(|| format!("it stopped on {from}"), |b| one_line(&b, 200)),
        };
        let text = if carried {
            match &task.pending_prompt {
                Some(p) => format!("{}\n\n{p}", prompt::MOVED_SAME_SESSION),
                None => prompt::MOVED_SAME_SESSION.to_string(),
            }
        } else {
            task.native_session_id = None;
            prompt::handoff(&from, &why, task.summary.as_deref(), task.pending_prompt.as_deref())
        };
        task.backend = to.to_string();
        task.status = TaskStatus::Starting;
        self.store.update_task(&task).await?;
        self.prompt_worker(task, &text).await
    }

    /// Continue `task` on its own agent now (you asked), even if that agent is out.
    pub(super) async fn continue_task(&mut self, task: Task) -> Result<()> {
        if task.status == TaskStatus::Queued {
            return self.resume_task(task).await;
        }
        self.send_prompt(task, prompt::CONTINUE).await
    }

    /// Steps for a task's card: continue it, or continue it on each other agent that has usage.
    pub(super) async fn continue_steps(&self, task: &Task) -> Result<Vec<NextStep>> {
        let label = if task.status == TaskStatus::Failed { "Retry" } else { "Continue" };
        let mut steps = vec![NextStep {
            label: label.into(),
            detail: Some(format!("ask {} to carry on where it stopped", task.backend)),
            instructions: None,
            url: None,
            after: None,
            continue_on: Some(String::new()),
            project: None,
            run: None,
            taken: None,
        }];
        for other in self.agents_for(&task.backend, std::slice::from_ref(task)).await? {
            steps.push(NextStep {
                label: format!("Continue on {other}"),
                detail: Some(self.move_detail(&task.backend, &other)),
                instructions: None,
                url: None,
                after: None,
                continue_on: Some(other),
                project: None,
                run: None,
                taken: None,
            });
        }
        Ok(steps)
    }

    /// After a restart: tasks that an older Pico marked blocked because usage ran out wait
    /// for usage instead, like they would now.
    pub(super) async fn requeue_out_of_usage(&mut self) -> Result<Vec<TaskId>> {
        let mut moved = vec![];
        let all = self.store.tasks().await?;
        for mut task in self.store.tasks_with_status(&[TaskStatus::Blocked]).await? {
            let Some(limit) = task.blocker.as_deref().and_then(pico_agents::UsageLimit::from_message) else {
                continue;
            };
            // Done since by later work (you asked again): nothing left to resume.
            if let Some(later) = all.iter().find(|t| {
                t.id > task.id && t.status == TaskStatus::Done && crate::brief::same_words(&t.title, &task.title)
            }) {
                let entry = json!({"task": task.id, "done_by": later.id});
                self.store.append_log(self.now(), "task_superseded", Some(task.id), &entry).await?;
                task.status = TaskStatus::Stopped;
                task.blocker = Some(format!("{} did this since", later.id));
                self.touch(&mut task);
                self.store.update_task(&task).await?;
                self.store.dismiss_card_key(&format!("task:{}:blocked", task.id), self.now()).await?;
                continue;
            }
            if self.limit_of(&task.backend).await?.is_none() {
                // When it ran out is when the task was last touched.
                let said = crate::usage::reset_time(&limit.message, task.updated_at);
                let l = UsageLimit {
                    agent: task.backend.clone(),
                    resets_at: said,
                    since: task.updated_at,
                    message: one_line(&limit.message, 200),
                    queued: vec![],
                    tried_at: None,
                    accounts: self.claude_accounts_of(&task.backend),
                };
                self.save_limit(l).await?;
            }
            moved.push(task.id);
            self.queue_task(task).await?;
        }
        Ok(moved)
    }
}

/// "t5, t9 and t12".
fn ids(tasks: &[Task]) -> String {
    let ids: Vec<String> = tasks.iter().map(|t| t.id.to_string()).collect();
    match ids.as_slice() {
        [] => "nothing".into(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
