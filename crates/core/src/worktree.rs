//! A git worktree per task (`docs/design.md`, A worktree per worker): work in a git repo runs
//! in a checkout of its own, on a branch of its own, outside your folder, so two tasks in one
//! repo can't collide and neither touches what you have open. Each project can turn them off,
//! copy files git doesn't have into each new one (`.env`) and run a script that readies it
//! (`bun install`): its setup (Settings → Projects).
//!
//! Every git call is `git -C <dir> …` with arguments, never through a shell; only a project's
//! setup script, which you wrote, runs in one.

use async_trait::async_trait;
use pico_agents::{AgentError, Backend, Event, Events, Session, StartOptions};
use pico_protocol::{Landing, ProjectSetup, Task, TaskStatus, Worktree};
use pico_store::Store;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::mpsc;

const SETUPS: &str = "project_setups";

/// How long a setup script may run before it's stopped.
pub const SETUP_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// Branches Pico makes start with this.
pub const BRANCH_PREFIX: &str = "pico/";

/// Each project's setup, as you set it.
pub async fn setups(store: &Store) -> pico_store::Result<Vec<ProjectSetup>> {
    Ok(store.meta(SETUPS).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `all` (names trimmed; a project named twice keeps the last; one left at the defaults,
/// worktrees on, nothing to copy or run and landing as it comes, is dropped).
pub async fn save_setups(store: &Store, all: &[ProjectSetup]) -> pico_store::Result<Vec<ProjectSetup>> {
    let mut clean: Vec<ProjectSetup> = vec![];
    for s in all {
        let project = s.project.trim().to_string();
        let mut copy: Vec<String> = vec![];
        for c in s.copy.iter().map(|c| c.trim().to_string()) {
            if !c.is_empty() && !copy.contains(&c) {
                copy.push(c);
            }
        }
        let script = s.script.trim().to_string();
        let default = s.worktrees && copy.is_empty() && script.is_empty() && s.landing == Landing::Auto;
        if project.is_empty() || default {
            clean.retain(|c| !c.project.eq_ignore_ascii_case(&project));
            continue;
        }
        clean.retain(|c| !c.project.eq_ignore_ascii_case(&project));
        clean.push(ProjectSetup { project, worktrees: s.worktrees, copy, script, landing: s.landing });
    }
    store.set_meta(SETUPS, &serde_json::to_string(&clean).unwrap_or_else(|_| "[]".into())).await?;
    Ok(clean)
}

/// Change one project's setup, keeping the rest.
pub async fn set_setup(store: &Store, setup: ProjectSetup) -> pico_store::Result<Vec<ProjectSetup>> {
    let mut all = setups(store).await?;
    all.retain(|s| !s.project.eq_ignore_ascii_case(setup.project.trim()));
    all.push(setup);
    save_setups(store, &all).await
}

/// The setup for work in a project known by any of `names` (its folder's name, what you call it).
pub fn setup_for<'a>(all: &'a [ProjectSetup], names: &[String]) -> Option<&'a ProjectSetup> {
    all.iter().find(|s| names.iter().any(|n| n.eq_ignore_ascii_case(&s.project)))
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("couldn't run git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { format!("git {} failed", args.join(" ")) } else { err })
    }
}

fn has_ref(repo: &Path, name: &str) -> bool {
    git(repo, &["rev-parse", "--verify", "--quiet", name]).is_ok()
}

/// The top folder of the git checkout `dir` is in (not a worktree Pico made), if it's in one.
pub fn top_level(dir: &Path) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    let top = git(dir, &["rev-parse", "--show-toplevel"]).ok().filter(|t| !t.is_empty())?;
    Some(PathBuf::from(top))
}

/// The checkout's own git folder, which its worktrees share: where their commits are written.
pub fn common_dir(dir: &Path) -> Option<PathBuf> {
    let d = git(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"]).ok()?;
    Some(PathBuf::from(d))
}

/// What new work starts from: the repo's default branch (origin's, else `main` or `master`), as
/// your checkout has it; else what's checked out.
pub fn default_base(repo: &Path) -> String {
    let origin = git(repo, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).ok();
    let named = origin.as_deref().and_then(|o| o.strip_prefix("origin/")).map(str::to_string);
    for b in named.into_iter().chain(["main".to_string(), "master".to_string()]) {
        if has_ref(repo, &format!("refs/heads/{b}")) {
            // Yours, unless origin's is the same with more on top (you haven't pulled).
            let theirs = format!("origin/{b}");
            let behind = has_ref(repo, &format!("refs/remotes/{theirs}"))
                && git(repo, &["merge-base", "--is-ancestor", &b, &theirs]).is_ok()
                && git(repo, &["rev-parse", &b]).ok() != git(repo, &["rev-parse", &theirs]).ok();
            return if behind { theirs } else { b };
        }
        if has_ref(repo, &format!("refs/remotes/origin/{b}")) {
            return format!("origin/{b}");
        }
    }
    match git(repo, &["rev-parse", "--abbrev-ref", "HEAD"]) {
        Ok(b) if b != "HEAD" && !b.is_empty() => b,
        _ => git(repo, &["rev-parse", "HEAD"]).unwrap_or_else(|_| "HEAD".into()),
    }
}

/// Bring origin's default branch up to date before new work starts from it: a few seconds at
/// most, and offline (or without an origin) nothing. Never asks for a password.
pub async fn fetch_default(dir: &Path) {
    let Some(top) = top_level(dir) else { return };
    if git(&top, &["remote", "get-url", "origin"]).is_err() {
        return;
    }
    let origin = git(&top, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).ok();
    let branch = origin.as_deref().and_then(|o| o.strip_prefix("origin/")).unwrap_or("main").to_string();
    let mut cmd = tokio::process::Command::new("git");
    cmd.arg("-C")
        .arg(&top)
        .args(["fetch", "--quiet", "--no-tags", "origin", &branch])
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    if std::env::var_os("GIT_SSH_COMMAND").is_none() {
        cmd.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes -o ConnectTimeout=4");
    }
    let _ = tokio::time::timeout(Duration::from_secs(5), cmd.status()).await;
}

/// Where task `name`'s worktree goes for work in `dir`, and its branch, when `dir` is in a git
/// checkout: `<root>/<repo>/<name>` on `pico/<name>`, from `base` or the default branch.
pub fn plan(root: &Path, dir: &Path, name: &str, base: Option<&str>) -> Option<Worktree> {
    let top = top_level(dir)?;
    // A folder inside the checkout: the worker runs in the same folder of the worktree.
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let sub = canon(dir).strip_prefix(canon(&top)).map(Path::to_path_buf).unwrap_or_default();
    // Your checkout as you name it (git gives it with links resolved: `/private/var` for `/var`).
    let mut given = dir.to_path_buf();
    for _ in sub.components() {
        given.pop();
    }
    let top = if canon(&given) == canon(&top) { given } else { top };
    let project = top.file_name()?.to_string_lossy().into_owned();
    let path = root.join(&project).join(name);
    let base = base.map(str::trim).filter(|b| !b.is_empty()).map_or_else(|| default_base(&top), str::to_string);
    Some(Worktree {
        repo: top.display().to_string(),
        dir: path.join(sub).display().to_string(),
        path: path.display().to_string(),
        branch: format!("{BRANCH_PREFIX}{name}"),
        base,
    })
}

/// Whether the worktree is on disk.
pub fn exists(w: &Worktree) -> bool {
    Path::new(&w.path).join(".git").exists()
}

/// Make the worktree, unless it's there: on a new branch from its base, or on its branch again
/// if that's left from before (the worktree was tidied away and the work continues). `true` when
/// it made it.
pub fn create(w: &Worktree) -> Result<bool, String> {
    if exists(w) {
        return Ok(false);
    }
    let repo = Path::new(&w.repo);
    let path = Path::new(&w.path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("couldn't make {}: {e}", parent.display()))?;
    }
    // A worktree removed by hand is still registered until pruned.
    let _ = git(repo, &["worktree", "prune"]);
    let at = w.path.as_str();
    if has_ref(repo, &format!("refs/heads/{}", w.branch)) {
        git(repo, &["worktree", "add", at, &w.branch])?;
    } else {
        git(repo, &["worktree", "add", "-b", &w.branch, at, &w.base])?;
    }
    Ok(true)
}

/// How far a worktree has come: files not committed, and commits its base doesn't have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    pub exists: bool,
    pub uncommitted: u32,
    pub ahead: u32,
}

pub fn state(w: &Worktree) -> State {
    let exists = exists(w);
    let uncommitted = if exists {
        git(Path::new(&w.path), &["status", "--porcelain"]).map_or(0, |s| count(s.lines().filter(|l| !l.is_empty())))
    } else {
        0
    };
    let range = format!("{}..{}", w.base, w.branch);
    let ahead = git(Path::new(&w.repo), &["rev-list", "--count", &range]).ok().and_then(|n| n.parse().ok());
    State { exists, uncommitted, ahead: ahead.unwrap_or(0) }
}

fn count(it: impl Iterator) -> u32 {
    u32::try_from(it.count()).unwrap_or(u32::MAX)
}

/// Remove the worktree (never one with work not committed, unless `force`), and its branch when
/// it has nothing its base doesn't (`git branch -d` refuses an unmerged one anyway). A branch
/// with commits stays, so the work can pick up again.
pub fn remove(w: &Worktree, force: bool) -> Result<(), String> {
    let repo = Path::new(&w.repo);
    let s = state(w);
    if s.exists {
        if s.uncommitted > 0 && !force {
            let files = if s.uncommitted == 1 { "1 file" } else { &format!("{} files", s.uncommitted) };
            return Err(format!("{files} not committed in {}", w.path));
        }
        let mut args = vec!["worktree", "remove"];
        if force {
            args.push("--force");
        }
        args.push(&w.path);
        git(repo, &args)?;
    }
    let _ = git(repo, &["worktree", "prune"]);
    if s.ahead == 0 && w.branch.starts_with(BRANCH_PREFIX) {
        let _ = git(repo, &["branch", "-d", &w.branch]);
    }
    Ok(())
}

/// Copy `files` (relative to your checkout; ones git doesn't have, like `.env`) into the new
/// worktree, where they aren't already. Returns what it couldn't.
pub fn copy_files(w: &Worktree, files: &[String]) -> Vec<String> {
    let mut failed = vec![];
    for f in files {
        let rel = Path::new(f.trim());
        let safe = !rel.as_os_str().is_empty() && rel.components().all(|c| matches!(c, Component::Normal(_)));
        if !safe {
            failed.push(format!("{f}: not a path inside the project"));
            continue;
        }
        let (from, to) = (Path::new(&w.repo).join(rel), Path::new(&w.path).join(rel));
        if !from.exists() || to.exists() {
            continue;
        }
        if let Err(e) = copy_path(&from, &to) {
            failed.push(format!("{f}: {e}"));
        }
    }
    failed
}

fn copy_path(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy_path(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(from, to).map(|_| ())
    }
}

/// How a setup script ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub ok: bool,
    /// The end of what it printed.
    pub tail: String,
}

/// Run a project's setup `script` in the new worktree, with `$PICO_REPO` (your checkout),
/// `$PICO_WORKTREE` and `$PICO_BRANCH` set; stopped after [`SETUP_TIMEOUT`].
pub async fn run_script(w: &Worktree, script: &str, env: &[(String, String)]) -> Ran {
    let mut cmd = tokio::process::Command::new("/bin/sh");
    cmd.arg("-c")
        .arg(script)
        .current_dir(&w.path)
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .env("PICO_REPO", &w.repo)
        .env("PICO_WORKTREE", &w.path)
        .env("PICO_BRANCH", &w.branch)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    let run = async {
        let out = cmd.output().await.map_err(|e| format!("couldn't run it: {e}"))?;
        let mut all = String::from_utf8_lossy(&out.stdout).into_owned();
        all.push_str(&String::from_utf8_lossy(&out.stderr));
        Ok::<_, String>((out.status.success(), tail(&all, 1500), out.status.code()))
    };
    match tokio::time::timeout(SETUP_TIMEOUT, run).await {
        Ok(Ok((ok, tail, code))) => {
            let tail = if ok { tail } else { format!("exit {}\n{tail}", code.map_or("?".into(), |c| c.to_string())) };
            Ran { ok, tail }
        }
        Ok(Err(e)) => Ran { ok: false, tail: e },
        Err(_) => Ran { ok: false, tail: format!("stopped after {} minutes", SETUP_TIMEOUT.as_secs() / 60) },
    }
}

fn tail(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.len() <= max {
        return s.to_string();
    }
    let mut start = s.len() - max;
    while !s.is_char_boundary(start) {
        start += 1;
    }
    format!("…{}", &s[start..])
}

/// What has to happen before a worker in a worktree starts: the worktree made, if it isn't
/// there, and when it's new, its project's setup.
#[derive(Debug, Clone)]
pub struct Prep {
    pub worktree: Worktree,
    pub setup: Option<ProjectSetup>,
    /// For the setup script: the worker's own environment (`PATH`, `TZ`).
    pub env: Vec<(String, String)>,
}

/// A backend whose sessions first make their worktree and run its setup ([`Prep`]), reported as
/// the worker's first steps (`Setup`), then start the agent. A setup that fails doesn't stop the
/// work: the worker hears what went wrong, first thing. A worktree that can't be made ends the
/// session, as an agent that can't start does.
pub struct Prepared {
    inner: Arc<dyn Backend>,
    prep: Prep,
}

impl Prepared {
    pub fn new(inner: Arc<dyn Backend>, prep: Prep) -> Prepared {
        Prepared { inner, prep }
    }
}

#[async_trait]
impl Backend for Prepared {
    fn name(&self) -> &str {
        self.inner.name()
    }

    async fn start(&self, opts: StartOptions) -> Result<(Box<dyn Session>, Events), AgentError> {
        if exists(&self.prep.worktree) {
            return self.inner.start(opts).await;
        }
        let (tx, rx) = mpsc::channel(64);
        let shared = Arc::new(Shared::default());
        let job =
            tokio::spawn(prepare_then_start(self.inner.clone(), self.prep.clone(), opts, tx.clone(), shared.clone()));
        *shared.job.lock().unwrap_or_else(PoisonError::into_inner) = Some(job.abort_handle());
        Ok((Box::new(PreparedSession { shared, tx }), rx))
    }
}

#[derive(Default)]
struct Shared {
    /// The agent's session, once it started.
    session: Mutex<Option<Arc<dyn Session>>>,
    stopped: AtomicBool,
    job: Mutex<Option<tokio::task::AbortHandle>>,
}

impl Shared {
    fn session(&self) -> Option<Arc<dyn Session>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

struct PreparedSession {
    shared: Arc<Shared>,
    tx: mpsc::Sender<Event>,
}

#[async_trait]
impl Session for PreparedSession {
    async fn prompt(&self, text: &str) -> Result<(), AgentError> {
        match self.shared.session() {
            Some(s) => s.prompt(text).await,
            None => Err(AgentError::Unavailable("its worktree is still being set up".into())),
        }
    }

    async fn interrupt(&self) -> Result<(), AgentError> {
        match self.shared.session() {
            Some(s) => s.interrupt().await,
            None => Ok(()),
        }
    }

    async fn stop(&self) {
        self.shared.stopped.store(true, Ordering::SeqCst);
        if let Some(s) = self.shared.session() {
            return s.stop().await;
        }
        // Still setting up: stop that (its script with it), and say the session ended.
        let job = self.shared.job.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(job) = job {
            job.abort();
            let _ = self.tx.send(Event::Exited { code: None, stderr_tail: String::new() }).await;
        }
    }

    fn native_id(&self) -> Option<String> {
        self.shared.session().and_then(|s| s.native_id())
    }
}

async fn prepare_then_start(
    inner: Arc<dyn Backend>,
    prep: Prep,
    mut opts: StartOptions,
    tx: mpsc::Sender<Event>,
    shared: Arc<Shared>,
) {
    let w = prep.worktree.clone();
    let step = |id: &str, command: String| Event::ToolUse {
        id: id.into(),
        name: "Setup".into(),
        input: serde_json::json!({"command": command}),
    };
    let done = |id: &str, ok: bool, content: String| Event::ToolResult { id: id.into(), is_error: !ok, content };
    let made_by = format!("git worktree add {} {} (from {})", w.path, w.branch, w.base);
    let _ = tx.send(step("pico-worktree", made_by)).await;
    let made = {
        let w = w.clone();
        tokio::task::spawn_blocking(move || create(&w)).await.unwrap_or_else(|e| Err(e.to_string()))
    };
    let made = match made {
        Ok(made) => {
            let _ = tx.send(done("pico-worktree", true, format!("{} on {}", w.path, w.branch))).await;
            made
        }
        Err(e) => {
            let _ = tx.send(done("pico-worktree", false, e.clone())).await;
            let stderr_tail = format!("couldn't make its worktree: {e}");
            let _ = tx.send(Event::Exited { code: None, stderr_tail }).await;
            return;
        }
    };
    let mut notes = vec![];
    if let Some(setup) = prep.setup.as_ref().filter(|_| made) {
        let failed = copy_files(&w, &setup.copy);
        if !failed.is_empty() {
            notes.push(format!("These files couldn't be copied from the user's checkout: {}.", failed.join("; ")));
        }
        if !setup.script.trim().is_empty() {
            let _ = tx.send(step("pico-setup", setup.script.clone())).await;
            let ran = run_script(&w, &setup.script, &prep.env).await;
            let _ = tx.send(done("pico-setup", ran.ok, ran.tail.clone())).await;
            if !ran.ok {
                notes.push(format!(
                    "The project's setup script (Settings → Projects) failed in your worktree:\n```\n{}\n```\nIf \
                     the work needs what it does, do that yourself first, and say in your report what went wrong.",
                    ran.tail
                ));
            }
        }
    }
    if shared.stopped.load(Ordering::SeqCst) {
        let _ = tx.send(Event::Exited { code: None, stderr_tail: String::new() }).await;
        return;
    }
    if !notes.is_empty() {
        opts.prompt = format!("{}\n\n{}", notes.join("\n\n"), opts.prompt);
    }
    match inner.start(opts).await {
        Ok((session, mut events)) => {
            let session: Arc<dyn Session> = Arc::from(session);
            *shared.session.lock().unwrap_or_else(PoisonError::into_inner) = Some(session.clone());
            if shared.stopped.load(Ordering::SeqCst) {
                session.stop().await;
            }
            while let Some(e) = events.recv().await {
                if tx.send(e).await.is_err() {
                    break;
                }
            }
        }
        Err(e) => {
            let _ = tx.send(Event::Exited { code: None, stderr_tail: e.to_string() }).await;
        }
    }
}

/// What the worker is told about its worktree.
pub fn brief(w: &Worktree, landing: Landing) -> String {
    let done = match resolve(landing, w) {
        Landing::Pr => format!(
            "When the work is done, push {branch} and open a pull request into {target} (`gh pr create`), and \
             give its link as your proof.",
            branch = w.branch,
            target = target_of(&w.base),
        ),
        _ => "Don't push it: the user lands it from your card.".to_string(),
    };
    format!(
        "You work in your own git worktree, {path}, on the branch {branch}, made from {base}. The user's own \
         checkout is {repo}: don't change anything there (edits to it are refused); read it if you need to. \
         Commit your work on {branch} as you go, with clear messages. Don't switch branches, merge, rebase \
         onto other branches or delete branches: Pico looks after the branch and the worktree. {done}",
        path = w.path,
        branch = w.branch,
        base = w.base,
        repo = w.repo,
    )
}

/// `landing` worked out for `w`'s repo: Auto is a pull request on GitHub, else Merge.
pub fn resolve(landing: Landing, w: &Worktree) -> Landing {
    match landing {
        Landing::Auto if crate::refs::github_repo(&w.repo).is_some() => Landing::Pr,
        Landing::Auto => Landing::Merge,
        other => other,
    }
}

/// The branch work lands in: its base, as your checkout has it (`main` for `origin/main`).
pub fn target_of(base: &str) -> &str {
    base.strip_prefix("origin/").unwrap_or(base)
}

/// Commits on `base` since the branch left it.
pub fn behind(w: &Worktree) -> u32 {
    let range = format!("{}..{}", w.branch, w.base);
    git(Path::new(&w.repo), &["rev-list", "--count", &range]).ok().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// How landing a branch went wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotLanded {
    /// Rebasing onto the target stopped on these files (the rebase was undone).
    Conflict(Vec<String>),
    /// Git refused, or there's something in the way, in a line.
    Refused(String),
}

/// What landing did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landed {
    pub target: String,
    /// The target's new commit, short.
    pub commit: String,
    /// Pushing it failed, with git's words (it's merged locally all the same).
    pub push_failed: Option<String>,
}

/// Land the worktree's branch: rebase it onto its target in the worktree (a conflict undoes
/// the rebase and says where), fast-forward the target (in your checkout when it's checked out
/// there, which git refuses rather than overwrite your changes; else the branch alone), push
/// it if `push`, then remove the worktree and the branch. Never with work not committed.
pub fn land(w: &Worktree, push: bool) -> Result<Landed, NotLanded> {
    let repo = Path::new(&w.repo);
    let target = target_of(&w.base).to_string();
    if !has_ref(repo, &format!("refs/heads/{target}")) {
        return Err(NotLanded::Refused(format!("{target} isn't a branch in {}", w.repo)));
    }
    create(w).map_err(NotLanded::Refused)?;
    let s = state(w);
    if s.uncommitted > 0 {
        return Err(NotLanded::Refused(format!("{} not committed in its worktree", files(s.uncommitted))));
    }
    let wt = Path::new(&w.path);
    if git(wt, &["rebase", &target]).is_err() {
        let conflicted = git(wt, &["diff", "--name-only", "--diff-filter=U"]).unwrap_or_default();
        let _ = git(wt, &["rebase", "--abort"]);
        return Err(NotLanded::Conflict(conflicted.lines().map(str::to_string).collect()));
    }
    let checked_out = git(repo, &["symbolic-ref", "--short", "HEAD"]).ok().as_deref() == Some(target.as_str());
    let moved = if checked_out {
        git(repo, &["merge", "--ff-only", &w.branch])
    } else {
        git(repo, &["fetch", ".", &format!("{}:{target}", w.branch)])
    };
    moved.map_err(|e| NotLanded::Refused(format!("{target} couldn't move on: {}", first_line(&e))))?;
    let commit = git(repo, &["rev-parse", "--short", &target]).unwrap_or_default();
    let push_failed = push.then(|| git(repo, &["push", "origin", &target]).err().map(|e| first_line(&e))).flatten();
    let _ = remove(w, false);
    Ok(Landed { target, commit, push_failed })
}

fn first_line(s: &str) -> String {
    s.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or(s).trim().to_string()
}

/// `1 file`, `3 files`.
pub fn files(n: u32) -> String {
    if n == 1 { "1 file".into() } else { format!("{n} files") }
}

/// A branch of Pico's nobody has touched in a while.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OldBranch {
    pub repo: String,
    pub branch: String,
    /// Days since its last commit.
    pub days: i64,
}

/// `repo`'s `pico/*` branches whose last commit is older than `days`, other than `in_use`.
pub fn old_branches(repo: &Path, in_use: &[String], now: pico_protocol::Time, days: i64) -> Vec<OldBranch> {
    let refs = format!("refs/heads/{BRANCH_PREFIX}");
    let Ok(out) = git(repo, &["for-each-ref", "--format=%(refname:short) %(committerdate:unix)", &refs]) else {
        return vec![];
    };
    out.lines()
        .filter_map(|l| {
            let (branch, at) = l.rsplit_once(' ')?;
            let age = (now.timestamp() - at.parse::<i64>().ok()?) / 86_400;
            (age >= days && !in_use.iter().any(|b| b == branch)).then(|| OldBranch {
                repo: repo.display().to_string(),
                branch: branch.to_string(),
                days: age,
            })
        })
        .collect()
}

/// Delete an old branch, and its worktree if it has a clean one (one with work not committed
/// stays, and so does its branch).
pub fn delete_branch(b: &OldBranch, worktree: Option<&Worktree>) -> Result<(), String> {
    let repo = Path::new(&b.repo);
    if let Some(w) = worktree.filter(|w| exists(w)) {
        if state(w).uncommitted > 0 {
            return Err(format!("{}: {} not committed", b.branch, files(state(w).uncommitted)));
        }
        git(repo, &["worktree", "remove", &w.path])?;
    }
    let _ = git(repo, &["worktree", "prune"]);
    git(repo, &["branch", "-D", &b.branch]).map(|_| ())
}

/// Tools that change files.
const EDIT_TOOLS: [&str; 4] = ["Edit", "Write", "MultiEdit", "NotebookEdit"];

/// Why a worker in worktree `w` may not use `tool` this way, if it may not: it would change
/// your checkout (an edit to a file in it, or a command that names it) instead of its own
/// worktree.
pub fn outside(w: &Worktree, tool: &str, input: &Value) -> Option<String> {
    let repo = w.repo.trim_end_matches('/');
    let own = w.path.trim_end_matches('/');
    if repo.is_empty() || own.starts_with(&format!("{repo}/")) {
        return None;
    }
    let refused = || {
        Some(format!(
            "You work in your own worktree, {own}, not in the user's checkout, {repo}. Do this in the \
             worktree instead (the same files are there)."
        ))
    };
    if EDIT_TOOLS.contains(&tool) {
        let path = input.get("file_path").or_else(|| input.get("notebook_path")).and_then(Value::as_str)?;
        let p = Path::new(path);
        return (p.is_absolute() && p.starts_with(repo) && !p.starts_with(own)).then(refused).flatten();
    }
    if tool == "Bash" {
        let command = input.get("command").and_then(Value::as_str)?;
        return names_path(command, repo).then(refused).flatten();
    }
    None
}

/// Whether `command` names `path` (itself, or something in it), not just a longer name that
/// starts the same (`~/code/app-old` for `~/code/app`).
fn names_path(command: &str, path: &str) -> bool {
    command.match_indices(path).any(|(i, _)| {
        let before = command[..i].chars().next_back();
        let after = command[i + path.len()..].chars().next();
        let starts = before.is_none_or(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '=' | '(' | ':' | '`'));
        let ends = after.is_none_or(|c| c.is_whitespace() || matches!(c, '/' | '"' | '\'' | ';' | '&' | '|' | ')'));
        starts && ends
    })
}

/// Claude Code deny rules that keep a worker in worktree `w` from editing your checkout, even
/// with edits allowed (`//` is an absolute path in its rules).
pub fn deny_rules(w: &Worktree) -> Vec<String> {
    let repo = w.repo.trim_end_matches('/');
    if repo.is_empty() || w.path.starts_with(&format!("{repo}/")) {
        return vec![];
    }
    vec![format!("Edit(/{repo}/**)")]
}

/// Whether finished work's worktree can go now: the task is over, nothing's uncommitted, and
/// its branch has nothing its base doesn't (it landed, or nothing was done) or it has waited
/// `idle_days` since (its branch stays then).
pub fn can_tidy(task: &Task, s: State, now: pico_protocol::Time, idle_days: i64) -> bool {
    let over = matches!(task.status, TaskStatus::Done | TaskStatus::Failed | TaskStatus::Stopped);
    over && s.exists
        && s.uncommitted == 0
        && (s.ahead == 0 || now - task.updated_at > chrono::TimeDelta::days(idle_days))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sh(dir: &Path, args: &[&str]) {
        git(dir, args).unwrap();
    }

    /// A repo with one commit on `main`, and where its worktrees go.
    fn repo() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("app");
        std::fs::create_dir_all(repo.join("web")).unwrap();
        sh(&repo, &["init", "-q", "-b", "main"]);
        sh(&repo, &["config", "user.email", "test@example.com"]);
        sh(&repo, &["config", "user.name", "Test"]);
        std::fs::write(repo.join("web/index.html"), "hi").unwrap();
        std::fs::write(repo.join(".gitignore"), ".env\n").unwrap();
        std::fs::write(repo.join(".env"), "SECRET=1").unwrap();
        sh(&repo, &["add", "."]);
        sh(&repo, &["commit", "-q", "-m", "first"]);
        let root = tmp.path().join("worktrees");
        (tmp, repo, root)
    }

    #[test]
    fn work_in_a_repo_gets_a_worktree_on_its_own_branch() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo.join("web"), "t4-fix-the-page", None).unwrap();
        assert_eq!((w.branch.as_str(), w.base.as_str()), ("pico/t4-fix-the-page", "main"));
        assert!(w.dir.ends_with("app/t4-fix-the-page/web"), "{}", w.dir);
        assert!(create(&w).unwrap());
        assert!(!create(&w).unwrap(), "made once");
        assert!(Path::new(&w.dir).join("index.html").exists());
        assert_eq!(state(&w), State { exists: true, uncommitted: 0, ahead: 0 });
        assert!(plan(&root, &root, "t5", None).is_none(), "not a repo");
    }

    #[test]
    fn its_commits_count_and_uncommitted_work_is_never_removed() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        let wt = Path::new(&w.path);
        std::fs::write(wt.join("new.txt"), "x").unwrap();
        assert_eq!(state(&w).uncommitted, 1);
        assert!(remove(&w, false).unwrap_err().contains("1 file not committed"));
        sh(wt, &["add", "."]);
        sh(wt, &["commit", "-q", "-m", "new"]);
        assert_eq!(state(&w), State { exists: true, uncommitted: 0, ahead: 1 });
        // Removed, the branch stays; the work continues where it was.
        remove(&w, false).unwrap();
        assert!(!exists(&w));
        assert!(has_ref(&repo, "refs/heads/pico/t4-x"));
        assert!(create(&w).unwrap());
        assert!(wt.join("new.txt").exists());
    }

    #[test]
    fn a_worktree_with_nothing_done_goes_with_its_branch() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        remove(&w, false).unwrap();
        assert!(!has_ref(&repo, "refs/heads/pico/t4-x"));
    }

    #[tokio::test]
    async fn setup_copies_files_and_runs_its_script_in_the_worktree() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        assert!(copy_files(&w, &[".env".into(), "../x".into()]).iter().any(|f| f.starts_with("../x")));
        assert_eq!(std::fs::read_to_string(Path::new(&w.path).join(".env")).unwrap(), "SECRET=1");
        let ran = run_script(&w, "echo \"$PICO_BRANCH\" > made.txt && echo ready", &[]).await;
        assert_eq!(ran, Ran { ok: true, tail: "ready".into() });
        assert_eq!(std::fs::read_to_string(Path::new(&w.path).join("made.txt")).unwrap(), "pico/t4-x\n");
        let failed = run_script(&w, "echo nope >&2; exit 3", &[]).await;
        assert_eq!(failed, Ran { ok: false, tail: "exit 3\nnope".into() });
    }

    #[test]
    fn a_worker_may_not_change_your_checkout() {
        let w = Worktree {
            repo: "/code/app".into(),
            path: "/home/.pico/worktrees/app/t4".into(),
            dir: "/home/.pico/worktrees/app/t4".into(),
            branch: "pico/t4".into(),
            base: "main".into(),
        };
        assert!(outside(&w, "Edit", &json!({"file_path": "/code/app/src/a.rs"})).is_some());
        assert!(outside(&w, "Edit", &json!({"file_path": "/home/.pico/worktrees/app/t4/src/a.rs"})).is_none());
        assert!(outside(&w, "Write", &json!({"file_path": "/code/app-old/a.rs"})).is_none());
        assert!(outside(&w, "Bash", &json!({"command": "cd /code/app && git checkout main"})).is_some());
        assert!(outside(&w, "Bash", &json!({"command": "rm -rf \"/code/app\""})).is_some());
        assert!(outside(&w, "Bash", &json!({"command": "ls /code/app-old /code/apps"})).is_none());
        assert!(outside(&w, "Read", &json!({"file_path": "/code/app/README.md"})).is_none(), "reading is fine");
        assert_eq!(deny_rules(&w), ["Edit(//code/app/**)"]);
    }

    #[tokio::test]
    async fn setups_are_kept_per_project() {
        let store = Store::in_memory().await.unwrap();
        let s = |p: &str, script: &str| ProjectSetup {
            project: p.into(),
            worktrees: true,
            copy: vec![".env".into(), " .env ".into()],
            script: script.into(),
            landing: Landing::Auto,
        };
        save_setups(&store, &[s(" app ", "bun install"), s("", "x")]).await.unwrap();
        let saved = set_setup(&store, s("lines", "cargo fetch")).await.unwrap();
        assert_eq!(saved.iter().map(|s| s.project.as_str()).collect::<Vec<_>>(), ["app", "lines"]);
        assert_eq!(saved[0].copy, [".env"]);
        let off = ProjectSetup {
            project: "app".into(),
            worktrees: true,
            copy: vec![],
            script: String::new(),
            landing: Landing::Auto,
        };
        assert_eq!(set_setup(&store, off).await.unwrap().len(), 1, "back to the defaults: dropped");
        assert_eq!(setup_for(&setups(&store).await.unwrap(), &["Lines".into()]).unwrap().script, "cargo fetch");
    }

    fn commit(dir: &Path, file: &str, text: &str, msg: &str) {
        std::fs::write(dir.join(file), text).unwrap();
        sh(dir, &["add", "."]);
        sh(dir, &["commit", "-q", "-m", msg]);
    }

    #[test]
    fn landing_rebases_onto_main_moves_main_on_and_tidies_up() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        commit(Path::new(&w.path), "new.txt", "x", "add new");
        // main moved on meanwhile, elsewhere: the branch goes on top of it.
        commit(&repo, "other.txt", "y", "other");
        assert_eq!(behind(&w), 1);
        let landed = land(&w, false).unwrap();
        assert_eq!((landed.target.as_str(), landed.push_failed), ("main", None));
        assert!(repo.join("new.txt").exists(), "your checkout is on main: it moved on");
        assert_eq!(git(&repo, &["log", "-1", "--format=%s"]).unwrap(), "add new");
        assert!(!exists(&w) && !has_ref(&repo, "refs/heads/pico/t4-x"));
    }

    #[test]
    fn a_conflict_undoes_the_rebase_and_says_where() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        commit(Path::new(&w.path), "web/index.html", "theirs", "change");
        commit(&repo, "web/index.html", "mine", "mine");
        assert_eq!(land(&w, false), Err(NotLanded::Conflict(vec!["web/index.html".into()])));
        assert_eq!(git(Path::new(&w.path), &["status", "--porcelain"]).unwrap(), "", "back as it was");
        assert_eq!(std::fs::read_to_string(repo.join("web/index.html")).unwrap(), "mine");
    }

    #[test]
    fn landing_never_overwrites_your_changes() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        commit(Path::new(&w.path), "web/index.html", "theirs", "change");
        std::fs::write(repo.join("web/index.html"), "my edit, not committed").unwrap();
        assert!(matches!(land(&w, false), Err(NotLanded::Refused(_))));
        assert_eq!(std::fs::read_to_string(repo.join("web/index.html")).unwrap(), "my edit, not committed");
        // Its own work not committed: not landed either.
        std::fs::write(Path::new(&w.path).join("wip.txt"), "x").unwrap();
        assert_eq!(land(&w, false), Err(NotLanded::Refused("1 file not committed in its worktree".into())));
    }

    #[test]
    fn new_work_starts_from_origins_main_when_yours_is_behind() {
        let (tmp, origin, _root) = repo();
        let clone = tmp.path().join("clone");
        sh(tmp.path(), &["clone", "-q", origin.to_str().unwrap(), clone.to_str().unwrap()]);
        assert_eq!(default_base(&clone), "main");
        commit(&origin, "more.txt", "z", "more");
        sh(&clone, &["fetch", "-q", "origin"]);
        assert_eq!(default_base(&clone), "origin/main", "yours is behind");
        assert_eq!(target_of("origin/main"), "main");
    }

    #[test]
    fn old_branches_of_picos_come_up() {
        let (_tmp, repo, root) = repo();
        let w = plan(&root, &repo, "t4-x", None).unwrap();
        create(&w).unwrap();
        let now = chrono::Utc::now() + chrono::TimeDelta::days(40);
        let old = old_branches(&repo, &[], now, 30);
        assert_eq!(old.iter().map(|b| (b.branch.as_str(), b.days)).collect::<Vec<_>>(), [("pico/t4-x", 40)]);
        assert!(old_branches(&repo, &["pico/t4-x".into()], now, 30).is_empty(), "in use");
        delete_branch(&old[0], Some(&w)).unwrap();
        assert!(!exists(&w) && !has_ref(&repo, "refs/heads/pico/t4-x"));
    }

    #[test]
    fn the_worker_hears_how_its_work_lands() {
        let w = Worktree {
            repo: "/nowhere/app".into(),
            path: "/w/app/t4".into(),
            dir: "/w/app/t4".into(),
            branch: "pico/t4".into(),
            base: "origin/main".into(),
        };
        assert_eq!(resolve(Landing::Auto, &w), Landing::Merge, "not on GitHub");
        assert!(brief(&w, Landing::Auto).ends_with("Don't push it: the user lands it from your card."));
        assert!(brief(&w, Landing::Pr).contains("push pico/t4 and open a pull request into main"));
    }
}
