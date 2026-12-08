//! Usage kept back for what matters (Settings → Agents). Once an agent has used all but the
//! reserve of either of its plan windows, only critical work starts or carries on on it: a
//! situation urgent enough, or work in a project or context you named. The rest goes to another
//! agent, or waits for the window to reset. And agents kept to some projects only take work there.

use pico_agents::limits::AccountLimits;
use pico_protocol::{AgentProjects, Priority, Reserve, Time};
use pico_store::Store;

const RESERVE: &str = "reserve";
const AGENT_PROJECTS: &str = "agent_projects";

/// As you set it; none kept back until you do.
pub async fn load(store: &Store) -> pico_store::Result<Reserve> {
    Ok(store.meta(RESERVE).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `reserve` (at most [`Reserve::MAX_PERCENT`], names trimmed, blank and repeated ones
/// dropped).
pub async fn save(store: &Store, reserve: &Reserve) -> pico_store::Result<Reserve> {
    let clean = Reserve {
        percent: reserve.percent.min(Reserve::MAX_PERCENT),
        priority: reserve.priority,
        projects: names(&reserve.projects),
        contexts: names(&reserve.contexts),
    };
    store.set_meta(RESERVE, &serde_json::to_string(&clean).unwrap_or_default()).await?;
    Ok(clean)
}

/// The agents kept to some projects, as you set them.
pub async fn agent_projects(store: &Store) -> pico_store::Result<Vec<AgentProjects>> {
    Ok(store.meta(AGENT_PROJECTS).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `all` (an agent with no projects left works on any, so it's dropped).
pub async fn save_agent_projects(store: &Store, all: &[AgentProjects]) -> pico_store::Result<Vec<AgentProjects>> {
    let mut clean: Vec<AgentProjects> = vec![];
    for a in all {
        let agent = a.agent.trim().to_string();
        let projects = names(&a.projects);
        if agent.is_empty() || projects.is_empty() {
            continue;
        }
        clean.retain(|c| c.agent != agent);
        clean.push(AgentProjects { agent, projects });
    }
    store.set_meta(AGENT_PROJECTS, &serde_json::to_string(&clean).unwrap_or_else(|_| "[]".into())).await?;
    Ok(clean)
}

/// Trimmed, without blanks or repeats (in any case).
fn names(all: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for n in all.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) {
        if !out.iter().any(|o| o.eq_ignore_ascii_case(n)) {
            out.push(n.to_string());
        }
    }
    out
}

/// How much of an account's plan is used: the fuller of its 5-hour and weekly windows, a window
/// that has reset counting as empty. None when it never said.
pub fn used(limits: &AccountLimits, now: Time) -> Option<f64> {
    [limits.five_hour.as_ref(), limits.seven_day.as_ref()]
        .into_iter()
        .flatten()
        .map(|w| match w.resets_at.and_then(|r| i64::try_from(r).ok()) {
            Some(r) if r <= now.timestamp() => 0.0,
            _ => w.used,
        })
        .reduce(f64::max)
}

/// When the window that puts an account on its reserve resets, if it said.
pub fn reserve_ends(limits: &AccountLimits, reserve: &Reserve, now: Time) -> Option<Time> {
    [limits.five_hour.as_ref(), limits.seven_day.as_ref()]
        .into_iter()
        .flatten()
        .filter(|w| on_reserve(reserve, Some(w.used)))
        .filter_map(|w| w.resets_at.and_then(|r| i64::try_from(r).ok()))
        .filter(|r| *r > now.timestamp())
        .max()
        .and_then(|r| chrono::DateTime::from_timestamp(r, 0))
}

/// Whether an account that has used `used` of its plan is down to the reserve.
pub fn on_reserve(reserve: &Reserve, used: Option<f64>) -> bool {
    let kept = f64::from(reserve.percent.min(Reserve::MAX_PERCENT)) / 100.0;
    reserve.percent > 0 && used.is_some_and(|u| u >= 1.0 - kept)
}

/// What a piece of work is, for the reserve: how urgent its situation is, its project (its
/// name and the name you call it) and its context.
#[derive(Debug, Clone, Default)]
pub struct Work {
    pub priority: Option<Priority>,
    pub projects: Vec<String>,
    pub context: Option<String>,
}

/// Whether `work` may use the reserve.
pub fn critical(reserve: &Reserve, work: &Work) -> bool {
    let named = |list: &[String], n: &str| list.iter().any(|l| l.eq_ignore_ascii_case(n.trim()));
    work.priority.is_some_and(|p| p <= reserve.priority)
        || work.projects.iter().any(|p| named(&reserve.projects, p))
        || work.context.as_deref().is_some_and(|c| named(&reserve.contexts, c))
}

/// Whether `agent` may take work in `projects` (its names): agents not kept to some take any;
/// one that is takes only work in those (so not work outside any project).
pub fn allowed(all: &[AgentProjects], agent: &str, projects: &[String]) -> bool {
    match all.iter().find(|a| a.agent == agent) {
        None => true,
        Some(a) => projects.iter().any(|p| a.projects.iter().any(|q| q.eq_ignore_ascii_case(p.trim()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pico_agents::limits::Window;

    fn limits(five: f64, week: f64) -> AccountLimits {
        AccountLimits {
            five_hour: Some(Window { used: five, resets_at: Some(2_000_000_000) }),
            seven_day: Some(Window { used: week, resets_at: Some(1_000) }),
            seven_day_overage: None,
            seen_at: std::time::SystemTime::UNIX_EPOCH,
        }
    }

    fn keep(percent: u8) -> Reserve {
        Reserve { percent, ..Reserve::default() }
    }

    #[test]
    fn the_fuller_open_window_counts_and_a_reset_one_is_empty() {
        let now = chrono::DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        // The weekly window reset (at 1000): only the 5-hour one counts.
        assert_eq!(used(&limits(0.3, 0.99), now), Some(0.3));
        assert_eq!(used(&AccountLimits { five_hour: None, seven_day: None, ..limits(0.0, 0.0) }, now), None);
    }

    #[test]
    fn an_agent_is_on_its_reserve_once_all_but_it_is_used() {
        assert!(!on_reserve(&keep(20), Some(0.79)));
        assert!(on_reserve(&keep(20), Some(0.8)));
        assert!(on_reserve(&keep(20), Some(1.2)));
        assert!(!on_reserve(&keep(0), Some(1.0)), "none kept back");
        assert!(!on_reserve(&keep(20), None), "never said");
    }

    #[test]
    fn critical_work_is_urgent_enough_or_in_a_named_project_or_context() {
        let r = Reserve {
            percent: 20,
            priority: Priority::P1,
            projects: vec!["Pico".into()],
            contexts: vec!["work".into()],
        };
        let work = |p: Priority, project: &str, context: Option<&str>| Work {
            priority: Some(p),
            projects: vec![project.into()],
            context: context.map(Into::into),
        };
        assert!(critical(&r, &work(Priority::P0, "lines", None)));
        assert!(critical(&r, &work(Priority::P1, "lines", None)));
        assert!(!critical(&r, &work(Priority::P2, "lines", None)));
        assert!(critical(&r, &work(Priority::P3, "pico", None)));
        assert!(critical(&r, &work(Priority::P3, "lines", Some("Work"))));
        assert!(!critical(&r, &work(Priority::P3, "lines", Some("personal"))));
    }

    #[test]
    fn an_agent_kept_to_projects_takes_only_their_work() {
        let all = vec![AgentProjects { agent: "claude-work".into(), projects: vec!["monorepo".into()] }];
        assert!(allowed(&all, "claude-work", &["Monorepo".into()]));
        assert!(!allowed(&all, "claude-work", &["pico".into()]));
        assert!(!allowed(&all, "claude-work", &[]), "work outside any project");
        assert!(allowed(&all, "claude", &["pico".into()]), "not kept to any");
    }

    #[test]
    fn the_reserve_ends_when_the_window_that_filled_resets() {
        let now = chrono::DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let ends = reserve_ends(&limits(0.9, 0.1), &keep(20), now);
        assert_eq!(ends, chrono::DateTime::from_timestamp(2_000_000_000, 0));
        assert_eq!(reserve_ends(&limits(0.5, 0.1), &keep(20), now), None);
    }
}
