//! What monism learns about how you want things, and how your team works, so it does them that
//! way from then on: the rules (you tell the lead, or correct it, and it remembers; you can also
//! write them in Settings), and how you change drafts before sending them. The lead, workers and
//! the chat all see them. Only you teach it: a rule comes from your own words, never from a Slack
//! message or a worker's report.

use monism_protocol::{Learned, Time};
use monism_store::Store;
use serde::{Deserialize, Serialize};

const KEY: &str = "learned";
const EDITS: &str = "draft_edits";
/// At most this many rules are kept (the newest); a long list stops being followed.
pub const MAX: usize = 60;
/// The newest edits to drafts kept, and shown.
const KEEP_EDITS: usize = 12;
const SHOW_EDITS: usize = 5;

pub async fn load(store: &Store) -> monism_store::Result<Vec<Learned>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

async fn keep(store: &Store, all: &[Learned]) -> monism_store::Result<()> {
    store.set_meta(KEY, &serde_json::to_string(all).unwrap_or_else(|_| "[]".into())).await
}

/// Remember `rule` (replacing rule `replaces`, when it changes one). The same rule again is
/// kept once.
pub async fn remember(
    store: &Store,
    now: Time,
    rule: &str,
    team: bool,
    replaces: Option<u32>,
    from: Option<&str>,
) -> monism_store::Result<Learned> {
    let rule = clip(rule, 400);
    let mut all = load(store).await?;
    if let Some(same) = all.iter().find(|l| l.rule.eq_ignore_ascii_case(&rule) && l.team == team) {
        return Ok(same.clone());
    }
    let id = match replaces.and_then(|r| all.iter().position(|l| l.id == r)) {
        Some(i) => all.remove(i).id,
        None => next_id(&all),
    };
    let learned = Learned { id, rule, team, learned_at: now, from: from.map(|f| clip(f, 200)) };
    all.push(learned.clone());
    let drop = all.len().saturating_sub(MAX);
    all.drain(..drop);
    keep(store, &all).await?;
    Ok(learned)
}

/// Forget rule `id`; false if there's no such rule.
pub async fn forget(store: &Store, id: u32) -> monism_store::Result<bool> {
    let mut all = load(store).await?;
    let before = all.len();
    all.retain(|l| l.id != id);
    keep(store, &all).await?;
    Ok(all.len() < before)
}

/// The rules as you left them in Settings: blank ones dropped, new ones (id 0) numbered.
pub async fn save(store: &Store, now: Time, rules: &[Learned]) -> monism_store::Result<Vec<Learned>> {
    let old = load(store).await?;
    let mut all: Vec<Learned> = vec![];
    for r in rules {
        let rule = clip(&r.rule, 400);
        if rule.is_empty() {
            continue;
        }
        let was = old.iter().find(|o| r.id != 0 && o.id == r.id);
        let id = if r.id != 0 && !all.iter().any(|a| a.id == r.id) { r.id } else { next_id(&all).max(next_id(&old)) };
        let changed = was.is_none_or(|w| w.rule != rule || w.team != r.team);
        all.push(Learned {
            id,
            rule,
            team: r.team,
            learned_at: if changed { now } else { was.map_or(now, |w| w.learned_at) },
            from: if changed { None } else { was.and_then(|w| w.from.clone()) },
        });
    }
    let drop = all.len().saturating_sub(MAX);
    all.drain(..drop);
    keep(store, &all).await?;
    Ok(all)
}

fn next_id(all: &[Learned]) -> u32 {
    all.iter().map(|l| l.id).max().unwrap_or(0) + 1
}

fn clip(text: &str, max: usize) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= max { one } else { format!("{}…", one.chars().take(max - 1).collect::<String>()) }
}

/// A draft monism wrote and what you sent instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    pub at: Time,
    /// Who it went to, and where ("Anna in #eng").
    pub to: String,
    pub draft: String,
    pub sent: String,
}

pub async fn edits(store: &Store) -> monism_store::Result<Vec<Edit>> {
    Ok(store.meta(EDITS).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// You sent `sent` where monism drafted `draft`: kept when you changed it, so drafts learn.
pub async fn record_edit(store: &Store, now: Time, to: &str, draft: &str, sent: &str) -> monism_store::Result<()> {
    if draft.trim() == sent.trim() {
        return Ok(());
    }
    let mut all = edits(store).await?;
    all.push(Edit { at: now, to: to.to_string(), draft: clip(draft, 600), sent: clip(sent, 600) });
    let drop = all.len().saturating_sub(KEEP_EDITS);
    all.drain(..drop);
    store.set_meta(EDITS, &serde_json::to_string(&all).unwrap_or_else(|_| "[]".into())).await
}

/// For the lead: the rules, with their ids (so it can replace or forget one), and your latest
/// edits to drafts. None when there's nothing.
pub async fn for_lead(store: &Store) -> monism_store::Result<Option<String>> {
    section(store, true).await
}

/// For workers and the chat: the same, without ids.
pub async fn for_others(store: &Store) -> monism_store::Result<Option<String>> {
    section(store, false).await
}

async fn section(store: &Store, ids: bool) -> monism_store::Result<Option<String>> {
    let rules = load(store).await?;
    let edits = edits(store).await?;
    if rules.is_empty() && edits.is_empty() {
        return Ok(None);
    }
    let mut out = String::new();
    let line = |l: &Learned| if ids { format!("  [{}] {}\n", l.id, l.rule) } else { format!("- {}\n", l.rule) };
    let (team, yours): (Vec<&Learned>, Vec<&Learned>) = rules.iter().partition(|l| l.team);
    if !yours.is_empty() {
        out.push_str("HOW THE USER WANTS THINGS (learned from them; follow it, over your defaults):\n");
        yours.iter().for_each(|l| out.push_str(&line(l)));
    }
    if !team.is_empty() {
        out.push_str("HOW THEIR TEAM WORKS (learned from them; follow it):\n");
        team.iter().for_each(|l| out.push_str(&line(l)));
    }
    if !edits.is_empty() {
        out.push_str("HOW THE USER CHANGED DRAFTS BEFORE SENDING (newest first; write like what they sent):\n");
        for e in edits.iter().rev().take(SHOW_EDITS) {
            out.push_str(&format!("  to {}:\n    drafted: {}\n    sent:    {}\n", e.to, e.draft, e.sent));
        }
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(min: i64) -> Time {
        chrono::DateTime::parse_from_rfc3339("2026-12-04T10:00:00Z").unwrap().with_timezone(&chrono::Utc)
            + chrono::TimeDelta::minutes(min)
    }

    #[tokio::test]
    async fn rules_are_kept_replaced_forgotten_and_shown() {
        let store = Store::in_memory().await.unwrap();
        assert_eq!(for_lead(&store).await.unwrap(), None);
        let a = remember(
            &store,
            t(0),
            "A search that finds several things: a card each",
            false,
            None,
            Some("you said: a card per thing"),
        )
        .await
        .unwrap();
        let b = remember(&store, t(1), "GH-123 is a GitHub issue in the monorepo", true, None, None).await.unwrap();
        assert_eq!((a.id, b.id), (1, 2));
        let again =
            remember(&store, t(2), "a search that finds several things: a card each", false, None, None).await.unwrap();
        assert_eq!(again.id, 1, "the same rule is kept once");

        let lead = for_lead(&store).await.unwrap().unwrap();
        assert!(lead.contains("HOW THE USER WANTS THINGS"), "{lead}");
        assert!(lead.contains("  [1] A search that finds several things: a card each"), "{lead}");
        assert!(lead.contains("HOW THEIR TEAM WORKS (learned from them; follow it):\n  [2] GH-123"), "{lead}");
        assert!(for_others(&store).await.unwrap().unwrap().contains("- GH-123 is a GitHub issue"));

        let changed = remember(&store, t(3), "GH-123 is an issue in AmplifiedIndustries/monorepo", true, Some(2), None)
            .await
            .unwrap();
        assert_eq!(changed.id, 2, "replacing keeps its number");
        assert_eq!(load(&store).await.unwrap().len(), 2);
        assert!(forget(&store, 1).await.unwrap());
        assert!(!forget(&store, 1).await.unwrap());
        assert_eq!(load(&store).await.unwrap().iter().map(|l| l.id).collect::<Vec<_>>(), [2]);
    }

    #[tokio::test]
    async fn settings_edits_number_new_rules_and_keep_where_unchanged_ones_came_from() {
        let store = Store::in_memory().await.unwrap();
        remember(&store, t(0), "Short drafts", false, None, Some("you said: shorter")).await.unwrap();
        let mut rules = load(&store).await.unwrap();
        rules.push(Learned {
            id: 0,
            rule: " Reviews go in #pull-request-platform ".into(),
            team: true,
            learned_at: t(0),
            from: None,
        });
        rules.push(Learned { id: 0, rule: "  ".into(), team: false, learned_at: t(0), from: None });
        let saved = save(&store, t(5), &rules).await.unwrap();
        assert_eq!(
            saved.iter().map(|l| (l.id, l.rule.as_str(), l.team)).collect::<Vec<_>>(),
            [(1, "Short drafts", false), (2, "Reviews go in #pull-request-platform", true)]
        );
        assert_eq!(saved[0].from.as_deref(), Some("you said: shorter"), "unchanged: where it came from stays");
        assert_eq!(saved[1].learned_at, t(5));
    }

    #[tokio::test]
    async fn changed_drafts_are_kept_newest_first_and_unchanged_ones_are_not() {
        let store = Store::in_memory().await.unwrap();
        record_edit(&store, t(0), "Anna in #eng", "Yes, CI is green.", "Yes, CI is green.").await.unwrap();
        assert!(edits(&store).await.unwrap().is_empty());
        record_edit(&store, t(1), "Anna in #eng", "Hi Anna! Yes, CI is green on main.", "yep, green").await.unwrap();
        record_edit(&store, t(2), "Ken in DM", "Will do.", "on it").await.unwrap();
        let shown = for_others(&store).await.unwrap().unwrap();
        let ken = shown.find("to Ken in DM").unwrap();
        let anna = shown.find("to Anna in #eng").unwrap();
        assert!(ken < anna, "newest first: {shown}");
        assert!(shown.contains("    drafted: Hi Anna! Yes, CI is green on main.\n    sent:    yep, green"), "{shown}");
    }
}
