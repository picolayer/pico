//! The git repositories on this machine, so the lead knows where projects live without being
//! told: "status of lenstica" becomes a worker in `~/Developer/lenstica`.
//!
//! It looks in your code folders (`code_dirs`, or the usual ones under your home folder:
//! `~/Developer`, `~/code`, `~/src`, ...) and two levels into each: `~/Developer/lenstica` and
//! `~/Developer/polythings/frost` are both found. Rescanned at most every few minutes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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
}

/// The usual code folders under `home` that exist (each once, though macOS sees `code` and
/// `Code` as one).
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
            out.push(Project {
                name: dir.file_name().map_or_else(|| label(dir), |n| n.to_string_lossy().into()),
                path: dir.clone(),
            });
            continue;
        }
        for child in subdirs(dir) {
            if is_repo(&child) {
                out.push(Project { name: label(&child), path: child });
                continue;
            }
            for grandchild in subdirs(&child) {
                if is_repo(&grandchild) {
                    out.push(Project { name: label(&grandchild), path: grandchild });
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
        assert_eq!(discover(std::slice::from_ref(&only)), [Project { name: "monorepo".into(), path: only }]);
    }
}
