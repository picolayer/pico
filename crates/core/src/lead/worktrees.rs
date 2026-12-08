//! Each task's own git worktree (see [`crate::worktree`]): given when the task starts, where its
//! worker runs, and tidied away once the work is over.

use super::{Core, Result};
use crate::worktree::{self, Prep};
use pico_agents::StartOptions;
use pico_protocol::{Task, Worktree};
use serde_json::json;

/// How often finished work's worktrees are looked at.
const TIDY_EVERY: chrono::TimeDelta = chrono::TimeDelta::hours(1);

/// A clean worktree of finished work whose branch has commits goes after this many days (the
/// branch stays; continuing the work makes it again).
const IDLE_DAYS: i64 = 7;

/// Where new work runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checkout {
    /// A worktree of its own on a new branch, from `base` (the default branch when unset).
    Own { base: Option<String> },
    /// Your checkout itself.
    Yours,
    /// An earlier task's worktree, to carry on with its change.
    Reuse(Worktree),
}

impl Checkout {
    /// As the lead asked for it on `start_worker`.
    pub fn asked(checkout: Option<&str>, base: Option<String>) -> Checkout {
        match checkout.map(|c| c.trim().to_lowercase()).as_deref() {
            Some("yours" | "user" | "checkout" | "none") => Checkout::Yours,
            _ => Checkout::Own { base: base.filter(|b| !b.trim().is_empty()) },
        }
    }
}

impl Core {
    /// Give a new task its worktree, unless it works in your checkout: work in a git repo whose
    /// project hasn't turned worktrees off (Settings → Projects). Only planned here; it's made
    /// as its worker starts.
    pub(super) async fn give_worktree(&mut self, task: &mut Task, checkout: Checkout) -> Result<()> {
        let Some(root) = self.cfg.worker.worktree_dir.clone() else { return Ok(()) };
        let w = match checkout {
            Checkout::Yours => None,
            Checkout::Reuse(w) => Some(w),
            Checkout::Own { base } => {
                let setups = worktree::setups(&self.store).await?;
                let names = self.task_work(task).await?.projects;
                if worktree::setup_for(&setups, &names).is_some_and(|s| !s.worktrees) {
                    return Ok(());
                }
                let name = format!("{}-{}", task.id, super::workers::slug(&task.title));
                let repo = task.repo.clone();
                tokio::task::spawn_blocking(move || {
                    worktree::plan(&root, std::path::Path::new(&repo), &name, base.as_deref())
                })
                .await
                .ok()
                .flatten()
            }
        };
        if let Some(w) = w {
            task.worktree = Some(w);
            self.store.update_task(task).await?;
        }
        Ok(())
    }

    /// What has to happen before `task`'s worker starts in its worktree.
    pub(super) async fn prep(&self, task: &Task, opts: &StartOptions) -> Result<Option<Prep>> {
        let Some(w) = task.worktree.clone() else { return Ok(None) };
        let setups = worktree::setups(&self.store).await?;
        let names = self.task_work(task).await?.projects;
        let setup = worktree::setup_for(&setups, &names).cloned();
        Ok(Some(Prep { worktree: w, setup, env: opts.env.clone() }))
    }

    /// Start `task`'s worker, in its worktree when it has one.
    pub(super) async fn launch(
        &self,
        task: &Task,
        opts: StartOptions,
    ) -> std::result::Result<(), pico_agents::AgentError> {
        let prep = match self.prep(task, &opts).await {
            Ok(p) => p,
            Err(e) => return Err(pico_agents::AgentError::Unavailable(e.to_string())),
        };
        self.pool.start_in(task.id, &task.backend, opts, prep).await
    }

    /// Once an hour: remove the worktrees of finished work that has nothing left in them (see
    /// [`worktree::can_tidy`]). Never one with work not committed.
    pub(super) async fn tidy_worktrees(&mut self) -> Result<()> {
        let now = self.now();
        if self.tidied_at.is_some_and(|at| now - at < TIDY_EVERY) {
            return Ok(());
        }
        self.tidied_at = Some(now);
        let tasks = self.store.tasks_with_worktrees().await?;
        // A worktree is in use while any work in it goes on (a follow-up carries on in one).
        let in_use: Vec<String> = tasks
            .iter()
            .filter(|t| t.status.is_open() || self.pool.is_live(t.id))
            .filter_map(|t| t.worktree.as_ref().map(|w| w.path.clone()))
            .collect();
        for task in tasks {
            let Some(w) = task.worktree.clone() else { continue };
            if in_use.contains(&w.path) {
                continue;
            }
            let t = task.clone();
            let removed = tokio::task::spawn_blocking(move || {
                let s = worktree::state(&w);
                worktree::can_tidy(&t, s, now, IDLE_DAYS).then(|| worktree::remove(&w, false).map(|()| s))
            })
            .await
            .ok()
            .flatten();
            match removed {
                Some(Ok(s)) => {
                    let entry = json!({"path": task.worktree.as_ref().map(|w| &w.path), "ahead": s.ahead});
                    self.store.append_log(now, "worktree_removed", Some(task.id), &entry).await?;
                }
                Some(Err(e)) => tracing::warn!(task = %task.id, error = %e, "couldn't remove a worktree"),
                None => {}
            }
        }
        Ok(())
    }
}
