//! The PRs and issues work is about, found in what workers and the lead write: GitHub and Linear
//! links, and `#123` for a repo whose origin is on GitHub.

use monism_protocol::{RefKind, RefProvider, WorkRef};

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
    })
}

/// `#407` (or `owner/name#407`), as an issue: a bare number could be either, and GitHub sends
/// an issue link for a PR on to the PR.
fn hash_number(word: &str, repo: Option<&str>) -> Option<WorkRef> {
    // `GH-407` is GitHub's other way to write `#407`.
    if let Some(number) = word.strip_prefix("GH-").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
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
    })
}

#[cfg(test)]
mod tests {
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
                      [remote \"origin\"]\n\turl = git@github.com:olekslitus/monism.git\n";
        std::fs::write(dir.path().join(".git/config"), config).unwrap();
        assert_eq!(github_repo(dir.path().to_str().unwrap()).as_deref(), Some("olekslitus/monism"));
        assert_eq!(github_repo("/nonexistent"), None);
    }
}
