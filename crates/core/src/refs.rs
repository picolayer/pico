//! The PRs and issues work is about, found in what workers and the lead write: GitHub and Linear
//! links, and `#123` for a repo whose origin is on GitHub.

use pico_protocol::{RefKind, RefProvider, RefState, Time, WorkRef};
use pico_store::Store;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// What GitHub last said about a PR or issue: the daemon asks every few minutes, for the ones on
/// open cards, and cards show it (and the lead hears when it changes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Known {
    /// A bare `#123` is an issue until GitHub says it's a PR.
    pub kind: RefKind,
    pub state: RefState,
    /// When it merged or closed.
    #[serde(default)]
    pub ended_at: Option<Time>,
    /// On a PR, the user's latest review (`APPROVED`, `CHANGES_REQUESTED`, `COMMENTED`), and when.
    #[serde(default)]
    pub review: Option<String>,
    #[serde(default)]
    pub reviewed_at: Option<Time>,
    /// On a PR, the issues it closes (GitHub's linked issues), by key (`owner/name#123`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issues: Vec<String>,
}

const KNOWN: &str = "ref_states";

/// The key GitHub knows a PR or issue by, either way it's linked: `owner/name#123`.
pub fn key(r: &WorkRef) -> Option<String> {
    let number = r.id.strip_prefix('#').filter(|n| n.bytes().all(|b| b.is_ascii_digit()))?;
    (r.provider == RefProvider::Github).then_some(())?;
    Some(format!("{}#{number}", r.repo.as_deref()?))
}

pub async fn known(store: &Store) -> pico_store::Result<HashMap<String, Known>> {
    Ok(store.meta(KNOWN).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

pub async fn keep_known(store: &Store, known: &HashMap<String, Known>) -> pico_store::Result<()> {
    store.set_meta(KNOWN, &serde_json::to_string(known).unwrap_or_else(|_| "{}".into())).await
}

/// `refs` as GitHub last said: a bare number that's a PR becomes one (its link too), each with
/// its state; then each once.
pub fn as_known(refs: &mut Vec<WorkRef>, known: &HashMap<String, Known>) {
    for r in refs.iter_mut() {
        let Some(k) = key(r).and_then(|key| known.get(&key)) else { continue };
        if k.kind == RefKind::Pr && r.kind == RefKind::Issue {
            r.kind = RefKind::Pr;
            if let (Some(repo), Some(n)) = (r.repo.as_deref(), r.id.strip_prefix('#')) {
                r.url = Some(format!("https://github.com/{repo}/pull/{n}"));
            }
        }
        r.state = Some(k.state);
    }
    // A PR's linked issues, always beside it.
    let linked: Vec<WorkRef> = refs
        .iter()
        .filter(|r| r.kind == RefKind::Pr)
        .filter_map(|r| known.get(&key(r)?))
        .flat_map(|k| k.issues.iter())
        .filter_map(|issue| {
            let (repo, n) = issue.rsplit_once('#')?;
            Some(WorkRef {
                kind: RefKind::Issue,
                provider: RefProvider::Github,
                id: format!("#{n}"),
                repo: Some(repo.to_string()),
                url: Some(format!("https://github.com/{repo}/issues/{n}")),
                state: known.get(issue).map(|k| k.state),
            })
        })
        .collect();
    refs.extend(linked);
    let mut seen = vec![];
    refs.retain(|r| {
        let id = (r.provider, r.id.clone(), r.repo.clone());
        let first = !seen.contains(&id);
        seen.push(id);
        first
    });
}

/// The `owner/name` of a git repo's `origin` on GitHub, from its `.git/config`.
pub fn github_repo(repo: &str) -> Option<String> {
    let config = std::fs::read_to_string(std::path::Path::new(repo).join(".git/config")).ok()?;
    let mut in_origin = false;
    for line in config.lines().map(str::trim) {
        if line.starts_with('[') {
            in_origin = line == "[remote \"origin\"]";
        } else if in_origin && let Some(url) = line.strip_prefix("url").map(|r| r.trim_start_matches([' ', '='])) {
            let path = url
                .strip_prefix("git@github.com:")
                .or_else(|| url.strip_prefix("https://github.com/"))
                .or_else(|| url.strip_prefix("ssh://git@github.com/"))?;
            let path = path.trim().trim_end_matches('/').trim_end_matches(".git");
            return (path.split('/').count() == 2).then(|| path.to_string());
        }
    }
    None
}

/// Every PR and issue `text` mentions, in order, each once. `#123` counts when `repo` (the
/// GitHub `owner/name` the work is in) is known.
pub fn find(text: &str, repo: Option<&str>) -> Vec<WorkRef> {
    let mut out: Vec<WorkRef> = vec![];
    for word in text
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | ',' | '"' | '\'' | '`'))
    {
        let word = word.trim_end_matches(['.', ':', ';', '!', '?']);
        let found = github_url(word).or_else(|| linear_url(word)).or_else(|| hash_number(word, repo));
        if let Some(r) = found {
            add(&mut out, r);
        }
    }
    out
}

/// Add `r` unless it's there already; a PR replaces the same number seen as a bare `#123`.
pub fn add(refs: &mut Vec<WorkRef>, r: WorkRef) {
    match refs.iter_mut().find(|x| x.provider == r.provider && x.id == r.id && x.repo == r.repo) {
        Some(x) if x.kind == RefKind::Issue && r.kind == RefKind::Pr && r.provider == RefProvider::Github => *x = r,
        Some(_) => {}
        None => refs.push(r),
    }
}

/// `https://github.com/owner/name/pull/518` (or `/issues/407`), with anything after the number.
fn github_url(word: &str) -> Option<WorkRef> {
    // With or without its scheme (agents write both).
    let bare = word.strip_prefix("https://").or_else(|| word.strip_prefix("http://")).unwrap_or(word);
    let rest = bare.strip_prefix("www.").unwrap_or(bare).strip_prefix("github.com/")?;
    let mut parts = rest.split(['/', '#', '?']);
    let (owner, name, kind, number) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let kind = match kind {
        "pull" => RefKind::Pr,
        "issues" => RefKind::Issue,
        _ => return None,
    };
    let number: u64 = number.parse().ok()?;
    let repo = format!("{owner}/{name}");
    let path = if kind == RefKind::Pr { "pull" } else { "issues" };
    Some(WorkRef {
        kind,
        provider: RefProvider::Github,
        id: format!("#{number}"),
        url: Some(format!("https://github.com/{repo}/{path}/{number}")),
        repo: Some(repo),
        state: None,
    })
}

/// `https://linear.app/team/issue/ENG-123/some-title`.
fn linear_url(word: &str) -> Option<WorkRef> {
    let rest = word.strip_prefix("https://linear.app/")?;
    let mut parts = rest.split('/');
    let (workspace, issue, id) = (parts.next()?, parts.next()?, parts.next()?);
    let (team, number) = id.split_once('-')?;
    let valid = issue == "issue"
        && !team.is_empty()
        && team.chars().all(|c| c.is_ascii_alphanumeric())
        && number.parse::<u64>().is_ok();
    valid.then(|| WorkRef {
        kind: RefKind::Issue,
        provider: RefProvider::Linear,
        id: id.to_uppercase(),
        repo: None,
        url: Some(format!("https://linear.app/{workspace}/issue/{id}")),
        state: None,
    })
}

/// `#407` (or `owner/name#407`), as an issue: a bare number could be either, and GitHub sends
/// an issue link for a PR on to the PR.
fn hash_number(word: &str, repo: Option<&str>) -> Option<WorkRef> {
    // `GH-407` is GitHub's other way to write `#407`; PR titles put it after an area
    // (`[CI/GH-407]`).
    let gh = word.rsplit('/').next().unwrap_or(word);
    if let Some(number) = gh.strip_prefix("GH-").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
        return hash_number(&format!("#{number}"), repo);
    }
    let (prefix, number) = word.split_once('#')?;
    let number: u64 = number.parse().ok()?;
    let repo = match prefix {
        "" => repo?.to_string(),
        p if p.split('/').count() == 2 && !p.contains(':') => p.to_string(),
        _ => return None,
    };
    Some(WorkRef {
        kind: RefKind::Issue,
        provider: RefProvider::Github,
        id: format!("#{number}"),
        url: Some(format!("https://github.com/{repo}/issues/{number}")),
        repo: Some(repo),
        state: None,
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_prs_linked_issues_show_beside_it() {
        let mut refs = find("see #27476", Some("acme/monorepo"));
        let pr = Known {
            kind: RefKind::Pr,
            state: RefState::Open,
            ended_at: None,
            review: None,
            reviewed_at: None,
            issues: vec!["acme/monorepo#27400".into()],
        };
        let issue = Known { kind: RefKind::Issue, issues: vec![], ..pr.clone() };
        let known =
            HashMap::from([("acme/monorepo#27476".to_string(), pr), ("acme/monorepo#27400".to_string(), issue)]);
        as_known(&mut refs, &known);
        let said: Vec<_> = refs.iter().map(|r| (r.kind, r.id.as_str(), r.state)).collect();
        assert_eq!(
            said,
            [(RefKind::Pr, "#27476", Some(RefState::Open)), (RefKind::Issue, "#27400", Some(RefState::Open))]
        );
        // Again: still once.
        as_known(&mut refs, &known);
        assert_eq!(refs.len(), 2);
    }
    use super::*;

    fn ids(refs: &[WorkRef]) -> Vec<(RefKind, &str, Option<&str>)> {
        refs.iter().map(|r| (r.kind, r.id.as_str(), r.repo.as_deref())).collect()
    }

    #[test]
    fn links_and_numbers_become_refs() {
        let text = "Opened https://github.com/olekslitus/lines/pull/518, fixes #407 (and acme/api#12). \
                    See https://linear.app/amplified/issue/ENG-123/flaky-login.";
        let refs = find(text, Some("olekslitus/lines"));
        assert_eq!(
            ids(&refs),
            [
                (RefKind::Pr, "#518", Some("olekslitus/lines")),
                (RefKind::Issue, "#407", Some("olekslitus/lines")),
                (RefKind::Issue, "#12", Some("acme/api")),
                (RefKind::Issue, "ENG-123", None),
            ]
        );
        assert_eq!(refs[3].url.as_deref(), Some("https://linear.app/amplified/issue/ENG-123"));
        assert_eq!(refs[1].url.as_deref(), Some("https://github.com/olekslitus/lines/issues/407"));
    }

    #[test]
    fn a_pr_post_names_its_issue_after_an_area_and_its_number_at_the_end() {
        let post = "Amplified Slack: [CI/GH-26528] Feature: Create the OIDC roles for the CI jobs (#26557)";
        let refs = find(post, Some("acme/monorepo"));
        assert_eq!(
            ids(&refs),
            [(RefKind::Issue, "#26528", Some("acme/monorepo")), (RefKind::Issue, "#26557", Some("acme/monorepo"))]
        );
        assert!(find("see a/GH-12x or GH-", Some("acme/monorepo")).is_empty());
    }

    #[test]
    fn links_without_a_scheme_and_gh_numbers_count_too() {
        let text = "PR github.com/acme/monorepo/pull/21989 (GH-21984) merged; GH-x and SGH-1 don't.";
        assert_eq!(
            ids(&find(text, Some("acme/monorepo"))),
            vec![(RefKind::Pr, "#21989", Some("acme/monorepo")), (RefKind::Issue, "#21984", Some("acme/monorepo"))]
        );
    }

    #[test]
    fn a_bare_number_needs_a_repo_and_a_pr_wins_over_it() {
        assert!(find("fix #407", None).is_empty());
        assert!(find("UTF-8 and issue 12 and C#", Some("a/b")).is_empty());
        let refs = find("#518 is https://github.com/a/b/pull/518/files", Some("a/b"));
        assert_eq!(ids(&refs), [(RefKind::Pr, "#518", Some("a/b"))]);
    }

    #[test]
    fn the_github_repo_comes_from_origin() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".git")).unwrap();
        let config = "[core]\n\tbare = false\n[remote \"upstream\"]\n\turl = git@github.com:other/x.git\n\
                      [remote \"origin\"]\n\turl = git@github.com:picolayer/pico.git\n";
        std::fs::write(dir.path().join(".git/config"), config).unwrap();
        assert_eq!(github_repo(dir.path().to_str().unwrap()).as_deref(), Some("picolayer/pico"));
        assert_eq!(github_repo("/nonexistent"), None);
    }
}
