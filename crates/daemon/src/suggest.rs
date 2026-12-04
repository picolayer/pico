//! Completions for what you're typing in the prompt (`GET /v1/suggest?q=`): people in Slack,
//! files and folders, your projects. Fast: Slack's directory is kept and refreshed in the
//! background, so only the very first lookup waits on Slack.

use crate::AppState;
use monism_core::projects::{Project, repo_name};
use monism_protocol::api::{Suggestion, SuggestionKind};
use monism_slack::Person;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};

const MAX: usize = 10;
const MAX_PATHS: usize = 8;
const MAX_PEOPLE: usize = 6;
const MAX_PROJECTS: usize = 4;
/// How long Slack's directory is used before it's fetched again (in the background).
const PEOPLE_FRESH: Duration = Duration::from_secs(600);
/// After Slack fails, how soon to try again.
const PEOPLE_RETRY: Duration = Duration::from_secs(60);
/// Never suggested unless you've started typing their name.
const SKIP: [&str; 3] = [".git", "node_modules", "target"];

/// Slack's directory, kept for suggestions.
#[derive(Default)]
pub struct People {
    cached: std::sync::Mutex<Option<Cached>>,
    /// One first load at a time.
    loading: tokio::sync::Mutex<()>,
    refreshing: AtomicBool,
}

struct Cached {
    /// When it goes stale.
    stale_at: Instant,
    list: Arc<Vec<Person>>,
}

impl People {
    /// Forget them (Slack connected anew, or disconnected).
    pub fn clear(&self) {
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    fn get(&self) -> Option<(bool, Arc<Vec<Person>>)> {
        let cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
        cached.as_ref().map(|c| (Instant::now() >= c.stale_at, c.list.clone()))
    }

    fn set(&self, list: Vec<Person>, fresh_for: Duration) -> Arc<Vec<Person>> {
        let list = Arc::new(list);
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(Cached { stale_at: Instant::now() + fresh_for, list: list.clone() });
        list
    }

    async fn load(&self, client: &monism_slack::Client) -> Arc<Vec<Person>> {
        match client.people("").await {
            Ok(list) => self.set(list, PEOPLE_FRESH),
            Err(e) => {
                tracing::warn!(error = %e.plain(), "suggest: couldn't list Slack's people");
                self.set(vec![], PEOPLE_RETRY)
            }
        }
    }
}

/// What `q` (the word being typed) might be, best first.
pub async fn suggest(state: &Arc<AppState>, q: &str) -> Vec<Suggestion> {
    let q = q.trim();
    if q.is_empty() {
        return vec![];
    }
    if is_path(q) {
        let (q, list) = (q.to_string(), project_list(state).await);
        let home = std::env::home_dir();
        return tokio::task::spawn_blocking(move || paths(&q, home.as_deref(), &list)).await.unwrap_or_default();
    }
    let mut out = match q.strip_prefix('@') {
        Some(who) => people(state, who).await,
        None => {
            let mut out = people(state, q).await;
            out.extend(projects(&project_list(state).await, q));
            out
        }
    };
    out.truncate(MAX);
    out
}

fn is_path(q: &str) -> bool {
    q == "~"
        || q.starts_with('/')
        || q.starts_with("~/")
        || q.starts_with("./")
        || q.starts_with("../")
        || q.contains('/')
}

/// The projects the lead knows, most recently worked on first.
async fn project_list(state: &Arc<AppState>) -> Vec<Project> {
    let s = state.clone();
    let mut list =
        tokio::task::spawn_blocking(move || s.projects.lock().unwrap_or_else(PoisonError::into_inner).get().to_vec())
            .await
            .unwrap_or_default();
    list.sort_by_key(|p| std::cmp::Reverse(p.active));
    list
}

/// Files and folders that complete `q`: absolute, under your home folder (`~/`), or inside one
/// of your projects (`crates/da`). Folders first, then files, by name.
fn paths(q: &str, home: Option<&Path>, projects: &[Project]) -> Vec<Suggestion> {
    let q = if q == "~" { "~/" } else { q };
    let cut = q.rfind('/').map_or(0, |i| i + 1);
    let (dir, seg) = q.split_at(cut);
    let bases: Vec<(Option<&Project>, PathBuf)> = if dir.starts_with('/') {
        vec![(None, PathBuf::from(dir))]
    } else if let Some(rest) = dir.strip_prefix("~/") {
        home.map(|h| (None, h.join(rest))).into_iter().collect()
    } else {
        projects.iter().map(|p| (Some(p), p.path.join(dir))).collect()
    };
    let want = seg.to_lowercase();
    let mut out = Vec::new();
    for (project, base) in bases {
        let Ok(entries) = std::fs::read_dir(&base) else { continue };
        let mut found: Vec<(bool, String, PathBuf)> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let lower = name.to_lowercase();
                let hidden = name.starts_with('.') && !seg.starts_with('.');
                let skipped = SKIP.contains(&name.as_str()) && seg.is_empty();
                if !lower.starts_with(&want) || hidden || skipped {
                    return None;
                }
                // A link to a folder counts as a folder.
                let is_dir = std::fs::metadata(e.path()).is_ok_and(|m| m.is_dir());
                Some((is_dir, name, e.path()))
            })
            .collect();
        found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
        for (is_dir, name, path) in found {
            if out.len() >= MAX_PATHS {
                return out;
            }
            let slash = if is_dir { "/" } else { "" };
            let path = clean(&path);
            let detail = match project {
                Some(p) => format!("{} · {}{name}{slash}", repo_name(&p.name), dir.trim_start_matches("./")),
                None => format!("{}{slash}", tilde(&path, home)),
            };
            out.push(Suggestion {
                kind: SuggestionKind::Path,
                label: format!("{name}{slash}"),
                detail: Some(detail),
                value: format!("{}{slash}", path.display()),
                avatar: None,
            });
        }
    }
    out
}

/// `path` without `.` and `..` parts, worked out from the path alone.
fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// `path` with your home folder as `~`.
fn tilde(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// People in Slack whose name or handle starts with `q`.
async fn people(state: &Arc<AppState>, q: &str) -> Vec<Suggestion> {
    let q = q.trim();
    if q.chars().count() < 2 {
        return vec![];
    }
    let client = state.slack_client.read().unwrap_or_else(PoisonError::into_inner).clone();
    let Some(client) = client else { return vec![] };
    let list = match state.people.get() {
        Some((stale, list)) => {
            if stale && !state.people.refreshing.swap(true, Ordering::SeqCst) {
                let s = state.clone();
                tokio::spawn(async move {
                    s.people.load(&client).await;
                    s.people.refreshing.store(false, Ordering::SeqCst);
                });
            }
            list
        }
        None => {
            let _first = state.people.loading.lock().await;
            match state.people.get() {
                Some((_, list)) => list,
                None => state.people.load(&client).await,
            }
        }
    };
    ranked(&list, q)
        .into_iter()
        .take(MAX_PEOPLE)
        .map(|p| Suggestion {
            kind: SuggestionKind::Person,
            label: p.name.clone(),
            detail: Some(match &p.title {
                Some(t) => format!("@{} · {t}", p.handle),
                None => format!("@{}", p.handle),
            }),
            value: format!("@{}", p.handle),
            avatar: p.avatar.clone(),
        })
        .collect()
}

/// Who `q` could be: their whole name or handle, then a name that starts with it, then any
/// part of their name or their handle that does.
fn ranked<'a>(people: &'a [Person], q: &str) -> Vec<&'a Person> {
    let want = q.to_lowercase();
    let mut found: Vec<(u8, &Person)> = people
        .iter()
        .filter_map(|p| {
            let (name, handle) = (p.name.to_lowercase(), p.handle.to_lowercase());
            let rank = if name == want || handle == want {
                0
            } else if name.starts_with(&want) {
                1
            } else if handle.starts_with(&want) || name.split_whitespace().any(|w| w.starts_with(&want)) {
                2
            } else {
                return None;
            };
            Some((rank, p))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase())));
    found.into_iter().map(|(_, p)| p).collect()
}

/// Your projects whose name starts with `q` (most recently worked on first; an exact name first
/// of all).
fn projects(list: &[Project], q: &str) -> Vec<Suggestion> {
    let want = q.to_lowercase();
    let home = std::env::home_dir();
    let mut found: Vec<&Project> = list
        .iter()
        .filter(|p| p.name.to_lowercase().starts_with(&want) || repo_name(&p.name).to_lowercase().starts_with(&want))
        .collect();
    found.sort_by_key(|p| repo_name(&p.name).to_lowercase() != want);
    found
        .into_iter()
        .take(MAX_PROJECTS)
        .map(|p| Suggestion {
            kind: SuggestionKind::Project,
            label: p.name.clone(),
            detail: Some(tilde(&p.path, home.as_deref())),
            value: p.name.clone(),
            avatar: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(name: &str, handle: &str) -> Person {
        Person { id: handle.into(), name: name.into(), handle: handle.into(), title: None, avatar: None }
    }

    #[test]
    fn people_rank_by_how_well_they_match() {
        let list = [person("Anna Smith", "anna"), person("Dana Anders", "dana"), person("Anass Belfatmi", "anass")];
        let names = |q| ranked(&list, q).iter().map(|p| p.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names("anna"), ["Anna Smith"]);
        assert_eq!(names("an"), ["Anass Belfatmi", "Anna Smith", "Dana Anders"]);
        assert_eq!(names("bel"), ["Anass Belfatmi"]);
        assert!(names("zed").is_empty());
    }

    #[test]
    fn paths_complete_inside_projects_and_from_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("monism");
        for d in ["crates/daemon", "crates/core", "crates/.hidden", "target", "node_modules"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        std::fs::write(root.join("crates/data.txt"), "").unwrap();
        let project = Project { name: "monism".into(), path: root.clone(), active: None };

        let got = paths("crates/d", None, std::slice::from_ref(&project));
        let labels: Vec<_> = got.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["daemon/", "data.txt"], "folders first");
        assert_eq!(got[0].value, format!("{}/", root.join("crates/daemon").display()));
        assert_eq!(got[0].detail.as_deref(), Some("monism · crates/daemon/"));

        let all = paths(&format!("{}/", root.display()), None, &[]);
        let labels: Vec<_> = all.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["crates/"], "no build output or dependencies unless you type them");
        assert_eq!(paths(&format!("{}/tar", root.display()), None, &[])[0].label, "target/");
        assert!(paths("crates/.", None, std::slice::from_ref(&project)).iter().any(|s| s.label == ".hidden/"));
        assert_eq!(
            paths("./crates/../crates/co", None, &[project])[0].value,
            format!("{}/", root.join("crates/core").display())
        );
        assert!(paths("/no/such/place/x", None, &[]).is_empty());
    }

    #[test]
    fn home_is_shown_as_a_tilde() {
        let home = Path::new("/Users/me");
        assert_eq!(tilde(Path::new("/Users/me/Developer/x"), Some(home)), "~/Developer/x");
        assert_eq!(tilde(Path::new("/opt/x"), Some(home)), "/opt/x");
    }

    #[test]
    fn projects_match_by_name() {
        let p = |name: &str| Project { name: name.into(), path: PathBuf::from("/code").join(name), active: None };
        let list = [p("monorepo"), p("polythings/monism"), p("lines")];
        let got: Vec<_> = projects(&list, "mon").into_iter().map(|s| s.value).collect();
        assert_eq!(got, ["monorepo", "polythings/monism"]);
        assert_eq!(projects(&list, "monism")[0].value, "polythings/monism", "an exact name first");
    }
}
