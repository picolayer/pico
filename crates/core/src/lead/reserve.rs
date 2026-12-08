//! Usage kept back for critical work, and agents kept to some projects (Settings → Agents; see
//! [`crate::reserve`]). New work goes to an agent that may take it and has usage for it; work
//! on an agent that's down to its reserve, and isn't critical, waits (queued, like work on an
//! agent that's out) until the window resets, or you run it anyway.

use super::{Core, CoreError, Result};
use crate::reserve::{self, Work};
use pico_protocol::{SituationId, Task, Time};
use serde_json::json;

impl Core {
    /// What a piece of work is, for the reserve and for agents kept to projects: how urgent its
    /// situation is, its project (by its folder's name and the name you call it) and context.
    pub(super) async fn work(&self, situation: SituationId, repo: &str, context: Option<&str>) -> Result<Work> {
        let priority = Some(self.store.situation(situation).await?.priority);
        let mut projects = vec![];
        if let Some(p) = crate::projects::project_name(repo) {
            let called = crate::projects::Naming::load(&self.store).await?.name(&p, &[]);
            projects.push(p);
            if !projects.iter().any(|p| p.eq_ignore_ascii_case(&called)) {
                projects.push(called);
            }
        }
        Ok(Work { priority, projects, context: context.map(Into::into) })
    }

    pub(super) async fn task_work(&self, task: &Task) -> Result<Work> {
        self.work(task.situation_id, &task.repo, task.context.as_deref()).await
    }

    /// The plan windows `agent`'s Claude account last reported (other agents don't say; the
    /// tests' scripted agents stand in for Claude).
    fn agent_limits(&self, agent: &str) -> Option<pico_agents::limits::AccountLimits> {
        let a = self.cfg.agent(agent).filter(|a| matches!(a.kind.as_str(), "claude" | "scripted"))?;
        pico_agents::limits::latest().remove(&pico_agents::limits::account_key(a.home_dir().as_deref()))
    }

    /// Whether `agent` is down to its reserve.
    pub(super) async fn on_reserve(&self, agent: &str) -> Result<bool> {
        let r = reserve::load(&self.store).await?;
        let used = self.agent_limits(agent).and_then(|l| reserve::used(&l, self.now()));
        Ok(reserve::on_reserve(&r, used))
    }

    /// When `agent`'s reserve ends (the window that filled resets), if it said.
    pub(super) async fn reserve_ends(&self, agent: &str) -> Result<Option<Time>> {
        let r = reserve::load(&self.store).await?;
        Ok(self.agent_limits(agent).and_then(|l| reserve::reserve_ends(&l, &r, self.now())))
    }

    /// Whether `agent` keeps what's left of its usage from `work`: it's down to its reserve, and
    /// the work isn't critical.
    pub(super) async fn reserved(&self, agent: &str, work: &Work) -> Result<bool> {
        let r = reserve::load(&self.store).await?;
        if r.percent == 0 {
            return Ok(false);
        }
        Ok(self.on_reserve(agent).await? && !reserve::critical(&r, work))
    }

    /// Whether `agent` may take `work` at all (it may be kept to other projects).
    pub(super) async fn may_take(&self, agent: &str, work: &Work) -> Result<bool> {
        let all = reserve::agent_projects(&self.store).await?;
        Ok(reserve::allowed(&all, agent, &work.projects))
    }

    /// Whether `task` has to wait before its worker runs: its agent is out, or keeps its reserve
    /// from it.
    pub(super) async fn must_wait(&self, task: &Task) -> Result<bool> {
        if self.is_out(&task.backend).await? {
            return Ok(true);
        }
        let work = self.task_work(task).await?;
        self.reserved(&task.backend, &work).await
    }

    /// Whether `task`'s agent keeps its reserve from it (only that, not whether it's out).
    pub(super) async fn held_back(&self, task: &Task) -> Result<bool> {
        let work = self.task_work(task).await?;
        self.reserved(&task.backend, &work).await
    }

    /// The agent `work` goes on: `wanted` when it may take it and doesn't keep its reserve from
    /// it (out of usage, the work waits on it as before); else the first other agent that may,
    /// has usage and doesn't; else the first that may take it at all, where it waits.
    pub(super) async fn pick_agent(&self, wanted: &str, work: &Work) -> Result<String> {
        if self.may_take(wanted, work).await? && !self.reserved(wanted, work).await? {
            return Ok(wanted.to_string());
        }
        let others: Vec<String> = self.cfg.agents().into_iter().map(|a| a.name).filter(|n| n != wanted).collect();
        let mut fallback = None;
        for name in std::iter::once(wanted.to_string()).chain(others) {
            if !self.may_take(&name, work).await? {
                continue;
            }
            if name != wanted && !self.is_out(&name).await? && !self.reserved(&name, work).await? {
                return Ok(name);
            }
            fallback.get_or_insert(name);
        }
        fallback.ok_or_else(|| {
            let what = work.projects.first().map_or_else(|| "work outside a project".into(), Clone::clone);
            CoreError::Invalid(format!("no agent may take {what}: Settings → Agents keeps them to other projects"))
        })
    }

    /// Agents `tasks` could all move to now: configured, not out, may take them, and don't keep
    /// their reserve from them.
    pub(super) async fn agents_for(&self, except: &str, tasks: &[Task]) -> Result<Vec<String>> {
        let mut works = vec![];
        for t in tasks {
            works.push(self.task_work(t).await?);
        }
        let mut out = vec![];
        'agents: for a in self.cfg.agents() {
            if a.name == except || self.is_out(&a.name).await? {
                continue;
            }
            for w in &works {
                if !self.may_take(&a.name, w).await? || self.reserved(&a.name, w).await? {
                    continue 'agents;
                }
            }
            out.push(a.name);
        }
        Ok(out)
    }

    /// The timer: work that waited for an agent's reserve goes once it no longer has to (the
    /// window reset, the reserve changed, or the work became critical). Only with auto-resume on;
    /// off, it waits for you on its card like any work that waited for usage.
    pub(super) async fn release_reserved(&mut self) -> Result<()> {
        if !crate::usage::auto_resume(&self.store).await? {
            return Ok(());
        }
        let limited: Vec<String> = self.store.usage_limits().await?.into_iter().map(|l| l.agent).collect();
        for a in self.cfg.agents() {
            if limited.contains(&a.name) {
                continue;
            }
            let mut resumed = vec![];
            for t in self.queued_on(&a.name).await? {
                if !self.held_back(&t).await? {
                    resumed.push(t.id.to_string());
                    self.resume_task(t).await?;
                }
            }
            if resumed.is_empty() {
                continue;
            }
            let entry = json!({"agent": a.name, "tasks": resumed});
            self.store.append_log(self.now(), "reserve_released", None, &entry).await?;
            self.usage_card(&a.name).await?;
        }
        Ok(())
    }
}
