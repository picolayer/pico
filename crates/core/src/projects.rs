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

/// What you've taught monism about project names: one name for each project ("Amplified/monorepo"
/// is "monorepo"), where things from elsewhere belong (a Slack channel's messages go to
/// "monorepo"), and decisions you moved. Kept in the store; the lead sees it too.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Naming {
    /// Another name (lowercase) → the name to use.
    #[serde(default)]
    pub aliases: std::collections::BTreeMap<String, String>,
    /// Where things from a place belong.
    #[serde(default)]
    pub places: Vec<PlaceRule>,
    /// Decisions you moved to another project, by id.
    #[serde(default)]
    pub decisions: std::collections::BTreeMap<i64, String>,
    /// The space you put a project in (lowercase project → space): `monism` in `Personal`.
    #[serde(default)]
    pub spaces: std::collections::BTreeMap<String, String>,
}

/// Things from `key` (`slack:C0BQ7NQHN21`) belong to `project`; `label` is how people say the
/// place (`#ampy-dev`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlaceRule {
    pub key: String,
    pub label: String,
    pub project: String,
}

const NAMING: &str = "project_naming";

impl Naming {
    pub async fn load(store: &monism_store::Store) -> monism_store::Result<Naming> {
        Ok(store.meta(NAMING).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub async fn save(&self, store: &monism_store::Store) -> monism_store::Result<()> {
        store.set_meta(NAMING, &serde_json::to_string(self).unwrap_or_else(|_| "{}".into())).await
    }

    /// The name to show for `raw` (a project's name, nested name or path), given your projects'
    /// names (`known`, their folders' names): `Amplified/monorepo` and `~/Developer/Amplified/monorepo`
    /// are `monorepo`; a name you renamed is its new name.
    pub fn name(&self, raw: &str, known: &[String]) -> String {
        let raw = raw.trim().trim_end_matches('/');
        let alias = |n: &str| self.aliases.get(&n.to_lowercase()).cloned();
        if let Some(a) = alias(raw) {
            return a;
        }
        let short = if raw.contains('/') { repo_name(raw) } else { raw.to_string() };
        if let Some(a) = alias(&short) {
            return a;
        }
        known.iter().find(|k| k.eq_ignore_ascii_case(&short)).cloned().unwrap_or(short)
    }

    /// Call `from` `to` from now on (and whatever was already called `from`).
    pub fn rename(&mut self, from: &str, to: &str) {
        let (from, to) = (from.trim(), to.trim());
        if from.is_empty() || to.is_empty() || from == to {
            return;
        }
        self.aliases.remove(&to.to_lowercase());
        for target in self.aliases.values_mut() {
            if target.eq_ignore_ascii_case(from) {
                *target = to.to_string();
            }
        }
        self.aliases.insert(from.to_lowercase(), to.to_string());
        for rule in &mut self.places {
            if rule.project.eq_ignore_ascii_case(from) {
                rule.project = to.to_string();
            }
        }
        for project in self.decisions.values_mut() {
            if project.eq_ignore_ascii_case(from) {
                *project = to.to_string();
            }
        }
        if let Some(space) = self.spaces.remove(&from.to_lowercase()) {
            self.spaces.entry(to.to_lowercase()).or_insert(space);
        }
    }

    /// Put `project` in `space` from now on; a blank space takes it out of the one you gave it.
    pub fn set_space(&mut self, project: &str, space: &str) {
        let (project, space) = (project.trim().to_lowercase(), space.trim());
        if project.is_empty() {
            return;
        }
        if space.is_empty() {
            self.spaces.remove(&project);
        } else {
            self.spaces.insert(project, space.to_string());
        }
    }

    /// Things from `key` belong to `project` (learned when you move a card from there).
    pub fn learn_place(&mut self, key: &str, label: &str, project: &str) {
        self.places.retain(|r| r.key != key);
        self.places.push(PlaceRule { key: key.into(), label: label.into(), project: project.into() });
    }

    /// The project things from `key` belong to, if you've shown it.
    pub fn place(&self, key: &str) -> Option<&str> {
        self.places.iter().find(|r| r.key == key).map(|r| r.project.as_str())
    }

    /// For the lead: the names to use and where things belong. Empty when nothing was taught.
    pub fn describe(&self) -> String {
        let mut out = String::new();
        for (from, to) in &self.aliases {
            out.push_str(&format!("call {from:?} {to:?}\n"));
        }
        for r in &self.places {
            out.push_str(&format!("{} ({}) belongs to {:?}\n", r.label, r.key, r.project));
        }
        for (project, space) in &self.spaces {
            out.push_str(&format!("{project:?} is part of {space:?}\n"));
        }
        out
    }
}

/// Where the space each project's folder is in is kept (see `folder_spaces`).
pub const FOLDER_SPACES: &str = "project_spaces";

/// The space each project's folder puts it in: `Amplified/monorepo` is part of `Amplified`.
/// Projects right in a code folder have none; a name found in two spaces is left out.
pub fn folder_spaces(found: &[Project]) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    let mut clashes = HashSet::new();
    for p in found {
        let Some((space, _)) = p.name.split_once('/') else { continue };
        let key = repo_name(&p.name).to_lowercase();
        match out.get(&key) {
            Some(had) if had != space => {
                clashes.insert(key);
            }
            _ => {
                out.insert(key, space.to_string());
            }
        }
    }
    for k in clashes {
        out.remove(&k);
    }
    out
}

/// Spaces: what a project is part of (`Amplified` for `monorepo`), so a card says both. The
/// project and the space are separate: Slack is neither, it's where a card came from.
#[derive(Debug, Clone, Default)]
pub struct Spaces {
    /// Lowercase project → space: the ones you set, else the folders'.
    by_project: std::collections::HashMap<String, String>,
    /// Every space's name, for matching a Slack workspace's name to one.
    names: Vec<String>,
    /// The Slack workspace you're connected to.
    team: Option<String>,
}

impl Spaces {
    pub async fn load(store: &monism_store::Store, naming: &Naming) -> monism_store::Result<Spaces> {
        let folders: std::collections::BTreeMap<String, String> =
            store.meta(FOLDER_SPACES).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        let contexts = crate::contexts::load(store).await?;
        let team = store.meta(SLACK_TEAM).await?;
        Ok(Spaces::new(folders, naming, contexts.into_iter().map(|c| c.name).collect(), team))
    }

    pub fn new(
        folders: std::collections::BTreeMap<String, String>,
        naming: &Naming,
        contexts: Vec<String>,
        team: Option<String>,
    ) -> Spaces {
        let mut by_project: std::collections::HashMap<String, String> = folders.into_iter().collect();
        by_project.extend(naming.spaces.iter().map(|(p, s)| (p.clone(), s.clone())));
        let mut names: Vec<String> = by_project.values().cloned().chain(contexts).collect();
        names.sort();
        names.dedup();
        Spaces { by_project, names, team }
    }

    /// The space a card is in: its project's, else (when it came from Slack and has no project)
    /// the workspace's.
    pub fn of(&self, project: Option<&str>, team: Option<&str>) -> Option<String> {
        match project {
            Some(p) => self.by_project.get(&p.to_lowercase()).cloned(),
            None => team.map(|t| self.team_space(t)),
        }
    }

    /// A Slack workspace's space: the space its name says (`Amplified Industries` is `Amplified`),
    /// else its name.
    pub fn team_space(&self, team: &str) -> String {
        let words: Vec<String> = team.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect();
        self.names
            .iter()
            .find(|n| words.contains(&n.to_lowercase()) || n.eq_ignore_ascii_case(team.trim()))
            .cloned()
            .unwrap_or_else(|| team.trim().to_string())
    }

    /// The space of a card from Slack that has no project: the workspace you're connected to.
    pub fn slack(&self) -> Option<String> {
        self.team.as_deref().map(|t| self.team_space(t))
    }
}

/// Where the Slack workspace's name is kept, once connected.
pub const SLACK_TEAM: &str = "slack_team";
/// The store key for the Slack workspace's address (`https://acme.slack.com/`): links to a
/// conversation when there's no message to link to (a new message drafted to someone).
pub const SLACK_URL: &str = "slack_url";

/// Where things from Slack are, as a project: never. A card whose project is the place it came
/// from (`slack`) has none, unless you have a project by that name.
pub fn is_source(project: &str, known: &[String]) -> bool {
    project.trim().eq_ignore_ascii_case("slack") && !known.iter().any(|k| k.eq_ignore_ascii_case("slack"))
}

/// Put card `id` in `project`, and learn where things from its source belong: a card from a
/// Slack channel teaches that the channel's messages go to `project`.
pub async fn move_card(
    store: &monism_store::Store,
    id: monism_protocol::CardId,
    project: &str,
    now: monism_protocol::Time,
) -> monism_store::Result<monism_protocol::Card> {
    let card = store.set_card_project(id, project, now).await?;
    let mut place = card.reply.as_ref().filter(|r| r.via == "slack").map(|r| (r.channel.clone(), r.place.clone()));
    let signal = match card.signal_id {
        Some(s) => Some(s),
        None => match card.task_id {
            Some(t) => store.task(t).await?.signal_id,
            None => None,
        },
    };
    if place.is_none()
        && let Some(s) = signal
        && let monism_protocol::SignalKind::SlackMessage { message: m } = store.signal(s).await?.kind
    {
        place = Some((m.channel, m.place));
    }
    let mut naming = Naming::load(store).await?;
    if let Some((channel, label)) = place {
        naming.learn_place(&format!("slack:{channel}"), &label, project);
        naming.save(store).await?;
    }
    Ok(card)
}

/// The project a message you're sending is about: the decision's it hands over, else the one
/// its words name (a link to one of your repos). None when it isn't about one.
pub async fn of_message(
    store: &monism_store::Store,
    title: &str,
    text: &str,
    about: Option<monism_protocol::DecisionId>,
) -> monism_store::Result<Option<String>> {
    let known: Vec<String> =
        store.meta("project_names").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    let naming = Naming::load(store).await?;
    let mut found = None;
    if let Some(id) = about {
        found = naming.decisions.get(&id.get()).cloned();
        if found.is_none()
            && let Some(t) = store.decision(id).await?.task_id
        {
            found = project_name(&store.task(t).await?.repo);
        }
    }
    Ok(found.or_else(|| named_in(title, text, &known)).map(|p| naming.name(&p, &known)))
}

/// Put decision `id` in `project` (and learn from its source, like a card).
pub async fn move_decision(
    store: &monism_store::Store,
    id: monism_protocol::DecisionId,
    project: &str,
) -> monism_store::Result<()> {
    let decision = store.decision(id).await?;
    let mut naming = Naming::load(store).await?;
    naming.decisions.insert(id.get(), project.to_string());
    if let Some(t) = decision.task_id
        && let Some(s) = store.task(t).await?.signal_id
        && let monism_protocol::SignalKind::SlackMessage { message: m } = store.signal(s).await?.kind
    {
        naming.learn_place(&format!("slack:{}", m.channel), &m.place, project);
    }
    naming.save(store).await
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

    #[test]
    fn one_name_per_project_and_the_ones_you_teach() {
        let known = vec!["monorepo".to_string(), "lenstica".to_string()];
        let mut n = Naming::default();
        assert_eq!(n.name("Amplified/monorepo", &known), "monorepo");
        assert_eq!(n.name("/Users/me/Developer/Amplified/monorepo/", &known), "monorepo");
        assert_eq!(n.name("Lenstica", &known), "lenstica");
        assert_eq!(n.name("slack", &known), "slack");

        n.rename("monorepo", "ampy");
        assert_eq!(n.name("Amplified/monorepo", &known), "ampy");
        assert_eq!(n.name("monorepo", &known), "ampy");
        // Renamed again: the old names follow; renaming back undoes it.
        n.rename("ampy", "amplified");
        assert_eq!(n.name("monorepo", &known), "amplified");
        n.rename("amplified", "monorepo");
        assert_eq!(n.name("Amplified/monorepo", &known), "monorepo");
        assert!(!n.aliases.contains_key("monorepo"));

        n.learn_place("slack:C1", "#ampy-dev", "monorepo");
        assert_eq!(n.place("slack:C1"), Some("monorepo"));
        n.rename("monorepo", "ampy");
        assert_eq!(n.place("slack:C1"), Some("ampy"));
        assert!(n.describe().contains("#ampy-dev (slack:C1) belongs to \"ampy\""));
    }

    #[test]
    fn a_project_is_part_of_a_space_and_slack_is_neither() {
        let found = |names: &[&str]| -> Vec<Project> {
            names.iter().map(|n| Project { name: (*n).into(), path: PathBuf::from(n), active: None }).collect()
        };
        let folders = folder_spaces(&found(&["Amplified/monorepo", "Amplified/infra", "monism", "a/api", "b/api"]));
        assert_eq!(folders.get("monorepo").map(String::as_str), Some("Amplified"));
        assert_eq!(folders.get("infra").map(String::as_str), Some("Amplified"));
        assert_eq!(folders.get("monism"), None, "right in a code folder: no space");
        assert_eq!(folders.get("api"), None, "in two spaces: neither");

        let mut naming = Naming::default();
        naming.set_space("monism", "Personal");
        let spaces = Spaces::new(folders, &naming, vec!["Work".into()], Some("Amplified Industries".into()));
        assert_eq!(spaces.of(Some("Monorepo"), None).as_deref(), Some("Amplified"));
        assert_eq!(spaces.of(Some("monism"), Some("Amplified Industries")).as_deref(), Some("Personal"));
        assert_eq!(spaces.of(Some("lines"), None), None);
        // No project: from Slack, the workspace's space (its name matched to one you have).
        assert_eq!(spaces.of(None, Some("Amplified Industries")).as_deref(), Some("Amplified"));
        assert_eq!(spaces.of(None, Some("Polythings")).as_deref(), Some("Polythings"));
        assert_eq!(spaces.of(None, None), None);
        assert_eq!(spaces.slack().as_deref(), Some("Amplified"));

        // Renaming a project keeps its space; a blank space takes it out.
        naming.rename("monism", "moni");
        assert_eq!(naming.spaces.get("moni").map(String::as_str), Some("Personal"));
        naming.set_space("moni", " ");
        assert!(naming.spaces.is_empty());

        let known = vec!["monorepo".to_string()];
        assert!(is_source("Slack", &known));
        assert!(!is_source("slack", &["slack".to_string()]), "unless it's one of yours");
        assert!(!is_source("monorepo", &known));
    }
}
