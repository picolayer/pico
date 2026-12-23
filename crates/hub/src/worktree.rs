//! A git worktree per task: work in a repo runs in a checkout of its own, on a branch of its own,
//! outside your folder, so two tasks in one repo can't collide and neither touches what you have
//! open.
//!
//! Every git call is `git -C <dir> …` with its arguments, never through a shell.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Branches Pico makes start with this.
const BRANCH_PREFIX: &str = "pico/";

/// How long bringing origin's branch up to date may take before new work starts from what's there.
const FETCH_TIMEOUT: Duration = Duration::from_secs(5);

/// A task's own checkout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worktree {
    /// Your checkout, whose worktree it is.
    pub repo: PathBuf,
    /// Its top folder.
    pub path: PathBuf,
    /// Where in it the work is: the same folder, when the project is a part of the repo.
    pub dir: PathBuf,
    pub branch: String,
    /// What it started from.
    pub base: String,
}

/// How far the work in a worktree has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Files not committed.
    pub uncommitted: usize,
    /// Commits its base doesn't have.
    pub commits: usize,
}

/// Git, run with `env` added to its environment (your login shell's `PATH`, for its hooks).
#[derive(Clone, Debug, Default)]
pub struct Git {
    pub env: Vec<(String, String)>,
}

impl Git {
    fn command(&self, dir: &Path, args: &[&str]) -> Command {
        let mut git = Command::new("git");
        git.arg("-C").arg(dir).args(args).envs(self.env.iter().map(|(k, v)| (k, v)));
        // Never waits for a password.
        git.env("GIT_TERMINAL_PROMPT", "0").stdin(Stdio::null());
        git
    }

    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        let out = self.command(dir, args).output().map_err(|e| format!("couldn't run git: {e}"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string());
        }
        let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if said.is_empty() { format!("git {} failed", args.join(" ")) } else { said })
    }

    fn has_ref(&self, repo: &Path, name: &str) -> bool {
        self.run(repo, &["rev-parse", "--verify", "--quiet", name]).is_ok()
    }

    /// The top folder of the checkout `dir` is in, if it's in one with something committed (a
    /// worktree starts from a commit).
    pub fn top_level(&self, dir: &Path) -> Option<PathBuf> {
        if !dir.is_dir() || !self.has_ref(dir, "HEAD") {
            return None;
        }
        self.run(dir, &["rev-parse", "--show-toplevel"]).ok().filter(|t| !t.is_empty()).map(PathBuf::from)
    }

    /// The git folder a checkout shares with its worktrees: where their commits are written.
    pub fn common_dir(&self, dir: &Path) -> Option<PathBuf> {
        self.run(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"]).ok().map(PathBuf::from)
    }

    /// Whether a commit in `dir` runs hooks of the repo's own.
    pub fn has_hooks(&self, dir: &Path) -> bool {
        let Ok(hooks) = self.run(dir, &["rev-parse", "--path-format=absolute", "--git-path", "hooks"]) else {
            return true;
        };
        // In the folder itself, a run could make them.
        if dir.canonicalize().is_ok_and(|d| Path::new(&hooks).starts_with(d)) {
            return true;
        }
        let Ok(entries) = std::fs::read_dir(hooks) else { return false };
        entries.flatten().any(|e| e.path().extension().is_none_or(|x| x != "sample"))
    }

    /// What new work starts from: the repo's default branch (origin's, else `main` or `master`),
    /// as your checkout has it, or as origin does when that's the same with more on top; else
    /// what's checked out.
    fn default_base(&self, repo: &Path) -> String {
        let origin = self.run(repo, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).ok();
        let named = origin.as_deref().and_then(|o| o.strip_prefix("origin/")).map(str::to_string);
        for b in named.into_iter().chain(["main".to_string(), "master".to_string()]) {
            let theirs = format!("origin/{b}");
            let has_theirs = self.has_ref(repo, &format!("refs/remotes/{theirs}"));
            if self.has_ref(repo, &format!("refs/heads/{b}")) {
                let behind = has_theirs && self.run(repo, &["merge-base", "--is-ancestor", &b, &theirs]).is_ok();
                return if behind { theirs } else { b };
            }
            if has_theirs {
                return theirs;
            }
        }
        self.run(repo, &["rev-parse", "HEAD"]).unwrap_or_else(|_| "HEAD".into())
    }

    /// Bring origin's default branch up to date, before new work starts from it: a few seconds at
    /// most, and nothing when offline or without an origin.
    pub fn fetch_default(&self, repo: &Path) {
        if self.run(repo, &["remote", "get-url", "origin"]).is_err() {
            return;
        }
        let origin = self.run(repo, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).ok();
        let branch = origin.as_deref().and_then(|o| o.strip_prefix("origin/")).unwrap_or("main").to_string();
        let mut fetch = self.command(repo, &["fetch", "--quiet", "--no-tags", "origin", &branch]);
        if std::env::var_os("GIT_SSH_COMMAND").is_none() {
            fetch.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes -o ConnectTimeout=4");
        }
        let Ok(mut child) = fetch.stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return };
        let started = Instant::now();
        while let Ok(None) = child.try_wait() {
            if started.elapsed() > FETCH_TIMEOUT {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Make a worktree for work called `name` in `dir` (a checkout, or a folder in one), under
    /// `root`: `<root>/<repo>/<name>`, on a new branch `pico/<name>` from the default branch. Never
    /// one that's there already, or on a branch that is: then `<name>-2`, and so on. `None` when
    /// `dir` isn't in a checkout.
    pub fn make(&self, root: &Path, dir: &Path, name: &str) -> Result<Option<Worktree>, String> {
        let Some(repo) = self.top_level(dir) else { return Ok(None) };
        // Both with links resolved, as git gives the first (`/private/var` for `/var`).
        let inside = std::fs::canonicalize(dir).ok();
        let sub = inside.as_deref().and_then(|d| d.strip_prefix(&repo).ok()).map(Path::to_path_buf).unwrap_or_default();
        let project = repo.file_name().map_or_else(|| "repo".into(), |n| n.to_string_lossy().into_owned());
        let folder = root.join(project);
        std::fs::create_dir_all(&folder).map_err(|e| format!("couldn't make {}: {e}", folder.display()))?;
        self.fetch_default(&repo);
        let base = self.default_base(&repo);
        // One removed by hand is still registered until pruned.
        let _ = self.run(&repo, &["worktree", "prune"]);
        let taken = |n: &str| folder.join(n).exists() || self.has_ref(&repo, &format!("refs/heads/{BRANCH_PREFIX}{n}"));
        let name = std::iter::once(name.to_string())
            .chain((2..100).map(|i| format!("{name}-{i}")))
            .find(|n| !taken(n))
            .ok_or_else(|| format!("there are too many worktrees called {name}"))?;
        let path = folder.join(&name);
        let branch = format!("{BRANCH_PREFIX}{name}");
        self.run(&repo, &["worktree", "add", "--quiet", "-b", &branch, &path.to_string_lossy(), &base])?;
        Ok(Some(Worktree { dir: path.join(sub), repo, path, branch, base }))
    }

    /// Put `w` back on its branch if its folder is gone (tidied away, and the work goes on).
    pub fn restore(&self, w: &Worktree) -> Result<(), String> {
        if w.path.join(".git").exists() {
            return Ok(());
        }
        let _ = self.run(&w.repo, &["worktree", "prune"]);
        let at = w.path.to_string_lossy().into_owned();
        if self.has_ref(&w.repo, &format!("refs/heads/{}", w.branch)) {
            self.run(&w.repo, &["worktree", "add", "--quiet", &at, &w.branch])?;
        } else {
            self.run(&w.repo, &["worktree", "add", "--quiet", "-b", &w.branch, &at, &w.base])?;
        }
        Ok(())
    }

    /// How far it's come. `None` when git can't say: then nothing may be assumed of it.
    pub fn progress(&self, w: &Worktree) -> Option<Progress> {
        let status = self.run(&w.path, &["status", "--porcelain"]).ok()?;
        let range = format!("{}..{}", w.base, w.branch);
        let commits = self.run(&w.repo, &["rev-list", "--count", &range]).ok()?.parse().ok()?;
        Some(Progress { uncommitted: status.lines().filter(|l| !l.is_empty()).count(), commits })
    }

    /// Remove a worktree nothing was done in, and its branch. One with anything in it stays: git
    /// itself refuses, both to remove it with files not committed and to delete a branch with
    /// commits of its own.
    pub fn tidy(&self, w: &Worktree) {
        if self.progress(w) != Some(Progress::default()) {
            return;
        }
        if self.run(&w.repo, &["worktree", "remove", &w.path.to_string_lossy()]).is_ok() {
            let _ = self.run(&w.repo, &["branch", "-d", &w.branch]);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    /// A repo with one commit on `main`, and where its worktrees go.
    fn repo() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().canonicalize().unwrap().join("app");
        std::fs::create_dir_all(repo.join("web")).unwrap();
        std::fs::write(repo.join("web/index.html"), "hi").unwrap();
        let git = Git::default();
        for args in [
            &["init", "-q", "-b", "main"][..],
            &["config", "user.email", "test@example.com"],
            &["config", "user.name", "Test"],
            &["add", "."],
            &["commit", "-q", "-m", "first"],
        ] {
            git.run(&repo, args).unwrap();
        }
        let root = tmp.path().canonicalize().unwrap().join("worktrees");
        (tmp, repo, root)
    }

    #[test]
    fn work_gets_a_checkout_and_a_branch_of_its_own_leaving_yours_alone() {
        let (_tmp, repo, root) = repo();
        std::fs::write(repo.join("web/index.html"), "yours, not committed").unwrap();
        let git = Git::default();
        let w = git.make(&root, &repo.join("web"), "t3-fix-it").unwrap().unwrap();
        assert_eq!((w.branch.as_str(), w.base.as_str()), ("pico/t3-fix-it", "main"));
        assert_eq!(w.dir, root.join("app/t3-fix-it/web"));
        assert_eq!(std::fs::read_to_string(w.dir.join("index.html")).unwrap(), "hi");
        std::fs::write(w.dir.join("index.html"), "theirs").unwrap();
        assert_eq!(git.progress(&w), Some(Progress { uncommitted: 1, commits: 0 }));
        git.run(&w.path, &["commit", "-qam", "change"]).unwrap();
        assert_eq!(git.progress(&w), Some(Progress { uncommitted: 0, commits: 1 }));
        assert_eq!(std::fs::read_to_string(repo.join("web/index.html")).unwrap(), "yours, not committed");
    }

    #[test]
    fn a_name_taken_by_a_folder_or_a_branch_is_never_used_again() {
        let (_tmp, repo, root) = repo();
        let git = Git::default();
        git.run(&repo, &["branch", "pico/t3-fix-it"]).unwrap();
        assert_eq!(git.make(&root, &repo, "t3-fix-it").unwrap().unwrap().branch, "pico/t3-fix-it-2");
        assert_eq!(git.make(&root, &repo, "t3-fix-it").unwrap().unwrap().branch, "pico/t3-fix-it-3");
    }

    #[test]
    fn a_worktree_with_nothing_in_it_is_tidied_away_and_one_with_work_never_is() {
        let (_tmp, repo, root) = repo();
        let git = Git::default();
        let empty = git.make(&root, &repo, "empty").unwrap().unwrap();
        git.tidy(&empty);
        assert!(!empty.path.exists() && !git.has_ref(&repo, "refs/heads/pico/empty"));
        // Back, if the work goes on after all.
        git.restore(&empty).unwrap();
        assert!(empty.path.join("web/index.html").exists());

        let dirty = git.make(&root, &repo, "dirty").unwrap().unwrap();
        std::fs::write(dirty.path.join("notes"), "not committed").unwrap();
        git.tidy(&dirty);
        assert!(dirty.path.join("notes").exists());

        let committed = git.make(&root, &repo, "committed").unwrap().unwrap();
        std::fs::write(committed.path.join("web/index.html"), "new").unwrap();
        git.run(&committed.path, &["commit", "-qam", "change"]).unwrap();
        git.tidy(&committed);
        assert!(committed.path.exists());
    }

    #[test]
    fn hooks_a_run_could_make_itself_count_as_the_repo_s_own() {
        let (_tmp, repo, root) = repo();
        let git = Git::default();
        let w = git.make(&root, &repo, "t1").unwrap().unwrap();
        assert!(!git.has_hooks(&w.path));
        // A path in the checkout, with nothing there yet.
        git.run(&repo, &["config", "core.hooksPath", ".husky/_"]).unwrap();
        assert!(git.has_hooks(&w.path));
    }

    #[test]
    fn a_folder_that_isn_t_in_a_repo_with_a_commit_has_no_worktree() {
        let tmp = tempfile::tempdir().unwrap();
        let git = Git::default();
        assert_eq!(git.make(&tmp.path().join("w"), tmp.path(), "x").unwrap(), None);
        git.run(tmp.path(), &["init", "-q"]).unwrap();
        assert_eq!(git.make(&tmp.path().join("w"), tmp.path(), "x").unwrap(), None);
    }
}
