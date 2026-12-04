//! Moving work between agents: another Claude account resumes the same session (its transcript
//! is copied into that account's folder); any other agent starts fresh from a handoff.

use std::path::{Path, PathBuf};

/// The Claude Code folder of an account: its own, or `~/.claude`.
pub fn claude_home(home: Option<&Path>) -> Option<PathBuf> {
    home.map(Path::to_path_buf).or_else(|| std::env::home_dir().map(|h| h.join(".claude")))
}

/// Copy Claude Code session `session` from one account's folder to another's, so the other
/// account can resume it with everything it knew. `false` when the session isn't there.
pub fn copy_claude_session(session: &str, from: &Path, to: &Path) -> std::io::Result<bool> {
    let file = format!("{session}.jsonl");
    for project in std::fs::read_dir(from.join("projects"))?.flatten() {
        let source = project.path().join(&file);
        if source.is_file() {
            let dir = to.join("projects").join(project.file_name());
            std::fs::create_dir_all(&dir)?;
            let dest = dir.join(&file);
            // Accounts that share their sessions (Orca links each one's `projects` to yours)
            // already have it; copying a file onto itself would empty it.
            let same = dest.exists() && std::fs::canonicalize(&dest)? == std::fs::canonicalize(&source)?;
            if !same {
                std::fs::copy(&source, dest)?;
            }
            return Ok(true);
        }
    }
    Ok(false)
}

/// monism's commands agents may run without asking: they read, or draft for the user to send.
pub const MONISM_COMMANDS: [&str; 5] =
    ["monism slack read", "monism slack search", "monism slack who", "monism slack draft", "monism slack style"];

/// `PATH` with this monism's own folder first, so agents run the same `monism` as the daemon.
pub fn monism_on_path() -> Option<(String, String)> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let path = std::env::var_os("PATH").unwrap_or_default();
    let joined = std::env::join_paths(std::iter::once(dir).chain(std::env::split_paths(&path))).ok()?;
    Some(("PATH".into(), joined.to_string_lossy().into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_moves_to_another_account_under_the_same_project() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let project = a.path().join("projects/-Users-me-code-app");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("s1.jsonl"), "{\"type\":\"user\"}\n").unwrap();
        assert!(copy_claude_session("s1", a.path(), b.path()).unwrap());
        let copied = b.path().join("projects/-Users-me-code-app/s1.jsonl");
        assert_eq!(std::fs::read_to_string(copied).unwrap(), "{\"type\":\"user\"}\n");
        assert!(!copy_claude_session("missing", a.path(), b.path()).unwrap());
    }

    #[test]
    fn accounts_that_share_sessions_keep_them_intact() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let project = a.path().join("projects/-Users-me-code-app");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("s1.jsonl"), "{\"type\":\"user\"}\n").unwrap();
        std::os::unix::fs::symlink(a.path().join("projects"), b.path().join("projects")).unwrap();
        assert!(copy_claude_session("s1", a.path(), b.path()).unwrap());
        assert_eq!(std::fs::read_to_string(project.join("s1.jsonl")).unwrap(), "{\"type\":\"user\"}\n");
    }
}
