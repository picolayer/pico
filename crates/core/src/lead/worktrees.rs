//! Each task's own git worktree (see [`crate::worktree`]): given when the task starts, where its
//! worker runs, and tidied away once the work is over.

use super::{Core, Result};
use crate::worktree::{self, Prep};
use crate::worktree::{NotLanded, OldBranch};
use pico_agents::StartOptions;
use pico_protocol::{
    CardTone, Fact, FactTone, Landing, NextStep, Priority, Task, TaskId, TaskStatus, Worktree, one_line,
};
use pico_store::NewCard;
use serde_json::json;

/// Tasks waiting for another to finish in your checkout (one at a time in each).
const CHECKOUT_WAITS: &str = "checkout_waits";

/// The old branches the housekeeping card lists.
const OLD_BRANCHES: &str = "old_branches";
const HOUSEKEEPING: &str = "housekeeping:branches";

/// Pico's branches nobody has touched in this many days come up on the housekeeping card.
const OLD_DAYS: i64 = 30;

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
                // From the default branch as origin has it now (a few seconds at most).
                if base.is_none() {
                    worktree::fetch_default(std::path::Path::new(&task.repo)).await;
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

    /// How `task`'s work lands, as its project's setup says.
    pub(super) async fn landing_of(&self, task: &Task) -> Result<Landing> {
        let setups = worktree::setups(&self.store).await?;
        let names = self.task_work(task).await?.projects;
        Ok(worktree::setup_for(&setups, &names).map(|s| s.landing).unwrap_or_default())
    }

    /// Start `task`'s worker, in its worktree when it has one (and told so).
    pub(super) async fn launch(
        &self,
        task: &Task,
        mut opts: StartOptions,
    ) -> std::result::Result<(), pico_agents::AgentError> {
        let unavailable = |e: super::CoreError| pico_agents::AgentError::Unavailable(e.to_string());
        if let Some(w) = &task.worktree {
            let landing = self.landing_of(task).await.map_err(unavailable)?;
            let system = opts.append_system_prompt.take().unwrap_or_default();
            opts.append_system_prompt = Some(format!("{system}\n\n{}", worktree::brief(w, landing)));
        }
        let prep = self.prep(task, &opts).await.map_err(unavailable)?;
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
        self.housekeeping(now).await
    }

    /// The task already working in `task`'s checkout, when it works there too (no worktree, in
    /// a git repo): one at a time in each, so they don't trip over each other.
    pub(super) async fn checkout_holder(&self, task: &Task) -> Result<Option<TaskId>> {
        if task.worktree.is_some() {
            return Ok(None);
        }
        let others: Vec<(TaskId, String)> = self
            .store
            .tasks()
            .await?
            .into_iter()
            .filter(|t| t.id != task.id && t.worktree.is_none() && t.status.is_open() && t.status != TaskStatus::Queued)
            .map(|t| (t.id, t.repo))
            .collect();
        if others.is_empty() {
            return Ok(None);
        }
        let repo = task.repo.clone();
        let holder = tokio::task::spawn_blocking(move || {
            let top = worktree::top_level(std::path::Path::new(&repo))?;
            others
                .into_iter()
                .find(|(_, r)| worktree::top_level(std::path::Path::new(r)).as_ref() == Some(&top))
                .map(|(id, _)| id)
        })
        .await
        .ok()
        .flatten();
        Ok(holder)
    }

    async fn checkout_waits(&self) -> Result<Vec<TaskId>> {
        Ok(self.store.meta(CHECKOUT_WAITS).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    async fn save_checkout_waits(&self, ids: &[TaskId]) -> Result<()> {
        Ok(self.store.set_meta(CHECKOUT_WAITS, &serde_json::to_string(ids).unwrap_or_else(|_| "[]".into())).await?)
    }

    /// Whether `id` waits for your checkout (not for usage).
    pub(super) async fn waits_for_checkout(&self, id: TaskId) -> Result<bool> {
        Ok(self.checkout_waits().await?.contains(&id))
    }

    /// `task` waits for `holder` to finish in your checkout.
    pub(super) async fn wait_for_checkout(&mut self, mut task: Task, holder: TaskId) -> Result<()> {
        let mut waits = self.checkout_waits().await?;
        if !waits.contains(&task.id) {
            waits.push(task.id);
            self.save_checkout_waits(&waits).await?;
        }
        task.status = TaskStatus::Queued;
        task.blocker = Some(format!("waits for {holder} to finish in your checkout"));
        self.touch(&mut task);
        self.store.update_task(&task).await?;
        let entry = json!({"holder": holder});
        self.store.append_log(self.now(), "checkout_wait", Some(task.id), &entry).await?;
        Ok(())
    }

    /// Work that waited for your checkout starts once nothing else works there.
    pub(super) async fn release_checkouts(&mut self) -> Result<()> {
        let waits = self.checkout_waits().await?;
        let mut left = vec![];
        for id in waits {
            let task = match self.store.task(id).await {
                Ok(t) if t.status == TaskStatus::Queued => t,
                Ok(_) | Err(pico_store::StoreError::NotFound(_)) => continue,
                Err(e) => return Err(e.into()),
            };
            if self.checkout_holder(&task).await?.is_some() {
                left.push(id);
                continue;
            }
            let mut task = task;
            task.blocker = None;
            self.store.update_task(&task).await?;
            // Off the list first, so waiting for usage now is the usual kind.
            let rest: Vec<TaskId> = self.checkout_waits().await?.into_iter().filter(|w| *w != id).collect();
            self.save_checkout_waits(&rest).await?;
            if self.must_wait(&task).await? {
                self.queue_task(task).await?;
            } else {
                self.resume_task(task).await?;
            }
        }
        let still: Vec<TaskId> = self.checkout_waits().await?.into_iter().filter(|w| left.contains(w)).collect();
        self.save_checkout_waits(&still).await
    }

    /// For a task with a worktree, on its card: its branch and how far it has come, and, done
    /// with commits to land by merging, Merge into its base.
    pub(super) async fn worktree_card(&self, task: &Task) -> Result<(Vec<Fact>, Vec<NextStep>)> {
        let Some(w) = task.worktree.clone() else { return Ok((vec![], vec![])) };
        let landing = worktree::resolve(self.landing_of(task).await?, &w);
        let wt = w.clone();
        let Ok((s, behind)) = tokio::task::spawn_blocking(move || (worktree::state(&wt), worktree::behind(&wt))).await
        else {
            return Ok((vec![], vec![]));
        };
        let target = worktree::target_of(&w.base).to_string();
        let fact = |label: &str, value: String, tone: FactTone| Fact { label: label.into(), value, tone: Some(tone) };
        let ahead = match s.ahead {
            0 => format!("nothing beyond {target}"),
            1 => format!("1 commit ahead of {target}"),
            n => format!("{n} commits ahead of {target}"),
        };
        let mut facts = vec![fact("branch", format!("{} · {ahead}", w.branch), FactTone::Ok)];
        if s.uncommitted > 0 {
            facts.push(fact("not committed", worktree::files(s.uncommitted), FactTone::Warn));
        }
        if s.ahead > 0 && behind > 0 {
            let commits = if behind == 1 { "1 commit".to_string() } else { format!("{behind} commits") };
            facts.push(fact(&format!("{target} moved on"), commits, FactTone::Warn));
        }
        let mut steps = vec![];
        if task.status == TaskStatus::Done && s.ahead > 0 && matches!(landing, Landing::Merge | Landing::MergePush) {
            let push = if landing == Landing::MergePush { ", then pushes it" } else { "" };
            steps.push(NextStep {
                label: format!("Merge into {target}"),
                detail: Some(format!("Rebases {} onto {target} and moves {target} on to it{push}", w.branch)),
                instructions: None,
                url: None,
                after: None,
                continue_on: None,
                project: None,
                run: Some("merge".into()),
                taken: None,
            });
        }
        Ok((facts, steps))
    }

    /// A step Pico does itself, from a card (`NextStep::run`).
    pub(super) async fn on_run(&mut self, t: &super::Trigger, card: &pico_protocol::Card, run: &str) -> Result<()> {
        let said = match run {
            "merge" => self.merge(card).await?,
            "delete_branches" => self.delete_old_branches().await?,
            other => format!("Pico can't do {other:?} by itself."),
        };
        self.store.insert_message(&said, Some(t.signal.id), self.now()).await?;
        Ok(())
    }

    /// Merge into main: land the card's task's branch (see [`worktree::land`]). A conflict goes
    /// back to its worker to resolve, when its session is there to carry on.
    async fn merge(&mut self, card: &pico_protocol::Card) -> Result<String> {
        let Some(id) = card.task_id else { return Ok("Nothing to merge on that card.".into()) };
        let task = self.store.task(id).await?;
        let Some(w) = task.worktree.clone() else { return Ok(format!("{id} has no branch of its own.")) };
        if task.status.is_open() || self.pool.is_live(id) {
            return Ok(format!("{id} is still going: merge it once it's done."));
        }
        let push = worktree::resolve(self.landing_of(&task).await?, &w) == Landing::MergePush;
        let wt = w.clone();
        let landed = tokio::task::spawn_blocking(move || worktree::land(&wt, push))
            .await
            .unwrap_or_else(|e| Err(NotLanded::Refused(e.to_string())));
        let now = self.now();
        let target = worktree::target_of(&w.base).to_string();
        match landed {
            Ok(l) => {
                let entry =
                    json!({"branch": w.branch, "into": l.target, "commit": l.commit, "push_failed": l.push_failed});
                self.store.append_log(now, "worktree_landed", Some(id), &entry).await?;
                self.store.dismiss_card(card.id, now).await?;
                let pushed = match (&l.push_failed, push) {
                    (Some(e), _) => format!(" Pushing it failed: {}", one_line(e, 160)),
                    (None, true) => " Pushed.".into(),
                    (None, false) => String::new(),
                };
                Ok(format!("Merged {id} into {} as {}.{pushed}", l.target, l.commit))
            }
            Err(NotLanded::Conflict(files)) => {
                let list = if files.is_empty() { "some files".to_string() } else { files.join(", ") };
                if task.native_session_id.is_none() {
                    return Ok(format!(
                        "{id}'s branch conflicts with {target} in {list}. Resolve it in {} and merge again.",
                        w.path
                    ));
                }
                let text = format!(
                    "Rebase {branch} onto {target} in your worktree: it conflicts with {target} in {list}. Resolve the \
                     conflicts keeping both sides' intent, finish the rebase, check it still works, and end with your \
                     report.",
                    branch = w.branch
                );
                self.prompt_worker(task, &text).await?;
                Ok(format!("{id}'s branch conflicts with {target} in {list}: its worker is resolving it."))
            }
            Err(NotLanded::Refused(why)) => Ok(format!("Couldn't merge {id} into {target}: {why}.")),
        }
    }

    /// With the tidy: Pico's branches nobody has touched in 30 days, other than work still
    /// going, on one card (P3) to delete or keep. Shown again only when the list changes.
    async fn housekeeping(&mut self, now: pico_protocol::Time) -> Result<()> {
        let tasks = self.store.tasks_with_worktrees().await?;
        let in_use: Vec<String> = tasks
            .iter()
            .filter(|t| t.status.is_open())
            .filter_map(|t| t.worktree.as_ref().map(|w| w.branch.clone()))
            .collect();
        let mut repos: Vec<String> = tasks.iter().filter_map(|t| t.worktree.as_ref().map(|w| w.repo.clone())).collect();
        repos.sort();
        repos.dedup();
        let old = tokio::task::spawn_blocking(move || {
            repos
                .iter()
                .flat_map(|r| worktree::old_branches(std::path::Path::new(r), &in_use, now, OLD_DAYS))
                .collect::<Vec<_>>()
        })
        .await
        .unwrap_or_default();
        let shown: Vec<OldBranch> =
            self.store.meta(OLD_BRANCHES).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        let names = |l: &[OldBranch]| l.iter().map(|b| (b.repo.clone(), b.branch.clone())).collect::<Vec<_>>();
        if names(&old) == names(&shown) {
            return Ok(());
        }
        self.store.set_meta(OLD_BRANCHES, &serde_json::to_string(&old).unwrap_or_else(|_| "[]".into())).await?;
        if old.is_empty() {
            self.store.dismiss_card_key(HOUSEKEEPING, now).await?;
            return Ok(());
        }
        let facts = old
            .iter()
            .map(|b| Fact {
                label: format!("{} {}", crate::projects::repo_name(&b.repo), b.branch),
                value: format!("{} days", b.days),
                tone: None,
            })
            .collect();
        let n = old.len();
        let card = NewCard {
            key: Some(HOUSEKEEPING.into()),
            title: if n == 1 { "1 old branch of Pico's".into() } else { format!("{n} old branches of Pico's") },
            body: Some(format!(
                "Work on these stopped over {OLD_DAYS} days ago and never landed. Delete them, or keep them."
            )),
            tone: CardTone::Info,
            task_id: None,
            situation_id: None,
            priority: Priority::P3,
            links: vec![],
            checks: vec![],
            facts,
            actions: vec![NextStep {
                label: if n == 1 { "Delete it".into() } else { format!("Delete these {n}") },
                detail: Some("Their commits go too; a worktree with work not committed stays".into()),
                instructions: None,
                url: None,
                after: None,
                continue_on: None,
                project: None,
                run: Some("delete_branches".into()),
                taken: None,
            }],
            visual: None,
            signal_id: None,
            keep: false,
            project: None,
            refs: vec![],
            origin: None,
            reply: None,
            artifacts: vec![],
            by: pico_protocol::CardBy::Rule,
        };
        self.store.show_card(&card, now).await?;
        Ok(())
    }

    /// Delete the branches the housekeeping card lists (unless work in one started again).
    async fn delete_old_branches(&mut self) -> Result<String> {
        let listed: Vec<OldBranch> =
            self.store.meta(OLD_BRANCHES).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        let tasks = self.store.tasks_with_worktrees().await?;
        let now = self.now();
        let (mut deleted, mut kept) = (0, vec![]);
        for b in listed {
            let owner =
                tasks.iter().find(|t| t.worktree.as_ref().is_some_and(|w| w.branch == b.branch && w.repo == b.repo));
            if owner.is_some_and(|t| t.status.is_open()) {
                continue;
            }
            let w = owner.and_then(|t| t.worktree.clone());
            match tokio::task::spawn_blocking(move || worktree::delete_branch(&b, w.as_ref())).await {
                Ok(Ok(())) => deleted += 1,
                Ok(Err(e)) => kept.push(e),
                Err(e) => kept.push(e.to_string()),
            }
        }
        self.store.set_meta(OLD_BRANCHES, "[]").await?;
        self.store.dismiss_card_key(HOUSEKEEPING, now).await?;
        let entry = json!({"deleted": deleted, "kept": kept});
        self.store.append_log(now, "old_branches_deleted", None, &entry).await?;
        let mut said =
            if deleted == 1 { "Deleted 1 old branch.".to_string() } else { format!("Deleted {deleted} old branches.") };
        if !kept.is_empty() {
            said.push_str(&format!(" Kept: {}.", kept.join("; ")));
        }
        Ok(said)
    }
}
