//! Sign-ins that expire, AWS first: Pico notices before work trips over them, puts up a card,
//! and renews with one tap (the sign-in opens in your browser). Work that waited on it then
//! goes on.
//!
//! What it checks: every AWS profile in `~/.aws/config` that signs in through IAM Identity
//! Center (`sso_session`, `sso_start_url`) or the console (`login_session`), by asking AWS who
//! it is (`aws sts get-caller-identity`), which also refreshes what can be refreshed.

use crate::AppState;
use pico_protocol::{CardTone, NextStep, Priority};
use pico_store::NewCard;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

/// How often to look.
const EVERY: Duration = Duration::from_secs(15 * 60);
/// How long a sign-in in the browser may take.
const SIGN_IN: Duration = Duration::from_secs(10 * 60);
/// What a link on a card that renews a sign-in looks like: `pico://renew/aws/<profile>`.
pub const RENEW: &str = "pico://renew/";

/// How a profile signs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// IAM Identity Center: `aws sso login`.
    Sso,
    /// Console credentials: `aws login`.
    Login,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub how: How,
}

/// The profiles in an AWS config file that sign in (and so expire).
pub fn profiles(config: &str) -> Vec<Profile> {
    let mut out: Vec<Profile> = vec![];
    let mut current: Option<String> = None;
    for line in config.lines().map(str::trim) {
        if let Some(section) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let section = section.trim();
            current = match section.strip_prefix("profile ") {
                Some(name) => Some(name.trim().to_string()),
                None if section == "default" => Some("default".into()),
                None => None,
            };
            continue;
        }
        let Some(name) = &current else { continue };
        let key = line.split('=').next().unwrap_or_default().trim();
        let how = match key {
            "sso_session" | "sso_start_url" => How::Sso,
            "login_session" => How::Login,
            _ => continue,
        };
        if !out.iter().any(|p| &p.name == name) {
            out.push(Profile { name: name.clone(), how });
        }
    }
    out
}

fn config_path() -> Option<PathBuf> {
    match std::env::var_os("AWS_CONFIG_FILE") {
        Some(p) => Some(p.into()),
        None => std::env::home_dir().map(|h| h.join(".aws/config")),
    }
}

/// The `aws` command: on PATH, or where Homebrew and the installer put it.
fn aws() -> PathBuf {
    for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .chain(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from))
    {
        let p = dir.join("aws");
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from("aws")
}

/// Whether the AWS CLI says a sign-in has run out (rather than, say, no network).
pub fn expired(stderr: &str) -> bool {
    let e = stderr.to_lowercase();
    e.contains("expired")
        || e.contains("aws sso login")
        || e.contains("aws login")
        || e.contains("error loading sso token")
        || (e.contains("sso") && e.contains("invalid"))
}

/// Signed in: Some(true); run out: Some(false); can't tell (no network, no CLI): None.
async fn signed_in(profile: &str) -> Option<bool> {
    let run = Command::new(aws())
        .args(["sts", "get-caller-identity", "--profile", profile, "--output", "json"])
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let out = tokio::time::timeout(Duration::from_secs(30), run).await.ok()?.ok()?;
    if out.status.success() {
        return Some(true);
    }
    expired(&String::from_utf8_lossy(&out.stderr)).then_some(false)
}

fn key(profile: &str) -> String {
    format!("signin:aws:{profile}")
}

fn title(profile: &str) -> String {
    format!("AWS sign-in expired: {profile}")
}

fn what(profile: &str) -> String {
    format!("AWS ({profile})")
}

/// The card for an expired sign-in: renew it, or make it last longer.
fn card(p: &Profile) -> NewCard {
    let longer = match p.how {
        How::Sso => NextStep {
            label: "Make it last longer".into(),
            detail: Some(
                "An IAM Identity Center admin sets how long it lasts (8 hours unless changed, up to 90 days): \
                 Settings → Authentication → Session duration"
                    .into(),
            ),
            instructions: None,
            url: Some(
                "https://docs.aws.amazon.com/singlesignon/latest/userguide/user-interactive-sessions.html".into(),
            ),
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
        How::Login => NextStep {
            label: "Make it last longer".into(),
            detail: Some("Console sign-ins last 12 hours unless an admin sets a longer sign-in session".into()),
            instructions: None,
            url: Some(
                "https://docs.aws.amazon.com/signin/latest/userguide/oauth-sign-in-session-management.html".into(),
            ),
            after: None,
            continue_on: None,
            project: None,
            run: None,
            taken: None,
        },
    };
    NewCard {
        key: Some(key(&p.name)),
        title: title(&p.name),
        body: Some("AWS work in this account can't run until you sign in again.".into()),
        tone: CardTone::Alert,
        task_id: None,
        situation_id: None,
        priority: Priority::P2,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![
            NextStep {
                label: "Sign in again".into(),
                detail: Some("Opens your browser to sign in; work waiting on it goes on after".into()),
                instructions: None,
                url: Some(format!("{RENEW}aws/{}", p.name)),
                after: None,
                continue_on: None,
                project: None,
                run: None,
                taken: None,
            },
            longer,
        ],
        visual: None,
        signal_id: None,
        keep: true,
        project: Some("aws".into()),
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: pico_protocol::CardBy::Rule,
    }
}

/// Look at every profile: put up a card when one has just run out, take it down once it works.
pub async fn check(state: &AppState, seen: &mut HashMap<String, bool>) {
    let Some(path) = config_path() else { return };
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    for p in profiles(&text) {
        let Some(ok) = signed_in(&p.name).await else { continue };
        let was = seen.insert(p.name.clone(), ok);
        let now = state.clock.now();
        if !ok && was != Some(false) {
            match state.store.show_card(&card(&p), now).await {
                Ok(_) => state.changed.send_replace(()),
                Err(e) => tracing::warn!(error = %e, "signin: couldn't put up the card"),
            };
            tracing::info!(profile = %p.name, "signin: AWS sign-in expired");
        }
        if ok && was == Some(false) {
            take_down(state, &p.name).await;
        }
    }
}

async fn take_down(state: &AppState, profile: &str) {
    let open = state.store.open_cards().await.unwrap_or_default();
    let title = title(profile);
    if let Some(c) = open.iter().find(|c| c.title == title) {
        let _ = state.store.dismiss_card(c.id, state.clock.now()).await;
        state.changed.send_replace(());
    }
}

/// Look now and then, until the daemon closes.
pub async fn run(state: Arc<AppState>) {
    let mut closing = state.closing.subscribe();
    let mut seen = HashMap::new();
    loop {
        check(&state, &mut seen).await;
        tokio::select! {
            () = tokio::time::sleep(EVERY) => {}
            () = state.signin_check.notified() => {}
            _ = async { closing.wait_for(|c| *c).await.is_ok() } => return,
        }
    }
}

/// Renew `profile`'s sign-in: `aws sso login` (or `aws login`) opens your browser; once you're
/// through, the card goes and the lead lets waiting work go on. Err says why not, plainly.
pub async fn renew(state: Arc<AppState>, profile: String) -> Result<(), String> {
    let text = config_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let p = profiles(&text)
        .into_iter()
        .find(|p| p.name == profile)
        .ok_or_else(|| format!("no AWS profile {profile:?} signs in here"))?;
    let verb: &[&str] = match p.how {
        How::Sso => &["sso", "login"],
        How::Login => &["login"],
    };
    let run = Command::new(aws())
        .args(verb)
        .args(["--profile", &p.name])
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let out = tokio::time::timeout(SIGN_IN, run)
        .await
        .map_err(|_| "signing in took too long; try again".to_string())?
        .map_err(|e| format!("couldn't run aws: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("AWS sign-in didn't finish: {}", err.lines().last().unwrap_or("no reason given")));
    }
    take_down(&state, &p.name).await;
    let _ = pico_core::intake::renewed(&state.store, state.clock.now(), &what(&p.name)).await;
    state.recorded();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_that_sign_in_are_found() {
        let config = "[profile amplified]\nsso_session = amplified\nregion = us-east-1\n\
                      [sso-session amplified]\nsso_start_url = https://x.awsapps.com/start\n\
                      [profile timelake]\nregion = us-east-2\nlogin_session = arn:aws:sts::1:assumed-role/R/x\n\
                      [profile keys]\naws_access_key_id = AKIA\n[default]\nsso_start_url = https://y\n";
        assert_eq!(
            profiles(config),
            [
                Profile { name: "amplified".into(), how: How::Sso },
                Profile { name: "timelake".into(), how: How::Login },
                Profile { name: "default".into(), how: How::Sso },
            ]
        );
    }

    #[test]
    fn an_expired_sign_in_is_told_from_other_failures() {
        assert!(expired("Error when retrieving token from sso: Token has expired and refresh failed"));
        assert!(expired(
            "The SSO session associated with this profile has expired or is otherwise invalid. To refresh this SSO \
             session run aws sso login with the corresponding profile."
        ));
        assert!(!expired("Could not connect to the endpoint URL: \"https://sts.amazonaws.com/\""));
    }
}
