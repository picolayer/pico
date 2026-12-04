//! Small things on this Mac the lead does itself, at once, when you ask: open or quit an app, or
//! open a file, folder or web page (a worker would take ~15 s and cost far more). Only these,
//! only with what they name checked first, and never through a shell: the app's name or the path
//! goes to `open` or `osascript` as an argument, so nothing in it can run as a command. Only
//! steps you started get the tool that asks for them (see `tools::ACTING`).

use crate::model::MacAction;
use std::path::PathBuf;
use std::time::Duration;

/// How long `open` or a quit may take (a quit waits while the app asks about unsaved work).
const WAIT: Duration = Duration::from_secs(8);

/// One small thing on this Mac.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacAct {
    OpenApp(String),
    QuitApp(String),
    /// An absolute path (that exists) or an http(s) link.
    Open(String),
}

impl MacAct {
    /// `action` on `target`, if it's something we'll do: an app's plain name; a path that exists
    /// (`~/` is your home folder); an http(s) link.
    pub fn parse(action: MacAction, target: &str) -> Result<MacAct, String> {
        let target = target.trim();
        match action {
            MacAction::OpenApp | MacAction::QuitApp => {
                let name = target.strip_suffix(".app").unwrap_or(target).trim();
                let ok = (1..=60).contains(&name.chars().count())
                    && name.chars().all(|c| c.is_alphanumeric() || " .-_&'+()".contains(c));
                if !ok {
                    return Err(format!("\"{target}\" isn't an app's name"));
                }
                Ok(if action == MacAction::OpenApp {
                    MacAct::OpenApp(name.to_string())
                } else {
                    MacAct::QuitApp(name.to_string())
                })
            }
            MacAction::Open => {
                if (target.starts_with("https://") || target.starts_with("http://"))
                    && !target.contains(char::is_whitespace)
                {
                    return Ok(MacAct::Open(target.to_string()));
                }
                let path = match target.strip_prefix("~/") {
                    Some(rest) => std::env::home_dir().map(|h| h.join(rest)),
                    None => target.starts_with('/').then(|| PathBuf::from(target)),
                };
                match path {
                    Some(p) if p.exists() => Ok(MacAct::Open(p.display().to_string())),
                    Some(p) => Err(format!("there's nothing at {}", p.display())),
                    None => Err(format!("\"{target}\" isn't a path (absolute, or ~/…) or an http(s) link")),
                }
            }
        }
    }

    /// What was done, as the user reads it: "Opened Mail".
    pub fn said(&self) -> String {
        match self {
            MacAct::OpenApp(name) => format!("Opened {name}"),
            MacAct::QuitApp(name) => format!("Quit {name}"),
            MacAct::Open(what) => format!("Opened {what}"),
        }
    }
}

/// Does [`MacAct`]s: this Mac, or a recording in tests.
pub trait Mac: Send + Sync {
    /// Do it; why not, in plain words.
    fn run(&self, act: &MacAct) -> Result<(), String>;
}

/// This Mac.
pub struct ThisMac;

impl Mac for ThisMac {
    fn run(&self, act: &MacAct) -> Result<(), String> {
        if !cfg!(target_os = "macos") {
            return Err("this isn't a Mac".into());
        }
        let mut cmd = match act {
            MacAct::OpenApp(name) => {
                let mut c = std::process::Command::new("/usr/bin/open");
                c.args(["-a", name]);
                c
            }
            // Only if it's running (asking a closed app to quit would open it first).
            MacAct::QuitApp(name) => {
                let mut c = std::process::Command::new("/usr/bin/osascript");
                c.args([
                    "-e",
                    "on run argv",
                    "-e",
                    "if application (item 1 of argv) is running then tell application (item 1 of argv) to quit",
                    "-e",
                    "end run",
                    "--",
                    name,
                ]);
                c
            }
            MacAct::Open(what) => {
                let mut c = std::process::Command::new("/usr/bin/open");
                c.arg(what);
                c
            }
        };
        let mut child = cmd
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let started = std::time::Instant::now();
        loop {
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(status) if status.success() => return Ok(()),
                Some(_) => {
                    let mut err = String::new();
                    if let Some(mut stderr) = child.stderr.take() {
                        let _ = std::io::Read::read_to_string(&mut stderr, &mut err);
                    }
                    let err = err.lines().last().unwrap_or("it failed").trim().to_string();
                    return Err(match act {
                        MacAct::OpenApp(name) if err.contains("Unable to find application") => {
                            format!("there's no app called {name}")
                        }
                        _ => err,
                    });
                }
                None if started.elapsed() > WAIT => {
                    let _ = child.kill();
                    return Err(match act {
                        MacAct::QuitApp(name) => format!("{name} is still open: it may be asking about unsaved work"),
                        _ => "it took too long".into(),
                    });
                }
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_app_names_real_paths_and_web_links() {
        assert_eq!(MacAct::parse(MacAction::OpenApp, "Mail"), Ok(MacAct::OpenApp("Mail".into())));
        assert_eq!(
            MacAct::parse(MacAction::QuitApp, "Visual Studio Code.app"),
            Ok(MacAct::QuitApp("Visual Studio Code".into()))
        );
        for bad in ["Mail\"; rm -rf ~", "../../bin/sh", "", "$(whoami)", "a`b`"] {
            assert!(MacAct::parse(MacAction::OpenApp, bad).is_err(), "{bad}");
        }
        assert_eq!(
            MacAct::parse(MacAction::Open, "https://example.com/x"),
            Ok(MacAct::Open("https://example.com/x".into()))
        );
        assert!(MacAct::parse(MacAction::Open, "file:///etc/passwd").is_err());
        assert!(MacAct::parse(MacAction::Open, "javascript:alert(1)").is_err());
        assert!(MacAct::parse(MacAction::Open, "/no/such/place").is_err());
        assert_eq!(MacAct::parse(MacAction::Open, "/tmp"), Ok(MacAct::Open("/tmp".into())));
        assert_eq!(MacAct::OpenApp("Mail".into()).said(), "Opened Mail");
    }
}
