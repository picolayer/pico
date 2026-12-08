//! Where Pico keeps its files: `$PICO_HOME`, or the platform data directory
//! (`~/Library/Application Support/pico` on macOS).
//!
//! - `pico.db`      the store (only the daemon opens it)
//! - `token`        the API token (mode 0600); the CLI reads it
//! - `devices.json` the phones linked to this Mac (their tokens hashed; mode 0600)
//! - `pico.toml`    optional config, see `pico_core::Config`
//! - `logs/`        the daemon's log, `daemon.YYYY-MM-DD.log` (JSON lines, kept 14 days)
//!
//! Files you attach to messages live beside it, in `pico-attachments/` (see [`attachments`]).
//!
//! The daemon and the CLI use it as `pico_daemon::paths`; the desktop app uses it directly.
//!
//! Pico was called monism before 0.1.0-alpha.12: its folders move over the first time Pico
//! starts ([`move_from_monism`], called first thing by the `pico` command and the desktop app;
//! never from a library call, so tests can't move your real folders).

#[cfg(unix)]
mod login;
#[cfg(unix)]
pub use login::{login_env, steady};

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const DEFAULT_PORT: u16 = 7517;

pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("PICO_HOME") {
        return PathBuf::from(h);
    }
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("pico")
}

/// Before anything else in a program that runs Pico (the `pico` command, the desktop app): if
/// monism's folders are still there and Pico has none, move them over ([`moved_from_monism`]).
/// Only for the usual folder (not `$PICO_HOME`). Says so on stderr when it can't.
pub fn move_from_monism() {
    if std::env::var_os("PICO_HOME").is_some() {
        return;
    }
    let home = home();
    match moved_from_monism(&home) {
        Ok(true) => eprintln!("pico: moved monism's folder to {}", home.display()),
        Ok(false) => {}
        Err(e) => eprintln!("pico: couldn't move monism's folder to {}: {e}", home.display()),
    }
}

/// The name Pico had before.
const OLD: &str = "monism";

/// Moves monism's folders to Pico's (`home` and its `-attachments` beside it), once: only when
/// Pico has none yet. The files named after it inside go too (`monism.db` and its journal,
/// `monism.toml`). The old names stay behind as links to the new folders, so paths kept before
/// (a task's report, a file you attached) still open. `true` when it moved anything.
pub fn moved_from_monism(home: &Path) -> std::io::Result<bool> {
    let Some(name) = home.file_name().map(|n| n.to_string_lossy().into_owned()) else { return Ok(false) };
    let old = home.with_file_name(OLD);
    // A folder of its own (not the link left by an earlier move), and nothing of Pico's yet.
    let is_real_dir = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    if home.exists() || !is_real_dir(&old) {
        return Ok(false);
    }
    std::fs::rename(&old, home)?;
    link(home, &old)?;
    for suffix in ["", "-wal", "-shm"] {
        let from = home.join(format!("{OLD}.db{suffix}"));
        if from.exists() {
            std::fs::rename(from, home.join(format!("{name}.db{suffix}")))?;
        }
    }
    let config = home.join(format!("{OLD}.toml"));
    if config.exists() {
        std::fs::rename(config, home.join(format!("{name}.toml")))?;
    }
    let (old_files, files) =
        (old.with_file_name(format!("{OLD}-attachments")), home.with_file_name(format!("{name}-attachments")));
    if is_real_dir(&old_files) && !files.exists() {
        std::fs::rename(&old_files, &files)?;
        link(&files, &old_files)?;
    }
    Ok(true)
}

#[cfg(unix)]
fn link(to: &Path, at: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(to, at)
}

#[cfg(not(unix))]
fn link(_to: &Path, _at: &Path) -> std::io::Result<()> {
    Ok(())
}

pub fn db() -> PathBuf {
    home().join("pico.db")
}

pub fn config() -> PathBuf {
    home().join("pico.toml")
}

/// The phones linked to this Mac, their tokens hashed (Settings → Phone).
pub fn devices() -> PathBuf {
    home().join("devices.json")
}

/// Push keys for Apple's push service (`pico push key`), one per service: phones'
/// notifications are signed with them. Readable by you alone.
pub fn push_keys() -> PathBuf {
    home().join("push")
}

/// Slack's tokens (`pico slack connect`): only on this machine, readable by you alone.
pub fn slack_tokens() -> PathBuf {
    home().join("slack.json")
}

/// The Slack threads you're in, so replies in them come to you.
pub fn slack_threads() -> PathBuf {
    home().join("slack-threads.json")
}

/// Files you attach to messages, one folder each. Beside Pico's own folder, not in it: the
/// lead never reads that one (it holds the token and Slack's tokens), and it has to read these.
/// Where tasks keep what they make for you (write-ups, reports, data): a folder each, kept, so
/// you (and Pico) can come back to them. Not `/tmp`.
pub fn work() -> PathBuf {
    home().join("work")
}

/// Where work gets its own git worktrees (`<repo>/<task>`): `~/.pico/worktrees`, without
/// spaces (some build scripts still break on `Application Support`) and outside your code, so
/// editors and searches don't see them; under `$PICO_HOME` when that's set.
pub fn worktrees() -> PathBuf {
    if let Some(h) = std::env::var_os("PICO_HOME") {
        return PathBuf::from(h).join("worktrees");
    }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".pico").join("worktrees")
}

pub fn attachments() -> PathBuf {
    let home = home();
    let name = home.file_name().map_or_else(|| "pico".into(), |n| n.to_string_lossy().into_owned());
    home.with_file_name(format!("{name}-attachments"))
}

/// The daemon's own log files (JSON lines, one file a day).
pub fn logs() -> PathBuf {
    home().join("logs")
}

/// The API token if there is one (`$PICO_TOKEN`, or the token file), without creating it.
/// For clients that must not invent a token the daemon doesn't know (the desktop app).
pub fn existing_token() -> Option<String> {
    if let Ok(t) = std::env::var("PICO_TOKEN") {
        return Some(t);
    }
    let t = std::fs::read_to_string(home().join("token")).ok()?;
    let t = t.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// The API token, created on first use. Created with mode 0600 in one step (never briefly
/// readable by others); if the daemon and the CLI race to create it, both end up with the winner's.
pub fn token() -> std::io::Result<String> {
    if let Ok(t) = std::env::var("PICO_TOKEN") {
        return Ok(t);
    }
    let path = home().join("token");
    match std::fs::read_to_string(&path) {
        Ok(t) => return Ok(t.trim().to_string()),
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
        Err(_) => {}
    }
    std::fs::create_dir_all(home())?;
    let token = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    match options.open(&path) {
        Ok(mut f) => {
            f.write_all(token.as_bytes())?;
            Ok(token)
        }
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(std::fs::read_to_string(&path)?.trim().to_string()),
        Err(e) => Err(e),
    }
}

/// Base URL the CLI talks to: `$PICO_URL`, or localhost on the default port.
pub fn url() -> String {
    std::env::var("PICO_URL").unwrap_or_else(|_| format!("http://127.0.0.1:{DEFAULT_PORT}"))
}

/// Replace `path` with `bytes`: written to a sibling temp file (mode 0600) and renamed over, so a
/// reader never sees half a file and the contents are never readable by others.
pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&tmp)?;
    // The temp file may be left over from a crash, with other permissions.
    #[cfg(unix)]
    std::fs::set_permissions(&tmp, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod moved_tests {
    use super::*;

    #[test]
    fn monisms_folders_move_to_picos_once_and_old_paths_still_open() {
        let data = tempfile::tempdir().unwrap();
        let old = data.path().join("monism");
        std::fs::create_dir_all(old.join("work/t5-report")).unwrap();
        std::fs::write(old.join("monism.db"), "db").unwrap();
        std::fs::write(old.join("monism.db-wal"), "wal").unwrap();
        std::fs::write(old.join("monism.toml"), "[phone]").unwrap();
        std::fs::write(old.join("token"), "secret").unwrap();
        std::fs::write(old.join("work/t5-report/report.md"), "done").unwrap();
        std::fs::create_dir_all(data.path().join("monism-attachments/a1")).unwrap();
        std::fs::write(data.path().join("monism-attachments/a1/shot.png"), "png").unwrap();

        let home = data.path().join("pico");
        assert!(moved_from_monism(&home).unwrap());
        assert_eq!(std::fs::read_to_string(home.join("pico.db")).unwrap(), "db");
        assert_eq!(std::fs::read_to_string(home.join("pico.db-wal")).unwrap(), "wal");
        assert_eq!(std::fs::read_to_string(home.join("pico.toml")).unwrap(), "[phone]");
        assert_eq!(std::fs::read_to_string(home.join("token")).unwrap(), "secret");
        assert!(!home.join("monism.db").exists());
        // Kept paths still open, through the links.
        assert_eq!(std::fs::read_to_string(old.join("work/t5-report/report.md")).unwrap(), "done");
        assert_eq!(std::fs::read_to_string(data.path().join("monism-attachments/a1/shot.png")).unwrap(), "png");
        assert_eq!(std::fs::read_to_string(data.path().join("pico-attachments/a1/shot.png")).unwrap(), "png");
        assert!(std::fs::symlink_metadata(&old).unwrap().file_type().is_symlink());

        // Once: the link isn't moved again, and Pico's folder is left alone.
        assert!(!moved_from_monism(&home).unwrap());
        assert_eq!(std::fs::read_to_string(home.join("pico.db")).unwrap(), "db");
    }

    #[test]
    fn nothing_moves_when_pico_has_its_own_or_there_was_no_monism() {
        let data = tempfile::tempdir().unwrap();
        let home = data.path().join("pico");
        assert!(!moved_from_monism(&home).unwrap(), "no monism");
        std::fs::create_dir_all(data.path().join("monism")).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        assert!(!moved_from_monism(&home).unwrap(), "Pico has its own");
        assert!(data.path().join("monism").is_dir());
    }
}
