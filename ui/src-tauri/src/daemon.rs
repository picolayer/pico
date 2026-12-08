//! Pico's daemon, carried in the app (`Contents/MacOS/pico`, put there by
//! `scripts/bundle-daemon.sh`) and run by launchd as a LaunchAgent: it starts at login, comes back
//! if it stops, and keeps running when the app quits (it's what watches Slack and runs the work).
//! The app sets it up each time it starts: the agent is written for this copy of the app, and when
//! the app is new (an update, a reinstall, a build) the daemon is restarted from it.
//!
//! Nothing about watching it changes: `logs/daemon.YYYY-MM-DD.log` (JSON lines), `pico log`, and
//! launchd's record of it (`launchctl print gui/$UID/com.picolayer.pico`); what it printed before
//! it could log (a panic) is in `logs/daemon.stderr.log`.
//!
//! `PICO_DAEMON=external` leaves the daemon to you (`pico serve` in a terminal); so does a daemon
//! already running that launchd didn't start, and `PICO_URL` naming another machine's (the daemon
//! installed on its own there, from the release's `pico` archive).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub const LABEL: &str = "com.picolayer.pico";

/// What the app did about the daemon, for Settings.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Daemon {
    /// launchd runs the app's own daemon.
    pub managed: bool,
    /// In a few words: what was done, or why not.
    pub status: String,
    /// The daemon in the app, when there is one.
    pub program: Option<String>,
    /// Where it logs.
    pub logs: String,
}

/// The daemon this app carries: only from an installed app (a build run from `target/` in
/// development has none, and leaves the daemon to you).
pub fn bundled() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if !dir.ends_with("Contents/MacOS") {
        return None;
    }
    let pico = dir.join("pico");
    pico.metadata().is_ok_and(|m| m.is_file() && m.len() > 0).then_some(pico)
}

fn logs() -> PathBuf {
    pico_home::home().join("logs")
}

fn agent() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(format!("Library/LaunchAgents/{LABEL}.plist"))
}

fn domain() -> String {
    let uid = Command::new("/usr/bin/id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    format!("gui/{}", uid.unwrap_or_default())
}

fn launchctl(args: &[&str]) -> bool {
    Command::new("/bin/launchctl")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn loaded() -> bool {
    launchctl(&["print", &format!("{}/{LABEL}", domain())])
}

/// Something answers on the daemon's port.
fn answering() -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], pico_home::DEFAULT_PORT));
    std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
}

/// Set the daemon up (see the module's doc). Slow (it asks your login shell for its `PATH`): off
/// the main thread.
pub fn ensure() -> Daemon {
    let logs = logs();
    let report = |managed, status: &str, program: Option<&Path>| Daemon {
        managed,
        status: status.into(),
        program: program.map(|p| p.display().to_string()),
        logs: logs.display().to_string(),
    };
    if std::env::var("PICO_DAEMON").is_ok_and(|v| v == "external") {
        return report(false, "Left to you (PICO_DAEMON=external)", None);
    }
    // A daemon on another machine (a Linux box, say): nothing to run here.
    if let Ok(url) = std::env::var("PICO_URL")
        && !(url.contains("://127.0.0.1") || url.contains("://localhost"))
    {
        return report(false, &format!("Using the daemon at {url} (PICO_URL)"), None);
    }
    let Some(pico) = bundled() else {
        return report(false, "Not an installed app: run the daemon yourself (pico serve)", None);
    };
    if !loaded() && answering() {
        return report(false, "A daemon you started is running: quit it, then reopen Pico to run its own", Some(&pico));
    }
    if let Err(e) = std::fs::create_dir_all(&logs) {
        return report(false, &format!("Couldn't make {}: {e}", logs.display()), Some(&pico));
    }
    let wanted = plist(&pico, &login_env(), &logs, &build_of(&pico));
    let path = agent();
    let same = std::fs::read_to_string(&path).is_ok_and(|now| now == wanted);
    if same && loaded() {
        return report(true, "Running from this app", Some(&pico));
    }
    if let Some(dir) = path.parent()
        && let Err(e) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, &wanted))
    {
        return report(false, &format!("Couldn't write {}: {e}", path.display()), Some(&pico));
    }
    // The old one stops (launchd sends it SIGTERM: work in flight is kept for the next), the new
    // one starts. Bootstrapping right after can fail while the old one is still going away.
    let domain = domain();
    launchctl(&["bootout", &format!("{domain}/{LABEL}")]);
    let started = Instant::now();
    let path_arg = path.display().to_string();
    while !launchctl(&["bootstrap", &domain, &path_arg]) {
        if started.elapsed() > Duration::from_secs(20) {
            return report(false, "launchd wouldn't start it: see Console, or `launchctl print`", Some(&pico));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    report(true, if same { "Started from this app" } else { "Started from this app (new build)" }, Some(&pico))
}

/// Stop and start it again (Settings → Developer).
pub fn restart() -> bool {
    launchctl(&["kickstart", "-k", &format!("{}/{LABEL}", domain())])
}

/// Which build `pico` is: its size and time, so a new one (an update, a reinstall) changes the
/// agent and restarts the daemon.
fn build_of(pico: &Path) -> String {
    let meta = pico.metadata().ok();
    let size = meta.as_ref().map_or(0, std::fs::Metadata::len);
    let at =
        meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    format!("{size}-{at}")
}

/// Your login shell's `PATH` and `LANG`: launchd's own `PATH` has none of `claude`, `codex`, `gh`
/// or Homebrew. Asked of an interactive login shell (where `PATH` is often set), for 5 s at most.
fn login_env() -> Vec<(&'static str, String)> {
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
                        std::thread::sleep(Duration::from_millis(50))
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
    let mut env = vec![("PATH", steady(&path))];
    if !lang.is_empty() {
        env.push(("LANG", lang));
    }
    env
}

/// `PATH` as it'll stay: each folder once, and a version manager's folder for this one shell
/// (fnm's `fnm_multishells/<id>/bin`, gone with the shell, new in each) as the folder it links
/// to. Otherwise the agent would change, and the daemon restart, every time the app starts.
fn steady(path: &str) -> String {
    let mut seen = Vec::new();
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

/// The LaunchAgent: `pico serve` from the app, at login and whenever it stops, with your `PATH`.
fn plist(pico: &Path, env: &[(&str, String)], logs: &Path, build: &str) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut vars = String::new();
    for (k, v) in env.iter().map(|(k, v)| (*k, v.as_str())).chain([("PICO_BUILD", build)]) {
        vars.push_str(&format!("        <key>{k}</key>\n        <string>{}</string>\n", esc(v)));
    }
    let program = esc(&pico.display().to_string());
    let log = |name: &str| esc(&logs.join(name).display().to_string());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<!-- Pico's daemon, run from the Pico app. The app writes this each time it starts. -->
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>AssociatedBundleIdentifiers</key>
    <string>com.picolayer.desktop</string>
    <key>ProgramArguments</key>
    <array>
        <string>{program}</string>
        <string>serve</string>
    </array>
    <key>EnvironmentVariables</key>
    <dict>
{vars}    </dict>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
    <key>StandardOutPath</key>
    <string>{out}</string>
    <key>StandardErrorPath</key>
    <string>{err}</string>
</dict>
</plist>
"#,
        out = log("daemon.stdout.log"),
        err = log("daemon.stderr.log"),
    )
}

/// `pico` on the command line: a link in `~/.local/bin` to the app's. Says how it went, and
/// whether `pico` now runs it (macOS has an editor called pico in `/usr/bin`).
pub fn install_cli() -> Result<String, String> {
    let pico = bundled().ok_or("Only an installed Pico has the command to link")?;
    let bin = PathBuf::from(std::env::var_os("HOME").ok_or("no HOME")?).join(".local/bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("Couldn't make {}: {e}", bin.display()))?;
    let link = bin.join("pico");
    if link.symlink_metadata().is_ok() {
        std::fs::remove_file(&link).map_err(|e| format!("Couldn't replace {}: {e}", link.display()))?;
    }
    std::os::unix::fs::symlink(&pico, &link).map_err(|e| format!("Couldn't link {}: {e}", link.display()))?;
    let path = login_env().into_iter().find(|(k, _)| *k == "PATH").map(|(_, v)| v).unwrap_or_default();
    let first = std::env::split_paths(&path).find(|d| d.join("pico").exists());
    Ok(match first {
        Some(d) if d == bin => format!("Linked {}: pico runs Pico's", link.display()),
        Some(d) => format!(
            "Linked {}, but {} comes first in your PATH: put ~/.local/bin before it",
            link.display(),
            d.display()
        ),
        None => format!("Linked {}: add ~/.local/bin to your PATH", link.display()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_runs_the_app_s_daemon_with_your_path_and_keeps_it_running() {
        let p = plist(
            Path::new("/Applications/Pico.app/Contents/MacOS/pico"),
            &[("PATH", "/opt/homebrew/bin:/usr/bin".into()), ("LANG", "en_US.UTF-8".into())],
            Path::new("/Users/me/Library/Application Support/pico/logs"),
            "123-456",
        );
        assert!(
            p.contains("<string>/Applications/Pico.app/Contents/MacOS/pico</string>\n        <string>serve</string>")
        );
        assert!(p.contains("<key>PATH</key>\n        <string>/opt/homebrew/bin:/usr/bin</string>"));
        assert!(p.contains("<key>PICO_BUILD</key>\n        <string>123-456</string>"), "a new build changes it");
        assert!(p.contains("<key>KeepAlive</key>\n    <true/>"));
        assert!(p.contains("<string>/Users/me/Library/Application Support/pico/logs/daemon.stderr.log</string>"));
        let escaped = plist(Path::new("/a&b/pico"), &[], Path::new("/l"), "1");
        assert!(escaped.contains("/a&amp;b/pico"));
    }

    #[test]
    fn the_path_stays_the_same_from_one_shell_to_the_next() {
        let tmp = std::env::temp_dir().join(format!("pico-path-{}", std::process::id()));
        let shells = tmp.join("fnm_multishells");
        std::fs::create_dir_all(&shells).unwrap();
        let default = tmp.join("fnm/aliases/default");
        std::os::unix::fs::symlink(&default, shells.join("123_456")).unwrap();
        let path = format!("/opt/homebrew/bin:{}/123_456/bin:/usr/bin:/opt/homebrew/bin", shells.display());
        assert_eq!(steady(&path), format!("/opt/homebrew/bin:{}/bin:/usr/bin", default.display()));
        std::fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn a_build_run_from_target_has_no_daemon_to_manage() {
        assert!(bundled().is_none(), "tests run from target/, not an app");
    }
}
