//! Cards follow their PRs. When the PRs a card was waiting on merge or close (you merged it in
//! GitHub), the card goes on its own, and history says why. Asked of GitHub through `gh`, every
//! few minutes, only for the PRs on open cards. A PR that had already merged when the card went up
//! doesn't count: that card is about something after it (promoting the fix, say).

use crate::AppState;
use monism_protocol::{Card, RefKind, Time};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

const EVERY: Duration = Duration::from_secs(180);

/// A PR as GitHub has it now: merged, closed (without merging) or open, and since when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pr {
    pub state: PrState,
    /// When it merged or closed.
    pub ended_at: Option<Time>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrState {
    Open,
    Merged,
    Closed,
}

/// Why `card` can go, given its PRs (`#id` → how it is): every PR that was still open when the
/// card went up has merged or closed since. None when it waits on no PR, or one is still open.
pub fn settled(card: &Card, prs: &[(String, Pr)]) -> Option<String> {
    let waited: Vec<&(String, Pr)> =
        prs.iter().filter(|(_, p)| p.ended_at.is_none_or(|t| t > card.created_at)).collect();
    if waited.is_empty() || waited.iter().any(|(_, p)| p.state == PrState::Open) {
        return None;
    }
    let ids = |state: PrState| -> Vec<&str> {
        waited.iter().filter(|(_, p)| p.state == state).map(|(id, _)| id.as_str()).collect()
    };
    let said = |ids: Vec<&str>, what: &str| match ids.as_slice() {
        [] => None,
        [one] => Some(format!("PR {one} {what}")),
        many => Some(format!("PRs {} {what}", many.join(", "))),
    };
    let parts: Vec<String> =
        [said(ids(PrState::Merged), "merged"), said(ids(PrState::Closed), "closed without merging")]
            .into_iter()
            .flatten()
            .collect();
    Some(parts.join("; "))
}

/// Ask GitHub how PR `url` is (None when `gh` can't say: not installed, signed out, offline).
pub async fn lookup(url: String) -> Option<Pr> {
    let out = Command::new(gh())
        .args(["pr", "view", &url, "--json", "state,mergedAt,closedAt"])
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .ok()
        .filter(|o| o.status.success())?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let time = |k: &str| v[k].as_str().and_then(|t| t.parse::<Time>().ok());
    let state = match v["state"].as_str()? {
        "MERGED" => PrState::Merged,
        "CLOSED" => PrState::Closed,
        _ => PrState::Open,
    };
    Some(Pr { state, ended_at: time("mergedAt").or_else(|| time("closedAt")) })
}

fn gh() -> PathBuf {
    for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .chain(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from))
    {
        let p = dir.join("gh");
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from("gh")
}

/// Put away the open cards whose PRs are done, asking `look` about each PR. What went, and why.
pub async fn check<F, Fut>(state: &AppState, look: F) -> Vec<(Card, String)>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Option<Pr>>,
{
    let Ok(brief) = monism_core::brief::build(&state.store).await else { return vec![] };
    let mut known: HashMap<String, Option<Pr>> = HashMap::new();
    let mut gone = vec![];
    for card in brief.cards.into_iter().filter(|c| !c.keep) {
        let mut prs = vec![];
        for r in card.refs.iter().filter(|r| r.kind == RefKind::Pr) {
            let Some(url) = r.url.clone() else { continue };
            if !known.contains_key(&url) {
                known.insert(url.clone(), look(url.clone()).await);
            }
            // One we can't see: don't guess.
            let Some(pr) = known[&url].clone() else {
                prs.clear();
                break;
            };
            prs.push((r.id.clone(), pr));
        }
        let Some(why) = settled(&card, &prs) else { continue };
        let now = state.clock.now();
        if state.store.dismiss_card(card.id, now).await.is_err() {
            continue;
        }
        let entry = serde_json::json!({"card": card.id, "title": card.title, "why": why});
        let _ = state.store.append_log(now, "card_resolved", card.task_id, &entry).await;
        gone.push((card, why));
    }
    if !gone.is_empty() {
        state.changed.send_replace(());
    }
    gone
}

/// Follow the PRs on open cards until the daemon closes.
pub async fn run(state: Arc<AppState>) {
    let mut closing = state.closing.subscribe();
    loop {
        for (card, why) in check(&state, lookup).await {
            tracing::info!(card = %card.id, %why, "card resolved by its PRs");
        }
        tokio::select! {
            () = tokio::time::sleep(EVERY) => {}
            _ = async { closing.wait_for(|c| *c).await.is_ok() } => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(created: &str) -> Card {
        serde_json::from_value(serde_json::json!({
            "id": 1, "title": "Watch CI and mark ready", "body": null, "tone": "info", "task_id": null,
            "situation_id": null, "priority": "P2", "links": [], "checks": [], "facts": [], "actions": [],
            "visual": null, "signal_id": null, "keep": false, "project": null, "refs": [], "origin": null,
            "reply": null, "artifacts": [], "by": "lead", "created_at": created, "updated_at": created
        }))
        .unwrap()
    }

    fn pr(state: PrState, ended: Option<&str>) -> Pr {
        Pr { state, ended_at: ended.map(|t| t.parse().unwrap()) }
    }

    #[test]
    fn a_card_goes_when_the_prs_it_waited_on_are_done() {
        let c = card("2026-12-03T18:00:00Z");
        let merged = pr(PrState::Merged, Some("2026-12-03T19:00:00Z"));
        assert_eq!(settled(&c, &[("#26442".into(), merged.clone())]).as_deref(), Some("PR #26442 merged"));
        assert_eq!(settled(&c, &[("#1".into(), merged.clone()), ("#2".into(), pr(PrState::Open, None))]), None);
        assert_eq!(
            settled(
                &c,
                &[("#1".into(), merged.clone()), ("#2".into(), pr(PrState::Closed, Some("2026-12-03T19:30:00Z")))]
            )
            .as_deref(),
            Some("PR #1 merged; PR #2 closed without merging")
        );
        // Merged before the card went up: it's about something after that, so it stays.
        let before = pr(PrState::Merged, Some("2026-12-03T17:00:00Z"));
        assert_eq!(settled(&c, &[("#21989".into(), before.clone())]), None);
        assert_eq!(
            settled(&c, &[("#21989".into(), before), ("#22229".into(), merged)]).as_deref(),
            Some("PR #22229 merged")
        );
        assert_eq!(settled(&c, &[]), None, "no PRs, nothing to follow");
    }
}
