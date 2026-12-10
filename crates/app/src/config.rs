//! Your settings, in `config.toml` beside the hub's files. It's written with the defaults, each
//! explained, the first time Pico starts; edit it and the change applies at once.

use serde::Deserialize;
use std::path::Path;

/// Everything in `config.toml`. A setting left out keeps its default; a misspelt one is an error,
/// so a typo never silently does nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppConfig {
    /// The key that opens the panel: modifiers (`cmd`, `ctrl`, `alt`, `shift`) and a key, joined
    /// with `+`.
    pub hotkey: String,
    /// Pico in the Dock.
    pub dock_icon: bool,
    /// Pico in the menu bar.
    pub menu_bar_icon: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig { hotkey: "alt+space".into(), dock_icon: true, menu_bar_icon: true }
    }
}

/// Why `config.toml` couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("couldn't read {path}: {source}")]
    Read { path: String, source: std::io::Error },
    #[error("{0}")]
    Parse(#[from] toml::de::Error),
}

/// The settings in `text`.
pub fn parse(text: &str) -> Result<Config, ConfigError> {
    Ok(toml::from_str(text)?)
}

/// The settings at `path`. A file that isn't there is written first, from [`template`] with
/// `hotkey` as its hotkey.
pub fn load(path: &Path, hotkey: &str) -> Result<Config, ConfigError> {
    let read = |path: &Path| std::fs::read_to_string(path);
    let text = match read(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let t = template(hotkey);
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            std::fs::write(path, &t)
                .map_err(|source| ConfigError::Read { path: path.display().to_string(), source })?;
            t
        }
        Err(source) => return Err(ConfigError::Read { path: path.display().to_string(), source }),
    };
    parse(&text)
}

/// The file Pico writes the first time: every setting at its default, with what it does.
pub fn template(hotkey: &str) -> String {
    let d = AppConfig::default();
    format!(
        "# Pico's settings. Edit and save: changes apply at once.\n\
         \n\
         [app]\n\
         # The key that opens the panel: modifiers (cmd, ctrl, alt, shift) and a key, joined with +.\n\
         hotkey = \"{hotkey}\"\n\
         # Pico in the Dock.\n\
         dock_icon = {}\n\
         # Pico in the menu bar.\n\
         menu_bar_icon = {}\n",
        d.dock_icon, d.menu_bar_icon
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_pico_writes_reads_back_as_the_defaults() {
        let c = parse(&template("alt+shift+space")).unwrap();
        assert_eq!(c.app, AppConfig { hotkey: "alt+shift+space".into(), ..AppConfig::default() });
    }

    #[test]
    fn a_setting_left_out_keeps_its_default() {
        let c = parse("[app]\ndock_icon = false\n").unwrap();
        assert_eq!(c.app, AppConfig { dock_icon: false, ..AppConfig::default() });
        assert_eq!(parse("").unwrap(), Config::default());
    }

    #[test]
    fn a_misspelt_setting_is_an_error_not_ignored() {
        let e = parse("[app]\ndock_ikon = false\n").unwrap_err().to_string();
        assert!(e.contains("dock_ikon"), "{e}");
    }

    #[test]
    fn a_missing_file_is_written_with_the_defaults_then_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let c = load(&path, "alt+shift+space").unwrap();
        assert_eq!(c.app.hotkey, "alt+shift+space");
        assert!(std::fs::read_to_string(&path).unwrap().contains("# The key that opens the panel"));
        std::fs::write(&path, "[app]\nhotkey = \"cmd+shift+p\"\n").unwrap();
        assert_eq!(
            load(&path, "alt+space").unwrap().app.hotkey,
            "cmd+shift+p",
            "an existing file is never overwritten"
        );
    }
}
