//! Your login shell's `PATH` and `LANG`, for a Pico opened from the Dock (whose own `PATH` has none
//! of `claude`, `codex`, `gh` or Homebrew): asked of an interactive login shell (where `PATH` is
//! often set), for 5 s at most.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// `PATH` and, when the shell has one, `LANG`. A plain `PATH` when the shell doesn't answer.
pub fn login_env() -> Vec<(String, String)> {
    const MARK: &str = "__pico_env__";
    let fallback = "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin".to_string();
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
    let script = format!("printf '\\n{MARK}%s\\t%s\\n' \"$PATH\" \"${{LANG:-}}\"");
    let asked = Command::new(&shell)
        .args(["-ilc", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
        .and_then(|mut child| {
            let started = Instant::now();
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if started.elapsed() < Duration::from_secs(5) => {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return None;
                    }
                }
            }
            let mut out = String::new();
            std::io::Read::read_to_string(&mut child.stdout.take()?, &mut out).ok()?;
            let line = out.lines().rev().find_map(|l| l.strip_prefix(MARK))?.to_string();
            let (path, lang) = line.split_once('\t')?;
            Some((path.to_string(), lang.to_string()))
        });
    let (path, lang) = asked.filter(|(p, _)| !p.is_empty()).unwrap_or((fallback, String::new()));
    let mut env = vec![("PATH".to_string(), steady(&path))];
    if !lang.is_empty() {
        env.push(("LANG".to_string(), lang));
    }
    env
}

/// The command `program` as a path: looked for in `env`'s `PATH`, then where Claude Code puts
/// itself. As it was when it's a path already, or nowhere.
pub fn find(program: &str, env: &[(String, String)]) -> PathBuf {
    if program.contains('/') {
        return program.into();
    }
    let path = env.iter().find(|(k, _)| k == "PATH").map(|(_, v)| v.as_str()).unwrap_or_default();
    let own = dirs::home_dir().map(|h| h.join(".local/bin"));
    let found = std::env::split_paths(path).chain(own).map(|d| d.join(program)).find(|p| p.is_file());
    found.unwrap_or_else(|| program.into())
}

/// `PATH` as it'll stay: each folder once, and a version manager's folder for this one shell
/// (fnm's `fnm_multishells/<id>/bin`, gone with the shell) as the folder it links to.
fn steady(path: &str) -> String {
    let mut seen: Vec<PathBuf> = Vec::new();
    for dir in std::env::split_paths(path) {
        let shell_only = dir.parent().filter(|d| d.parent().is_some_and(|p| p.ends_with("fnm_multishells")));
        let dir = match (shell_only, dir.file_name()) {
            (Some(link), Some(name)) => std::fs::read_link(link).map_or(dir.clone(), |to| to.join(name)),
            _ => dir,
        };
        if !seen.contains(&dir) {
            seen.push(dir);
        }
    }
    std::env::join_paths(seen).map_or_else(|_| path.to_string(), |p| p.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    #[test]
    fn the_path_stays_the_same_from_one_shell_to_the_next() {
        let tmp = tempfile::tempdir().unwrap();
        let shells = tmp.path().join("fnm_multishells");
        std::fs::create_dir_all(&shells).unwrap();
        let default = tmp.path().join("fnm/aliases/default");
        std::os::unix::fs::symlink(&default, shells.join("123_456")).unwrap();
        let path = format!("/opt/homebrew/bin:{}/123_456/bin:/usr/bin:/opt/homebrew/bin", shells.display());
        assert_eq!(steady(&path), format!("/opt/homebrew/bin:{}/bin:/usr/bin", default.display()));
    }
}
