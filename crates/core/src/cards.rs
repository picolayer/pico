//! Cards about the same thing, folded into one: a finding, the reply drafted about it and the
//! redraft are one thing to the user, so they're one card.

use pico_protocol::{Card, CardTone, MergedCard, ReplyDraft};
use pico_store::NewCard;

/// Card `into` with everything the cards `from` had: their links, refs, checks, facts, next steps
/// and what they made to read, and the newest draft not sent yet among them all. It takes the most
/// urgent priority, an alert's tone if any was one, and lists what it gathered (oldest first).
pub fn combine(into: &Card, from: &[Card]) -> (NewCard, Vec<MergedCard>) {
    let mut card = NewCard {
        key: None,
        title: into.title.clone(),
        body: into.body.clone(),
        tone: into.tone,
        task_id: into.task_id,
        situation_id: into.situation_id,
        priority: into.priority,
        links: into.links.clone(),
        checks: into.checks.clone(),
        facts: into.facts.clone(),
        actions: into.actions.clone(),
        visual: into.visual.clone(),
        signal_id: into.signal_id,
        keep: into.keep,
        project: into.project.clone(),
        refs: into.refs.clone(),
        origin: into.origin.clone(),
        reply: into.reply.clone(),
        artifacts: into.artifacts.clone(),
        by: into.by,
    };
    let mut merged = into.merged.clone();
    let mut oldest_first: Vec<&Card> = from.iter().collect();
    oldest_first.sort_by_key(|c| c.created_at);
    for f in oldest_first {
        card.priority = card.priority.min(f.priority);
        if f.tone == CardTone::Alert {
            card.tone = CardTone::Alert;
        }
        card.keep |= f.keep;
        add_new(&mut card.links, &f.links);
        add_new(&mut card.refs, &f.refs);
        add_new(&mut card.checks, &f.checks);
        add_new(&mut card.artifacts, &f.artifacts);
        for fact in &f.facts {
            if !card.facts.iter().any(|x| x.label == fact.label) {
                card.facts.push(fact.clone());
            }
        }
        for step in &f.actions {
            if !card.actions.iter().any(|x| x.label == step.label) {
                card.actions.push(step.clone());
            }
        }
        card.visual = card.visual.or_else(|| f.visual.clone());
        card.project = card.project.or_else(|| f.project.clone());
        card.origin = card.origin.or_else(|| f.origin.clone());
        card.task_id = card.task_id.or(f.task_id);
        card.signal_id = card.signal_id.or(f.signal_id);
        merged.extend(f.merged.iter().cloned());
        merged.push(MergedCard { id: f.id, title: f.title.clone() });
    }
    // The reply to send: the newest one still a draft (a redraft replaces the draft before it).
    let mut drafts: Vec<&Card> =
        std::iter::once(into).chain(from).filter(|c| c.reply.as_ref().is_some_and(ReplyDraft::unsent)).collect();
    drafts.sort_by_key(|c| c.updated_at);
    if let Some(newest) = drafts.last() {
        card.reply.clone_from(&newest.reply);
    }
    card.actions.truncate(3);
    (card, merged)
}

fn add_new<T: PartialEq + Clone>(to: &mut Vec<T>, more: &[T]) {
    for x in more {
        if !to.contains(x) {
            to.push(x.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone, Utc};
    use pico_protocol::{CardBy, CardId, Fact, Priority};

    fn card(id: i64, title: &str, minutes: i64) -> Card {
        let at = Utc.with_ymd_and_hms(2026, 12, 3, 18, 0, 0).unwrap() + Duration::minutes(minutes);
        Card {
            id: CardId(id),
            title: title.into(),
            body: None,
            tone: CardTone::Done,
            task_id: None,
            situation_id: None,
            priority: Priority::P2,
            links: vec![],
            checks: vec![],
            facts: vec![],
            actions: vec![],
            visual: None,
            signal_id: None,
            project: Some("monorepo".into()),
            keep: false,
            refs: vec![],
            origin: None,
            reply: None,
            artifacts: vec![],
            source: None,
            space: None,
            merged: vec![],
            danger: None,
            by: CardBy::Lead,
            created_at: at,
            updated_at: at,
        }
    }

    fn draft(text: &str) -> ReplyDraft {
        ReplyDraft {
            via: "slack".into(),
            to: "Adil".into(),
            place: "DM".into(),
            said: String::new(),
            draft: text.into(),
            url: None,
            channel: "D1".into(),
            thread_ts: Some("1.0".into()),
            sent_at: None,
            about: None,
            edited: None,
            sends_at: None,
            failed: None,
        }
    }

    #[test]
    fn a_finding_its_draft_and_the_redraft_are_one_card_with_the_newest_draft() {
        let mut finding = card(51, "GH-26050 turbine rows finding", 0);
        finding.priority = Priority::P1;
        finding.facts = vec![Fact { label: "rows".into(), value: "172".into(), tone: None }];
        finding.links = vec!["https://github.com/o/r/issues/26050".into()];
        let mut first = card(50, "Draft Slack update to Adil on 26050", 1);
        first.reply = Some(draft("first"));
        first.links = vec!["https://github.com/o/r/issues/26050".into()];
        let mut second = card(52, "Redraft 26050 update for Adilbek and Ken", 2);
        second.reply = Some(draft("second"));
        second.facts = vec![Fact { label: "rows".into(), value: "173".into(), tone: None }];

        let (merged, gathered) = combine(&finding, &[second, first]);
        assert_eq!(merged.priority, Priority::P1, "the most urgent of them");
        assert_eq!(merged.reply.unwrap().draft, "second", "the redraft, not the draft it replaced");
        assert_eq!(merged.links.len(), 1, "a link they share once");
        assert_eq!(merged.facts.len(), 1, "the card's own fact wins");
        let titles: Vec<_> = gathered.iter().map(|m| m.id).collect();
        assert_eq!(titles, vec![CardId(50), CardId(52)], "what it gathered, oldest first");
    }

    #[test]
    fn a_sent_reply_is_not_the_one_to_send_and_an_alert_stays_an_alert() {
        let mut into = card(1, "Deploy", 0);
        let mut sent = draft("sent");
        sent.sent_at = Some(into.created_at);
        into.reply = Some(sent);
        let mut alert = card(2, "Deploy failed", 1);
        alert.tone = CardTone::Alert;
        alert.reply = Some(draft("to send"));
        let (merged, _) = combine(&into, &[alert]);
        assert_eq!(merged.tone, CardTone::Alert);
        assert_eq!(merged.reply.unwrap().draft, "to send");
    }
}

/// Words that say nothing about what a card is about.
const COMMON: &[&str] = &[
    "about", "after", "again", "also", "been", "before", "card", "cards", "could", "done", "from", "have", "here",
    "into", "just", "like", "more", "need", "needs", "only", "over", "reply", "should", "still", "sync", "than",
    "that", "their", "them", "then", "there", "they", "this", "today", "tomorrow", "user", "waiting", "want", "were",
    "what", "when", "will", "with", "would", "your",
];

fn words(c: &Card) -> std::collections::BTreeSet<String> {
    let reply = c.reply.as_ref().map(|r| format!("{} {} {}", r.to, r.said, r.draft)).unwrap_or_default();
    format!("{} {} {reply}", c.title, c.body.as_deref().unwrap_or_default())
        .to_lowercase()
        .split(|ch: char| !(ch.is_alphanumeric() || ch == '-' || ch == '_'))
        .map(|w| w.trim_matches('-'))
        .filter(|w| w.chars().count() >= 4 && !COMMON.contains(w))
        .map(str::to_string)
        .collect()
}

/// The open cards (of `open`) that may be about the same thing as `card`: the same Slack thread,
/// or at least two telling words in common ("amplified-llm", "nadir"). The lead decides.
pub fn related<'a>(card: &Card, open: &'a [Card]) -> Vec<&'a Card> {
    let mine = words(card);
    let thread = card.source.as_ref().and_then(|s| s.url.as_deref());
    open.iter()
        .filter(|c| c.id != card.id)
        .filter(|c| {
            let same_thread = thread.is_some() && c.source.as_ref().and_then(|s| s.url.as_deref()) == thread;
            same_thread || words(c).intersection(&mine).count() >= 2
        })
        .collect()
}

/// What to tell the lead when the user finished `card` (`how`: "sent: …", "put it away") and
/// `others` may be about the same thing.
pub fn finished_note(card: &Card, how: &str, others: &[&Card]) -> String {
    let list = others.iter().map(|c| format!("{} \"{}\"", c.id, c.title)).collect::<Vec<_>>().join("; ");
    format!(
        "The user finished {} (\"{}\"): {how}. These open cards may be about the same thing: {list}. Each one \
         this settled, dismiss; one still open about the same thing, merge into the newer. One about something \
         else, leave. Say nothing.",
        card.id, card.title
    )
}

#[cfg(test)]
mod related_tests {
    use super::*;

    fn card_with(id: i64, title: &str) -> Card {
        serde_json::from_value(serde_json::json!({
            "id": id, "title": title, "body": null, "tone": "info", "task_id": null, "situation_id": null,
            "priority": "P2", "links": [], "checks": [], "facts": [], "actions": [], "visual": null,
            "signal_id": null, "project": null, "keep": false, "refs": [], "origin": null, "reply": null,
            "artifacts": [], "merged": [], "by": "lead",
            "created_at": "2026-12-09T10:00:00Z", "updated_at": "2026-12-09T10:00:00Z",
        }))
        .unwrap()
    }

    #[test]
    fn cards_about_the_same_thing_are_found_by_their_telling_words() {
        let mut a = card_with(1, "Sync with Nadir and delete amplified-llm");
        a.body = Some("the hand-made IAM policy is still attached to the developer role".into());
        let mut b = card_with(2, "Tell Nadir amplified-llm is deleted");
        b.body = Some("Detached it from DeveloperAccess".into());
        let c = card_with(3, "Sync about the deploy window tomorrow");
        let open = [a.clone(), b, c];
        assert_eq!(related(&a, &open).iter().map(|c| c.id.get()).collect::<Vec<_>>(), [2]);
        assert!(
            finished_note(&a, "put it away", &related(&a, &open))
                .contains("c2 \"Tell Nadir amplified-llm is deleted\"")
        );
    }
}
