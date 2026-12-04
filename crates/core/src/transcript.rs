//! Claude Code's own transcript of a session (`<config dir>/projects/<project>/<id>.jsonl`), for
//! what monism didn't keep itself: the agent's last words in its last turn.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// The session's file, in any of `dirs` (Claude Code config folders).
pub fn find(dirs: &[PathBuf], session_id: &str) -> Option<PathBuf> {
    // A session id is a file name, never a path.
    if session_id.is_empty() || session_id.contains(['/', '\\']) || session_id.contains("..") {
        return None;
    }
    dirs.iter().find_map(|dir| {
        std::fs::read_dir(dir.join("projects"))
            .ok()?
            .filter_map(Result::ok)
            .map(|project| project.path().join(format!("{session_id}.jsonl")))
            .find(|p| p.is_file())
    })
}

/// What the agent wrote after its last tool call (the structured report aside), in its last
/// turn: its final message, a write-up when it wrote one.
pub fn last_words(dirs: &[PathBuf], session_id: &str) -> Option<String> {
    last_words_in(&find(dirs, session_id)?)
}

pub fn last_words_in(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut said: Vec<String> = vec![];
    for line in text.lines() {
        let Ok(entry) = serde_json::from_str::<Value>(line) else { continue };
        let content = entry.pointer("/message/content");
        match entry.get("type").and_then(Value::as_str) {
            // Your prompt (not a tool's result) starts a new turn.
            Some("user") if content.is_some_and(Value::is_string) => said.clear(),
            Some("assistant") => {
                for block in content.and_then(Value::as_array).into_iter().flatten() {
                    match block.get("type").and_then(Value::as_str) {
                        Some("text") => said.extend(block.get("text").and_then(Value::as_str).map(str::to_string)),
                        Some("tool_use") if block.get("name").and_then(Value::as_str) != Some("StructuredOutput") => {
                            said.clear();
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    let words = said.join("\n\n");
    (!words.trim().is_empty()).then_some(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_words_are_what_came_after_the_last_tool_call() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("projects/-code-app/s1.jsonl");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let lines = [
            r#"{"type":"user","message":{"role":"user","content":"explain t3"}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Reading the docs."},{"type":"tool_use","name":"Bash","input":{}}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"ok"}]}}"#,
            r##"{"type":"assistant","message":{"content":[{"type":"text","text":"# T3 Code\n\nIt drives agents."}]}}"##,
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"StructuredOutput","input":{"status":"done"}}]}}"#,
        ];
        std::fs::write(&file, lines.join("\n")).unwrap();
        assert_eq!(last_words(&[dir.path().to_path_buf()], "s1").as_deref(), Some("# T3 Code\n\nIt drives agents."));
        assert_eq!(last_words(&[dir.path().to_path_buf()], "../s1"), None);
    }
}
