//! The programs of the agents Pico runs, and what they say, in the hub's own terms: whose account
//! each is signed in to, what's left of its plan, what a run used.

use crate::agents::Refusal;
use crate::events::Used;
use crate::login;
use pico_agents::claude::ClaudeBackend;
use pico_agents::codex::CodexBackend;
use pico_agents::{Account, AgentError, Backend, Trouble, TurnUsage};
use pico_protocol::{AgentId, Login, Model, Seen, Window};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What runs each agent there is.
pub type Backends = BTreeMap<AgentId, Arc<dyn Backend>>;

/// The commands of the agents on this Mac. One that's `off` isn't there at all.
#[derive(Clone, Debug)]
pub struct Programs {
    pub claude: String,
    pub codex: String,
}

/// As a command: it's not to be run, whatever is installed.
pub const OFF: &str = "off";

impl Programs {
    /// What runs each, looked for in `env`'s `PATH`.
    pub fn backends(&self, env: &[(String, String)]) -> Backends {
        let mut backends = Backends::new();
        if self.claude != OFF {
            let program = login::find(&self.claude, env);
            backends.insert(AgentId::Claude, Arc::new(ClaudeBackend { program, ..ClaudeBackend::default() }));
        }
        if self.codex != OFF {
            let program = login::find(&self.codex, env);
            backends.insert(AgentId::Codex, Arc::new(CodexBackend { program, ..CodexBackend::default() }));
        }
        backends
    }
}

/// What an agent's program said of itself, asked for its account: none when it didn't say anything
/// that can be read.
pub fn seen(asked: Result<Account, AgentError>) -> Option<(Seen, Vec<Window>)> {
    let text = |s: Option<String>| s.filter(|s| !s.trim().is_empty()).map(Into::into);
    match asked {
        Ok(a) => {
            let model = |m: pico_agents::Model| Model {
                id: m.id.into(),
                name: m.name.into(),
                efforts: m.efforts.into_iter().map(Into::into).collect(),
            };
            let seen = Seen {
                login: if a.signed_in { Login::SignedIn } else { Login::SignedOut },
                who: text(a.who),
                plan: text(a.plan),
                model: text(a.model),
                effort: text(a.effort),
                models: a.models.into_iter().map(model).collect(),
            };
            Some((seen, windows(&a.windows)))
        }
        Err(e) if e.is_missing() => Some((Seen { login: Login::Missing, ..Seen::default() }, vec![])),
        Err(e) => {
            tracing::warn!("an agent didn't say who's signed in: {e}");
            None
        }
    }
}

pub fn windows(windows: &[pico_agents::Window]) -> Vec<Window> {
    windows.iter().map(|w| Window { minutes: w.minutes, used: w.used, resets_at: w.resets_at.map(ms) }).collect()
}

/// `trouble` as a reason to wait.
pub fn refusal(trouble: &Trouble) -> Refusal {
    match trouble {
        Trouble::OutOfUsage(limit) => Refusal::OutOfUsage { resets_at: limit.resets_at.map(ms) },
        Trouble::SignedOut => Refusal::SignedOut,
    }
}

pub fn used(usage: &TurnUsage) -> Vec<Used> {
    let one = |m: &pico_agents::ModelTokens| Used {
        model: m.model.as_str().into(),
        input: m.input,
        output: m.output,
        cache_read: m.cache_read,
        cache_write: m.cache_write,
        cost: m.cost_usd.map(millionths),
    };
    usage.models.iter().map(one).collect()
}

/// Seconds since the epoch, in ms.
fn ms(seconds: u64) -> i64 {
    i64::try_from(seconds.saturating_mul(1000)).unwrap_or(i64::MAX)
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a cost is a small number, 0 or more")]
fn millionths(dollars: f64) -> u64 {
    (dollars * 1e6).round() as u64
}
