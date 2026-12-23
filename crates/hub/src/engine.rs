//! What does the work: the lead, taking what you said one at a time, and the runs, side by side,
//! each an agent on one task. What there is to do is read from the hub, looked at again whenever
//! the log moves, and how it went is kept there; nothing here has to outlive a restart.

mod accounts;
mod agent;
mod runs;
mod steps;

use crate::backends::{Backends, Programs};
use crate::doing::Asked;
use crate::hub::{Hub, blocking};
use crate::store::Kept;
use crate::{login, projects};
use anyhow::{Context as _, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// Where the engine works.
#[derive(Clone, Debug)]
pub struct Places {
    /// Worktrees, tasks' own folders and copies of attached files go in here.
    pub work: PathBuf,
    /// The hub's own folder, which no agent may read.
    pub data: PathBuf,
    /// Where the lead may look.
    pub home: Option<PathBuf>,
    /// Where your projects are.
    pub code: Vec<PathBuf>,
}

impl Places {
    /// The usual ones, for a hub keeping its files in `data` and working in `work`.
    pub fn usual(data: PathBuf, work: PathBuf) -> Places {
        let home = dirs::home_dir();
        let code = home.as_deref().map(projects::usual_code_dirs).unwrap_or_default();
        Places { work, data, home, code }
    }
}

/// The lead and the runs, for one hub.
pub struct Engine {
    hub: Arc<Hub>,
    agents: Backends,
    places: Places,
    /// What agents (and git) get in their environment: your login shell's `PATH`.
    env: Vec<(String, String)>,
}

/// The hub is stopping: what's under way is left, to go on when it's back.
struct Stopping;

impl Engine {
    pub fn new(hub: Arc<Hub>, agents: Backends, places: Places) -> Engine {
        Engine { hub, agents, places, env: vec![] }
    }

    /// With the agents on this Mac. Asks your login shell for its `PATH`: blocking, for up to 5 s.
    pub fn with(hub: Arc<Hub>, programs: &Programs, places: Places) -> Engine {
        let env = login::login_env();
        Engine { agents: programs.backends(&env), env, ..Engine::new(hub, Backends::new(), places) }
    }

    /// Do what there is to do, until `stopping`; back once every agent is gone.
    pub async fn run(self, mut stopping: watch::Receiver<bool>) {
        let engine = Arc::new(self);
        engine.keep(|hub| hub.cut_off_runs()).await;
        // So was signing in: its program went with the hub.
        engine.keep(|hub| hub.signing_in().into_iter().try_for_each(|a| hub.sign_in_ended(a, None))).await;
        // Who does something depends on which agents there are: found out before anything starts,
        // when it was never known.
        let known = blocking(&engine.hub, Hub::knows_agents).await.unwrap_or(false);
        if !known {
            tokio::select! {
                () = stopped(&mut stopping) => return,
                () = engine.look() => {}
            }
        }
        tokio::join!(engine.lead(stopping.clone()), engine.runs(stopping.clone()), engine.accounts(stopping, known));
    }

    /// Have the hub keep something that can't be lost, trying again while it can't be (a full disk).
    async fn keep(&self, f: impl Fn(&Hub) -> Result<()> + Clone + Send + 'static) {
        for wait in [1, 5, 30, 0] {
            match blocking(&self.hub, f.clone()).await.flatten() {
                Ok(()) => return,
                Err(e) => tracing::error!("couldn't keep how it went: {e:#}"),
            }
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
    }
}

/// Copies of what you attached to `asked`, under their own names, for agents to read: their paths.
fn unpack(hub: &Hub, asked: &Asked, work: &Path) -> Result<Vec<String>> {
    let folder = work.join("asked").join(asked.name());
    std::fs::create_dir_all(&folder).with_context(|| format!("making {}", folder.display()))?;
    let mut paths: Vec<String> = vec![];
    for (i, file) in asked.files.iter().enumerate() {
        let taken = asked.files[..i].iter().any(|f| f.name.eq_ignore_ascii_case(&file.name));
        let name = if taken { format!("{}-{}", i + 1, file.name) } else { file.name.to_string() };
        let to = folder.join(name);
        paths.push(to.display().to_string());
        if to.metadata().is_ok_and(|m| m.len() == file.bytes) {
            continue;
        }
        let copied = match hub.file(&file.hash)? {
            Some(Kept::File(mut from, _)) => {
                std::fs::File::create(&to).and_then(|mut f| std::io::copy(&mut from, &mut f))
            }
            Some(Kept::Bytes(b)) => std::fs::write(&to, &b).map(|()| b.len() as u64),
            None => anyhow::bail!("{} isn't kept any more", file.name),
        };
        copied.with_context(|| format!("copying {}", file.name))?;
    }
    Ok(paths)
}

/// The hub is stopping.
async fn stopped(stopping: &mut watch::Receiver<bool>) {
    // Its sender gone is as good.
    let _ = stopping.wait_for(|s| *s).await;
}
