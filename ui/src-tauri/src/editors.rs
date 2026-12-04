//! Opening a file in your editor (Settings → Appearance → Files): the editors monism knows, which
//! of them are installed, and `open -a <editor> <file>`. Only these editors: a file named by work
//! (a path a worker wrote) is only ever opened to read or edit, never run.

/// Editors monism offers, by their app's name, in the order they're offered.
const EDITORS: [&str; 9] =
    ["Zed", "Visual Studio Code", "Cursor", "Windsurf", "Sublime Text", "Nova", "BBEdit", "Xcode", "TextEdit"];

/// The known editors installed on this Mac.
#[tauri::command]
pub fn editors() -> Vec<String> {
    let home = std::env::home_dir();
    let dirs: Vec<std::path::PathBuf> = ["/Applications", "/System/Applications"]
        .into_iter()
        .map(std::path::PathBuf::from)
        .chain(home.map(|h| h.join("Applications")))
        .collect();
    EDITORS
        .iter()
        .filter(|name| dirs.iter().any(|d| d.join(format!("{name}.app")).is_dir()))
        .map(|name| (*name).to_string())
        .collect()
}

/// Open `path` (a file or folder that exists) in `editor` (one of [`EDITORS`]).
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands commands owned arguments")]
#[tauri::command]
pub fn open_in_editor(editor: String, path: String) -> Result<(), String> {
    if !EDITORS.contains(&editor.as_str()) {
        return Err(format!("{editor} isn't an editor monism knows"));
    }
    let file = std::path::Path::new(&path);
    if !file.is_absolute() || !file.exists() {
        return Err(format!("{path} isn't there"));
    }
    if !cfg!(target_os = "macos") {
        return Err("opening in an editor is on macOS for now".into());
    }
    let status = std::process::Command::new("open")
        .args(["-a", &editor, "--"])
        .arg(file)
        .status()
        .map_err(|e| format!("couldn't open {editor}: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{editor} couldn't open {path}")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_known_editor_and_a_file_that_is_there() {
        let file = std::env::temp_dir().join("monism-editors-test.txt");
        std::fs::write(&file, "hi").unwrap();
        let path = file.display().to_string();
        assert!(open_in_editor("Terminal".into(), path).unwrap_err().contains("isn't an editor"));
        assert!(open_in_editor("Zed".into(), "relative.txt".into()).unwrap_err().contains("isn't there"));
        assert!(open_in_editor("Zed".into(), "/nowhere/at/all.txt".into()).unwrap_err().contains("isn't there"));
        assert!(editors().iter().all(|e| EDITORS.contains(&e.as_str())));
    }
}
