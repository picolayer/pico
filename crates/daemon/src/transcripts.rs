//! Where a worker's own transcript is. Claude Code keeps every session as
//! `<config dir>/projects/<project>/<session id>.jsonl`, with the config dir `$CLAUDE_CONFIG_DIR`
//! or `~/.claude`.

use std::path::{Path, PathBuf};

/// The transcript of Claude Code session `session_id`, if it's on this machine.
pub fn claude(session_id: &str) -> Option<PathBuf> {
    let base = std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".claude")))?;
    find(&base, session_id)
}

fn find(base: &Path, session_id: &str) -> Option<PathBuf> {
    // A session id is a file name, never a path.
    if session_id.is_empty() || session_id.contains(['/', '\\']) || session_id.contains("..") {
        return None;
    }
    std::fs::read_dir(base.join("projects"))
        .ok()?
        .filter_map(Result::ok)
        .map(|project| project.path().join(format!("{session_id}.jsonl")))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::find;

    #[test]
    fn finds_a_session_in_any_project() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("projects/-Users-me-code-app");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(dir.path().join("projects/-Users-me-other")).unwrap();
        std::fs::write(project.join("abc-123.jsonl"), "{}\n").unwrap();
        assert_eq!(find(dir.path(), "abc-123"), Some(project.join("abc-123.jsonl")));
        assert_eq!(find(dir.path(), "nope"), None);
        assert_eq!(find(dir.path(), "../../etc/passwd"), None);
    }
}
