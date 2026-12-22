//! The git repositories on this Mac, so work can be handed off "in lenstica" without your saying
//! where that is: looked for in the usual code folders under your home folder, two levels into
//! each (`~/Developer/pico` and `~/Developer/tools/pico` are both found).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Folder names under your home folder that usually hold code.
const USUAL: [&str; 10] = ["Developer", "code", "Code", "src", "projects", "Projects", "dev", "work", "repos", "git"];
/// The most projects the lead is told of, the ones worked on last first.
const MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// Its path below its code folder: `lenstica`, `tools/pico`.
    pub name: String,
    pub path: PathBuf,
    /// When it was last worked on, as git saw it (a commit, a checkout, something staged).
    pub active: Option<SystemTime>,
}

/// The usual code folders under `home` that exist, each once (macOS sees `code` and `Code` as one).
pub fn usual_code_dirs(home: &Path) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    USUAL
        .iter()
        .map(|name| home.join(name))
        .filter(|dir| dir.is_dir())
        .filter(|dir| seen.insert(dir.canonicalize().unwrap_or_else(|_| dir.clone())))
        .collect()
}

/// The repositories in `dirs` (each folder's children and grandchildren), the last worked on
/// first. Hidden folders are skipped, and nothing inside a repository is searched.
pub fn discover(dirs: &[PathBuf]) -> Vec<Project> {
    let mut found = vec![];
    for dir in dirs {
        for child in folders_in(dir) {
            if is_repo(&child) {
                found.push(project(dir, child));
            } else {
                found.extend(folders_in(&child).into_iter().filter(|g| is_repo(g)).map(|g| project(dir, g)));
            }
        }
    }
    found.sort_by_key(|p| std::cmp::Reverse(p.active));
    found.truncate(MAX);
    found
}

fn project(dir: &Path, path: PathBuf) -> Project {
    let git = path.join(".git");
    let active = [git.join("logs/HEAD"), git.join("index"), git.join("HEAD"), git]
        .iter()
        .filter_map(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok())
        .max();
    Project { name: path.strip_prefix(dir).unwrap_or(&path).display().to_string(), path, active }
}

fn is_repo(dir: &Path) -> bool {
    dir.join(".git").exists()
}

fn folders_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

/// The one project `said` names: by its name, its folder's name or its path, any case. `None`
/// when none has it, or several do.
pub fn named<'a>(said: &str, known: &'a [Project]) -> Option<&'a Project> {
    let said = said.trim().trim_end_matches('/');
    let is = |a: &str| a.eq_ignore_ascii_case(said);
    if let Some(p) = known.iter().find(|p| p.path == Path::new(said) || is(&p.name)) {
        return Some(p);
    }
    let mut by_folder = known.iter().filter(|p| p.path.file_name().is_some_and(|n| is(&n.to_string_lossy())));
    by_folder.next().filter(|_| by_folder.next().is_none())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    #[test]
    fn repos_are_found_two_levels_down_and_named_as_you_would() {
        let tmp = tempfile::tempdir().unwrap();
        for repo in ["pico", "tools/api", "tools/web", "old/web", ".hidden/x", "pico/inner"] {
            std::fs::create_dir_all(tmp.path().join(repo).join(".git")).unwrap();
        }
        let known = discover(&[tmp.path().to_path_buf()]);
        let mut names: Vec<&str> = known.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["old/web", "pico", "tools/api", "tools/web"]);
        assert_eq!(named("Pico", &known).unwrap().name, "pico");
        assert_eq!(named("api", &known).unwrap().name, "tools/api");
        assert_eq!(named(&format!("{}/pico/", tmp.path().display()), &known).unwrap().name, "pico");
        assert_eq!(named("web", &known), None, "two are called that");
        assert_eq!(named("/etc", &known), None);
    }
}
