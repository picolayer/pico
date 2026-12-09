//! Cards follow their PRs and issues. Every few minutes Pico asks GitHub (through `gh`) about the
//! PRs and issues on open cards and decisions: what each really is (a bare `#123` from a Slack post
//! may be a PR) and how it is (open, draft, merged, closed; an issue done or canceled), which their
//! chips show. When one changes after its card went up (a PR merges, its issue is closed, you
//! review the PR), the lead hears it, and puts the card away with a note when that's the end of
//! it, so you don't spend time on it. A card whose PRs have all merged or closed goes on its own.
//! What had already happened when the card went up doesn't count: that card is about something
//! after it (promoting the fix, say).

use crate::AppState;
use pico_core::refs::Known;
use pico_protocol::{Card, RefKind, RefState, Time};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;

const EVERY: Duration = Duration::from_secs(180);

/// Merged, closed, done or canceled: it won't change (much), so it isn't asked about again.
fn ended(state: RefState) -> bool {
    matches!(state, RefState::Merged | RefState::Closed | RefState::Done | RefState::Canceled)
}

/// Why `card` can go, given its PRs (`#id` → what GitHub says): every PR that was still open when
/// the card went up has merged or closed since. None when it waits on no PR, or one is still open.
pub fn settled(card: &Card, prs: &[(String, Known)]) -> Option<String> {
    let waited: Vec<&(String, Known)> =
        prs.iter().filter(|(_, p)| p.ended_at.is_none_or(|t| t > card.created_at)).collect();
    if waited.is_empty() || waited.iter().any(|(_, p)| !ended(p.state)) {
        return None;
    }
    let ids = |state: RefState| -> Vec<&str> {
        waited.iter().filter(|(_, p)| p.state == state).map(|(id, _)| id.as_str()).collect()
    };
    let said = |ids: Vec<&str>, what: &str| match ids.as_slice() {
        [] => None,
        [one] => Some(format!("PR {one} {what}")),
        many => Some(format!("PRs {} {what}", many.join(", "))),
    };
    let parts: Vec<String> =
        [said(ids(RefState::Merged), "merged"), said(ids(RefState::Closed), "closed without merging")]
            .into_iter()
            .flatten()
            .collect();
    Some(parts.join("; "))
}

/// What changed about PR or issue `id` since the card went up (at `since`), in words: given what
/// was known before (`before`) and what GitHub says now.
pub fn changed(since: Time, id: &str, before: Option<&Known>, now: &Known) -> Vec<String> {
    let mut out = vec![];
    let is_new = before.is_none_or(|b| b.state != now.state);
    if is_new && now.ended_at.is_some_and(|t| t > since) {
        let what = match (now.kind, now.state) {
            (RefKind::Pr, RefState::Merged) => Some(format!("PR {id} merged")),
            (RefKind::Pr, RefState::Closed) => Some(format!("PR {id} was closed without merging")),
            (RefKind::Issue, RefState::Done) => Some(format!("issue {id} was completed")),
            (RefKind::Issue, RefState::Canceled) => Some(format!("issue {id} was closed as not planned")),
            _ => None,
        };
        out.extend(what);
    }
    if let (Some(review), Some(at)) = (&now.review, now.reviewed_at)
        && at > since
        && before.is_none_or(|b| b.reviewed_at != now.reviewed_at)
    {
        let how = match review.as_str() {
            "APPROVED" => "approved",
            "CHANGES_REQUESTED" => "requested changes on",
            _ => "reviewed (comments)",
        };
        out.push(format!("the user {how} PR {id}"));
    }
    out
}

/// Ask GitHub about `repo`#`number`: a PR or an issue, and how it is (None when `gh` can't say:
/// not installed, signed out, offline, no such thing).
pub async fn lookup(repo: String, number: u64) -> Option<Known> {
    let time = |v: &serde_json::Value, k: &str| v[k].as_str().and_then(|t| t.parse::<Time>().ok());
    let issue = gh_json(&format!("repos/{repo}/issues/{number}")).await?;
    if issue.get("pull_request").is_none_or(serde_json::Value::is_null) {
        let state = match (issue["state"].as_str()?, issue["state_reason"].as_str()) {
            ("open", _) => RefState::Open,
            (_, Some("not_planned" | "duplicate")) => RefState::Canceled,
            _ => RefState::Done,
        };
        return Some(Known {
            kind: RefKind::Issue,
            state,
            ended_at: time(&issue, "closed_at"),
            review: None,
            reviewed_at: None,
            issues: vec![],
        });
    }
    let pr = gh_json(&format!("repos/{repo}/pulls/{number}")).await?;
    let state = if pr["merged_at"].is_string() {
        RefState::Merged
    } else if pr["state"].as_str() == Some("closed") {
        RefState::Closed
    } else if pr["draft"].as_bool() == Some(true) {
        RefState::Draft
    } else {
        RefState::Open
    };
    let (review, reviewed_at) = my_review(&repo, number).await.unzip();
    let issues = linked_issues(&repo, number).await;
    Some(Known {
        kind: RefKind::Pr,
        state,
        ended_at: time(&pr, "merged_at").or_else(|| time(&pr, "closed_at")),
        review,
        reviewed_at,
        issues,
    })
}

/// The issues a PR closes, as GitHub links them (`owner/name#123`); none when it can't say.
async fn linked_issues(repo: &str, number: u64) -> Vec<String> {
    let Some((owner, name)) = repo.split_once('/') else { return vec![] };
    let query = "query($o:String!,$n:String!,$p:Int!){repository(owner:$o,name:$n){pullRequest(number:$p){closingIssuesReferences(first:10){nodes{number repository{nameWithOwner}}}}}}";
    let args = [
        "api".to_string(),
        "graphql".into(),
        "-f".into(),
        format!("query={query}"),
        "-f".into(),
        format!("o={owner}"),
        "-f".into(),
        format!("n={name}"),
        "-F".into(),
        format!("p={number}"),
    ];
    let Some(v) = gh_run(&args).await else { return vec![] };
    v["data"]["repository"]["pullRequest"]["closingIssuesReferences"]["nodes"]
        .as_array()
        .map(|nodes| {
            nodes
                .iter()
                .filter_map(|n| {
                    Some(format!("{}#{}", n["repository"]["nameWithOwner"].as_str()?, n["number"].as_u64()?))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Your latest review on a PR (not one still pending), and when.
async fn my_review(repo: &str, number: u64) -> Option<(String, Time)> {
    static LOGIN: tokio::sync::OnceCell<Option<String>> = tokio::sync::OnceCell::const_new();
    let me =
        LOGIN.get_or_init(|| async { gh_json("user").await.and_then(|u| u["login"].as_str().map(String::from)) }).await;
    let me = me.as_deref()?;
    let reviews = gh_json(&format!("repos/{repo}/pulls/{number}/reviews?per_page=100")).await?;
    reviews
        .as_array()?
        .iter()
        .filter(|r| r["user"]["login"].as_str() == Some(me) && r["state"].as_str() != Some("PENDING"))
        .filter_map(|r| Some((r["state"].as_str()?.to_string(), r["submitted_at"].as_str()?.parse::<Time>().ok()?)))
        .max_by_key(|(_, at)| *at)
}

/// `gh api <path>`, as JSON.
async fn gh_json(path: &str) -> Option<serde_json::Value> {
    gh_run(&["api".to_string(), path.to_string()]).await
}

/// `gh <args>`, its output as JSON.
async fn gh_run(args: &[String]) -> Option<serde_json::Value> {
    let out = Command::new(gh())
        .args(args)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .ok()
        .filter(|o| o.status.success())?;
    serde_json::from_slice(&out.stdout).ok()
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

/// Ask `look` about the PRs and issues on open cards and decisions, and keep what it says (their
/// chips show it). Put away the cards whose PRs are done; tell the lead what changed on the rest.
/// What went, and why.
pub async fn check<F, Fut>(state: &AppState, look: F) -> Vec<(Card, String)>
where
    F: Fn(String, u64) -> Fut,
    Fut: Future<Output = Option<Known>>,
{
    let Ok(brief) = pico_core::brief::build(&state.store).await else { return vec![] };
    let before = pico_core::refs::known(&state.store).await.unwrap_or_default();
    let mut known = before.clone();
    let keys: BTreeSet<String> = brief
        .cards
        .iter()
        .flat_map(|c| &c.refs)
        .chain(brief.needs_you.iter().flat_map(|d| &d.refs))
        .filter_map(pico_core::refs::key)
        .collect();
    for key in keys {
        if before.get(&key).is_some_and(|k| ended(k.state)) {
            continue;
        }
        let Some((repo, number)) = key.rsplit_once('#').and_then(|(r, n)| Some((r.to_string(), n.parse().ok()?)))
        else {
            continue;
        };
        if let Some(k) = look(repo, number).await {
            known.insert(key, k);
        }
    }
    let learned = known != before;
    if learned && let Err(e) = pico_core::refs::keep_known(&state.store, &known).await {
        tracing::warn!(error = %e, "couldn't keep what GitHub said about PRs and issues");
    }

    let now = state.clock.now();
    let mut gone = vec![];
    for card in brief.cards.into_iter().filter(|c| !c.keep) {
        let facts: Vec<(&str, Option<&Known>, Option<&Known>)> = card
            .refs
            .iter()
            .filter_map(|r| {
                let key = pico_core::refs::key(r)?;
                Some((r.id.as_str(), before.get(&key), known.get(&key)))
            })
            .collect();
        // Its PRs: all of them, or none if one can't be seen (don't guess).
        let prs: Option<Vec<(String, Known)>> = facts
            .iter()
            .filter(|(_, _, k)| k.is_none_or(|k| k.kind == RefKind::Pr))
            .map(|(id, _, k)| k.map(|k| ((*id).to_string(), k.clone())))
            .collect();
        if let Some(why) = prs.and_then(|prs| settled(&card, &prs)) {
            if state.store.dismiss_card(card.id, now).await.is_err() {
                continue;
            }
            let entry = serde_json::json!({"card": card.id, "title": card.title, "why": why});
            let _ = state.store.append_log(now, "card_resolved", card.task_id, &entry).await;
            gone.push((card, why));
            continue;
        }
        let what: Vec<String> =
            facts.iter().filter_map(|(id, b, k)| Some(changed(card.created_at, id, *b, (*k)?))).flatten().collect();
        if what.is_empty() {
            continue;
        }
        let what = format!("{}: on card {} (\"{}\").", what.join("; "), card.id, card.title);
        match pico_core::intake::noticed(&state.store, now, &what).await {
            Ok(_) => state.recorded(),
            Err(e) => tracing::warn!(error = %e, "couldn't tell the lead what changed on GitHub"),
        }
    }
    if learned || !gone.is_empty() {
        state.changed.send_replace(());
    }
    gone
}

/// Follow the PRs and issues on open cards until the daemon closes.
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

    fn pr(state: RefState, ended: Option<&str>) -> Known {
        Known {
            kind: RefKind::Pr,
            state,
            ended_at: ended.map(|t| t.parse().unwrap()),
            review: None,
            reviewed_at: None,
            issues: vec![],
        }
    }

    #[test]
    fn a_card_goes_when_the_prs_it_waited_on_are_done() {
        let c = card("2026-12-03T18:00:00Z");
        let merged = pr(RefState::Merged, Some("2026-12-03T19:00:00Z"));
        assert_eq!(settled(&c, &[("#26442".into(), merged.clone())]).as_deref(), Some("PR #26442 merged"));
        assert_eq!(settled(&c, &[("#1".into(), merged.clone()), ("#2".into(), pr(RefState::Open, None))]), None);
        assert_eq!(settled(&c, &[("#1".into(), merged.clone()), ("#2".into(), pr(RefState::Draft, None))]), None);
        assert_eq!(
            settled(
                &c,
                &[("#1".into(), merged.clone()), ("#2".into(), pr(RefState::Closed, Some("2026-12-03T19:30:00Z")))]
            )
            .as_deref(),
            Some("PR #1 merged; PR #2 closed without merging")
        );
        // Merged before the card went up: it's about something after that, so it stays.
        let before = pr(RefState::Merged, Some("2026-12-03T17:00:00Z"));
        assert_eq!(settled(&c, &[("#21989".into(), before.clone())]), None);
        assert_eq!(
            settled(&c, &[("#21989".into(), before), ("#22229".into(), merged)]).as_deref(),
            Some("PR #22229 merged")
        );
        assert_eq!(settled(&c, &[]), None, "no PRs, nothing to follow");
    }

    #[test]
    fn what_changed_since_the_card_went_up_is_said_once() {
        let since: Time = "2026-12-04T18:00:00Z".parse().unwrap();
        let done = Known {
            kind: RefKind::Issue,
            state: RefState::Done,
            ended_at: Some("2026-12-04T19:00:00Z".parse().unwrap()),
            review: None,
            reviewed_at: None,
            issues: vec![],
        };
        let open = Known { state: RefState::Open, ended_at: None, ..done.clone() };
        assert_eq!(changed(since, "#26618", Some(&open), &done), ["issue #26618 was completed"]);
        assert!(changed(since, "#26618", Some(&done), &done).is_empty(), "said once");
        let early = Known { ended_at: Some("2026-12-04T17:00:00Z".parse().unwrap()), ..done.clone() };
        assert!(changed(since, "#26618", None, &early).is_empty(), "done before the card: it's not news");

        let approved = Known {
            kind: RefKind::Pr,
            state: RefState::Open,
            ended_at: None,
            review: Some("APPROVED".into()),
            reviewed_at: Some("2026-12-04T18:30:00Z".parse().unwrap()),
            issues: vec![],
        };
        assert_eq!(changed(since, "#26630", None, &approved), ["the user approved PR #26630"]);
        assert!(changed(since, "#26630", Some(&approved), &approved).is_empty());
        let canceled = Known { state: RefState::Canceled, ..done };
        assert_eq!(changed(since, "#7", Some(&open), &canceled), ["issue #7 was closed as not planned"]);
    }
}
