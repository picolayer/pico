//! The git repositories on this machine, so the lead knows where projects live without being
//! told: "status of lenstica" becomes a worker in `~/Developer/lenstica`.
//!
//! It looks in your code folders (`code_dirs`, or the usual ones under your home folder:
//! `~/Developer`, `~/code`, `~/src`, ...) and two levels into each: `~/Developer/lenstica` and
//! `~/Developer/polythings/frost` are both found. Rescanned at most every few minutes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// Folder names under your home folder that usually hold code.
const USUAL: [&str; 10] = ["Developer", "code", "Code", "src", "projects", "Projects", "dev", "work", "repos", "git"];
/// Most projects listed for the lead.
const MAX: usize = 300;
const RESCAN: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The path below its code folder: `lenstica`, `polythings/frost`.
    pub name: String,
    pub path: PathBuf,
    /// When it was last worked on, as git saw it (a commit, checkout or add).
    pub active: Option<SystemTime>,
}

impl Project {
    fn at(name: String, path: PathBuf) -> Project {
        // Commits and checkouts touch logs/HEAD, staging touches index; the folder itself is the
        // fallback.
        let git = path.join(".git");
        let active = [git.join("logs/HEAD"), git.join("index"), git.join("HEAD"), git]
            .iter()
            .filter_map(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok())
            .max();
        Project { name, path, active }
    }
}

/// A project's short name from its repo path: `/code/polythings/frost` is `frost`.
pub fn repo_name(repo: &str) -> String {
    let trimmed = repo.trim_end_matches('/');
    trimmed.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or(trimmed).to_string()
}

/// The project a task in `repo` is about, for its cards: the repo's name, unless the repo is a
/// whole code folder (`~/Developer`) or your home folder, which aren't one project.
pub fn project_name(repo: &str) -> Option<String> {
    let name = repo_name(repo);
    let home = std::env::home_dir().map(|h| h.display().to_string());
    let is_home = home.is_some_and(|h| h.trim_end_matches('/') == repo.trim_end_matches('/'));
    (!is_home && !name.is_empty() && name != "~" && !USUAL.contains(&name.as_str())).then_some(name)
}

/// The usual code folders under `home` that exist (each once, though macOS sees `code` and
/// `Code` as one).
/// The one project of `known` that a card about some work names, when the work itself didn't
/// run in a project (it ran in a whole code folder). In the `title` any mention counts; in the
/// rest only as a path or `owner/name` (`olekslitus/monism`, `~/Developer/lines`), so an
/// everyday word that happens to be a project's name doesn't count. None when it names several.
pub fn named_in(title: &str, rest: &str, known: &[String]) -> Option<String> {
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_' | '.')))
            .map(|w| w.trim_matches('.').to_lowercase())
            .filter(|w| !w.is_empty())
            .collect()
    };
    let in_title = words(title);
    let in_paths: Vec<String> = rest
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | '"' | '\'' | '`'))
        .filter(|w| w.contains('/'))
        .flat_map(|w| {
            w.split('/').skip(1).map(|seg| seg.trim_end_matches(['.', ':', ';']).to_lowercase()).collect::<Vec<_>>()
        })
        .collect();
    let mut found: Vec<&String> = known
        .iter()
        .filter(|name| {
            let n = name.to_lowercase();
            in_title.contains(&n) || in_paths.contains(&n)
        })
        .collect();
    found.dedup();
    match found.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

pub fn usual_code_dirs(home: &Path) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    USUAL
        .iter()
        .map(|name| home.join(name))
        .filter(|dir| dir.is_dir())
        .filter(|dir| seen.insert(dir.canonicalize().unwrap_or_else(|_| dir.clone())))
        .collect()
}

/// Git repositories in `dirs`: each folder itself, its children and grandchildren. Hidden folders
/// are skipped, and nothing inside a repository is searched.
pub fn discover(dirs: &[PathBuf]) -> Vec<Project> {
    let mut out = Vec::new();
    for dir in dirs {
        let label = |p: &Path| p.strip_prefix(dir).unwrap_or(p).display().to_string();
        if is_repo(dir) {
            out.push(Project::at(
                dir.file_name().map_or_else(|| label(dir), |n| n.to_string_lossy().into()),
                dir.clone(),
            ));
            continue;
        }
        for child in subdirs(dir) {
            if is_repo(&child) {
                out.push(Project::at(label(&child), child));
                continue;
            }
            for grandchild in subdirs(&child) {
                if is_repo(&grandchild) {
                    out.push(Project::at(label(&grandchild), grandchild));
                }
            }
        }
    }
    out.truncate(MAX);
    out
}

fn is_repo(dir: &Path) -> bool {
    dir.join(".git").exists()
}

/// Visible subfolders, sorted by name.
fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

/// The project list, rescanned when it's a few minutes old.
#[derive(Debug, Default)]
pub struct Projects {
    dirs: Vec<PathBuf>,
    found: Vec<Project>,
    scanned: Option<Instant>,
}

impl Projects {
    pub fn new(dirs: Vec<PathBuf>) -> Projects {
        Projects { dirs, found: vec![], scanned: None }
    }

    pub fn get(&mut self) -> &[Project] {
        if self.scanned.is_none_or(|at| at.elapsed() > RESCAN) {
            self.found = discover(&self.dirs);
            self.scanned = Some(Instant::now());
        }
        &self.found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_takes_the_one_project_its_work_names() {
        let known: Vec<String> = ["monism", "lines", "lenstica"].map(String::from).to_vec();
        let named = |title: &str, rest: &str| named_in(title, rest, &known);
        assert_eq!(
            named("Make main the default branch", "main is now the default branch of olekslitus/monism"),
            Some("monism".into())
        );
        assert_eq!(named("Back up Monism", ""), Some("monism".into()));
        assert_eq!(named("Fix it", "see https://github.com/olekslitus/lines/pull/518"), Some("lines".into()));
        assert_eq!(named("Tidy up", "changed 40 lines in two files"), None, "an everyday word isn't a project");
        assert_eq!(
            named("What am I working on", "lenstica, the monorepo and ~/Developer/lines, ~/Developer/monism"),
            None,
            "several"
        );
    }

    #[test]
    fn a_repo_is_named_by_its_last_folder() {
        assert_eq!(repo_name("/code/polythings/frost"), "frost");
        assert_eq!(repo_name("/code/lenstica/"), "lenstica");
        assert_eq!(repo_name("lenstica"), "lenstica");
    }

    #[test]
    fn a_code_folder_or_home_is_not_a_project() {
        assert_eq!(project_name("/Users/me/Developer/lenstica").as_deref(), Some("lenstica"));
        assert_eq!(project_name("/Users/me/Developer"), None);
        assert_eq!(project_name("~/code/"), None);
        let home = std::env::home_dir().unwrap();
        assert_eq!(project_name(&home.display().to_string()), None);
    }

    fn repo(path: &Path) {
        std::fs::create_dir_all(path.join(".git")).unwrap();
    }

    #[test]
    fn finds_repos_two_levels_down_but_not_inside_repos_or_hidden_folders() {
        let home = tempfile::tempdir().unwrap();
        let dev = home.path().join("Developer");
        repo(&dev.join("lenstica"));
        repo(&dev.join("lenstica/vendor/lib")); // inside a repo: not listed
        repo(&dev.join("polythings/frost"));
        repo(&dev.join("polythings/timber"));
        repo(&dev.join(".cache/thing"));
        std::fs::create_dir_all(dev.join("notes")).unwrap();
        repo(&home.path().join("src/tool"));

        let dirs = usual_code_dirs(home.path());
        assert!(dirs.ends_with(&[home.path().join("src")]) && dirs.contains(&dev), "{dirs:?}");
        let names: Vec<String> = discover(&dirs).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["lenstica", "polythings/frost", "polythings/timber", "tool"]);
    }

    #[test]
    fn a_code_dir_that_is_itself_a_repo_is_one_project() {
        let dir = tempfile::tempdir().unwrap();
        let only = dir.path().join("monorepo");
        repo(&only);
        let found = discover(std::slice::from_ref(&only));
        assert_eq!(found.iter().map(|p| (p.name.as_str(), &p.path)).collect::<Vec<_>>(), [("monorepo", &only)]);
        assert!(found[0].active.is_some(), "its .git folder says when it was last touched");
    }
}
