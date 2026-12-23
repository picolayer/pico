//! Which agent does something, or why it waits: worked out from the settings and the state of each
//! account, and nothing else.

use crate::accounts::Accounts;
use crate::events::By;
use pico_protocol::{Agent, AgentId, AgentSettings, EntityKey, Login, Role, Waits, WaitsFor};

/// What needs an agent.
#[derive(Clone, Copy, Debug)]
pub enum Ask<'a> {
    /// Deciding what becomes of what you said: always critical, and in no project.
    Lead,
    Work {
        project: Option<&'a EntityKey>,
        /// It may use what's kept for critical work.
        critical: bool,
    },
}

/// Who does it, or what keeps it from being done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Run(By),
    Wait(Waits),
}

/// The first agent for it that can run now: the one chosen, or another where that's allowed. When
/// none can, it waits for the first that may do it at all.
///
/// One that isn't installed is run all the same when there's no other: what comes of that says so.
pub fn pick(ask: Ask<'_>, settings: &AgentSettings, accounts: &Accounts) -> Pick {
    let role = match ask {
        Ask::Lead => &settings.lead,
        Ask::Work { .. } => &settings.work,
    };
    let wanted = wanted(role, accounts);
    let others =
        AgentId::ALL.into_iter().filter(|a| *a != wanted && accounts.get(*a).agent.seen.login != Login::Missing);
    let mut may = std::iter::once(wanted).chain(others).filter(|a| may_take(*a, ask, settings));
    let Some(first) = may.next() else {
        return Pick::Wait(Waits { agent: wanted, on: WaitsFor::Project });
    };
    let stops = |agent| what_stops(&accounts.get(agent).agent, ask, settings);
    let Some(on) = stops(first) else { return Pick::Run(by(first, role, accounts)) };
    match may.find(|a| settings.stand_in && stops(*a).is_none()) {
        Some(other) => Pick::Run(by(other, role, accounts)),
        None => Pick::Wait(Waits { agent: first, on }),
    }
}

/// Who `role` is for: the one chosen, else the first that's signed in, else the first installed.
pub fn wanted(role: &Role, accounts: &Accounts) -> AgentId {
    let first = |fits: fn(Login) -> bool| accounts.all().find(|a| fits(a.seen.login)).map(|a| a.id);
    role.agent
        .or_else(|| first(|l| matches!(l, Login::SignedIn | Login::Unknown)))
        .or_else(|| first(|l| l != Login::Missing))
        .unwrap_or(AgentId::Claude)
}

/// Whether `agent` may do it at all: one kept to some projects does only their work.
fn may_take(agent: AgentId, ask: Ask<'_>, settings: &AgentSettings) -> bool {
    match (ask, settings.only.get(&agent)) {
        (Ask::Lead, _) | (_, None) => true,
        (Ask::Work { project, .. }, Some(only)) => project.is_some_and(|p| only.contains(p)),
    }
}

/// What keeps `agent` from doing it now, if anything.
fn what_stops(agent: &Agent, ask: Ask<'_>, settings: &AgentSettings) -> Option<WaitsFor> {
    if agent.seen.login == Login::SignedOut {
        return Some(WaitsFor::SignIn);
    }
    if agent.out.is_some() {
        return Some(WaitsFor::Usage);
    }
    // With nothing known of its windows, there's nothing to keep.
    let kept = settings.keep > 0 && agent.windows.iter().any(|w| w.used >= 100 - settings.keep.min(100));
    (kept && !matches!(ask, Ask::Lead | Ask::Work { critical: true, .. })).then_some(WaitsFor::Critical)
}

fn by(agent: AgentId, role: &Role, accounts: &Accounts) -> By {
    let on = role.runs_on.get(&agent).cloned().unwrap_or_default();
    By { agent, model: on.model, effort: on.effort, who: accounts.get(agent).agent.seen.who.clone() }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;
    use crate::events::{Actor, Event, Kind};
    use pico_protocol::{RunsOn, Seen, Window};

    const WORK: Ask<'static> = Ask::Work { project: None, critical: false };
    const CRITICAL: Ask<'static> = Ask::Work { project: None, critical: true };

    /// Both agents' accounts once `kinds` happened.
    fn accounts(kinds: impl IntoIterator<Item = Kind>) -> Accounts {
        let mut accounts = Accounts::default();
        for kind in kinds {
            accounts.apply(&Event { seq: 1, id: String::new(), at: 1, actor: Actor::Pico, kind }, true);
        }
        accounts
    }

    fn login(agent: AgentId, login: Login) -> Kind {
        Kind::AgentSeen { agent, seen: Seen { login, ..Seen::default() } }
    }

    fn used(agent: AgentId, used: u8) -> Kind {
        Kind::UsageSeen { agent, windows: vec![Window { minutes: 300, used, resets_at: Some(9) }] }
    }

    fn out(agent: AgentId) -> Kind {
        Kind::OutOfUsage { agent, until: 9, known: true }
    }

    fn on(agent: AgentId) -> AgentSettings {
        AgentSettings { work: Role { agent: Some(agent), ..Role::default() }, ..AgentSettings::default() }
    }

    fn picked(ask: Ask<'_>, settings: &AgentSettings, accounts: &Accounts) -> Result<AgentId, (AgentId, WaitsFor)> {
        match pick(ask, settings, accounts) {
            Pick::Run(by) => Ok(by.agent),
            Pick::Wait(w) => Err((w.agent, w.on)),
        }
    }

    use AgentId::{Claude, Codex};

    #[test]
    fn with_nothing_chosen_it_s_the_first_that_s_there_and_signed_in() {
        let settings = AgentSettings::default();
        assert_eq!(picked(WORK, &settings, &accounts([])), Ok(Claude), "before anything is known");
        let codex_only = accounts([login(Claude, Login::Missing), login(Codex, Login::SignedIn)]);
        assert_eq!(picked(WORK, &settings, &codex_only), Ok(Codex));
        assert_eq!(picked(Ask::Lead, &settings, &codex_only), Ok(Codex));
        let signed_out = accounts([login(Claude, Login::SignedOut), login(Codex, Login::SignedIn)]);
        assert_eq!(picked(WORK, &settings, &signed_out), Ok(Codex));
        let none = accounts([login(Claude, Login::Missing), login(Codex, Login::Missing)]);
        assert_eq!(picked(WORK, &settings, &none), Ok(Claude), "it fails, and says why");
    }

    #[test]
    fn the_one_chosen_does_it_on_the_model_chosen_for_it() {
        let mut settings = on(Codex);
        let model = RunsOn { model: Some("gpt-5.5-codex".into()), effort: Some("high".into()) };
        settings.work.runs_on.insert(Codex, model);
        let Pick::Run(by) = pick(WORK, &settings, &accounts([])) else { panic!("waits") };
        assert_eq!((by.agent, by.model.as_deref(), by.effort.as_deref()), (Codex, Some("gpt-5.5-codex"), Some("high")));
        assert_eq!(picked(Ask::Lead, &settings, &accounts([])), Ok(Claude), "the lead has its own");
    }

    #[test]
    fn out_of_usage_or_signed_out_it_waits_unless_another_may_stand_in() {
        let mut settings = on(Claude);
        let there = [login(Codex, Login::SignedIn), out(Claude)];
        assert_eq!(picked(WORK, &settings, &accounts(there.clone())), Err((Claude, WaitsFor::Usage)));
        assert_eq!(
            picked(WORK, &settings, &accounts([login(Claude, Login::SignedOut)])),
            Err((Claude, WaitsFor::SignIn))
        );
        settings.stand_in = true;
        assert_eq!(picked(WORK, &settings, &accounts(there)), Ok(Codex));
        assert_eq!(picked(WORK, &settings, &accounts([out(Claude), out(Codex)])), Err((Claude, WaitsFor::Usage)));
        let alone = [login(Codex, Login::Missing), out(Claude)];
        assert_eq!(picked(WORK, &settings, &accounts(alone)), Err((Claude, WaitsFor::Usage)));
    }

    #[test]
    fn the_last_of_a_window_is_kept_for_critical_work_and_the_lead() {
        let mut settings = AgentSettings { keep: 20, ..on(Claude) };
        let (low, room) = (accounts([used(Claude, 80)]), accounts([used(Claude, 79)]));
        assert_eq!(picked(WORK, &settings, &low), Err((Claude, WaitsFor::Critical)));
        assert_eq!(picked(WORK, &settings, &room), Ok(Claude));
        assert_eq!(picked(CRITICAL, &settings, &low), Ok(Claude));
        assert_eq!(picked(Ask::Lead, &settings, &low), Ok(Claude));
        assert_eq!(picked(WORK, &settings, &accounts([])), Ok(Claude), "nothing known, nothing kept");
        settings.keep = 0;
        assert_eq!(picked(WORK, &settings, &accounts([used(Claude, 100)])), Ok(Claude), "it says itself when it's out");
    }

    #[test]
    fn one_kept_to_some_projects_does_only_their_work() {
        let (shop, site): (EntityKey, EntityKey) = ("project:shop".parse().unwrap(), "project:site".parse().unwrap());
        let in_ = |project| Ask::Work { project: Some(project), critical: false };
        let mut settings = on(Claude);
        settings.only.insert(Claude, [shop.clone()].into());
        let none = accounts([]);
        assert_eq!(picked(in_(&shop), &settings, &none), Ok(Claude));
        assert_eq!(
            picked(in_(&site), &settings, &none),
            Ok(Codex),
            "the other does the rest, allowed to stand in or not"
        );
        assert_eq!(picked(WORK, &settings, &none), Ok(Codex));
        assert_eq!(picked(Ask::Lead, &settings, &none), Ok(Claude), "deciding isn't work in a project");
        settings.only.insert(Codex, ["project:shop".parse().unwrap()].into());
        assert_eq!(picked(in_(&site), &settings, &none), Err((Claude, WaitsFor::Project)));
    }
}
