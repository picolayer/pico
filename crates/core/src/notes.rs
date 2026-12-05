//! Notes: ideas, plans and to-dos you tell monism, kept on this machine. monism adds to them over
//! time (what it understood, what work on them found) and brings to-dos back when they're due.
//!
//! A note keeps your words and monism's apart, as separate entries that say who wrote them and
//! when. That's enforced here and in the store, not left to the model: your entries are only ever
//! your own words (checked against what you said), entries are only ever added, and only steps
//! you started may create or change a note.

use monism_protocol::{
    CardBy, CardTone, EntryKind, LaterItem, Note, NoteBy, NoteEntry, NoteKind, NoteStatus, Priority, Report, Task,
    Time, one_line,
};
use monism_store::{NewCard, Store};
use std::fmt::Write as _;

/// How many finished notes stay in the brief, so what you just did doesn't vanish at once.
const RECENT: usize = 8;
/// The key of a note's reminder card: `note:3`.
pub const CARD_KEY: &str = "note:";
/// Longest title kept.
const TITLE_MAX: usize = 120;
/// Longest entry kept (a write-up is cut here; the whole of it stays with the work).
const ENTRY_MAX: usize = 6000;

/// Words collapsed to single spaces, for comparing what was said.
fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `said`, if it's really part of `message` (the user's own words, give or take spacing and
/// case): the words as the user wrote them, taken from the message, never from the model.
pub fn said_in(message: &str, said: &str) -> Option<String> {
    let (message, said) = (words(message), words(said));
    if said.is_empty() {
        return None;
    }
    let at = message.to_lowercase().find(&said.to_lowercase())?;
    // Lowercasing can change byte lengths (rarely): only take the slice when it lines up.
    message.get(at..at + said.len()).filter(|s| s.eq_ignore_ascii_case(&said)).map(str::to_string)
}

/// A note's title as kept: one line, not too long.
pub fn title(text: &str) -> String {
    one_line(text, TITLE_MAX)
}

fn clip(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() <= ENTRY_MAX {
        return text.to_string();
    }
    format!("{}…", text.chars().take(ENTRY_MAX).collect::<String>())
}

/// What happened to a note, as an entry by `by`.
pub fn event(at: Time, by: NoteBy, text: &str) -> NoteEntry {
    NoteEntry::new(at, by, EntryKind::Event, text)
}

/// For the brief: open notes (to-dos first, the soonest first; then ideas and notes, the most
/// recently changed first), then the last few finished.
pub fn for_brief(mut notes: Vec<Note>) -> Vec<Note> {
    notes.sort_by(|a, b| {
        let rank = |n: &Note| match (n.status, n.kind) {
            (NoteStatus::Open, NoteKind::Todo) => 0,
            (NoteStatus::Open, NoteKind::Idea) => 1,
            (NoteStatus::Open, NoteKind::Note) => 2,
            _ => 3,
        };
        let when = |n: &Note| n.remind_at.into_iter().chain(n.due_at).min();
        rank(a)
            .cmp(&rank(b))
            // Soonest first; ones without a time after.
            .then_with(|| match (when(a), when(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });
    let open = notes.iter().filter(|n| n.is_open()).count();
    notes.truncate(open + RECENT);
    notes
}

/// For Later: the reminders still to come.
pub fn later_items(notes: &[Note]) -> Vec<LaterItem> {
    notes
        .iter()
        .filter(|n| n.is_open())
        .filter_map(|n| {
            Some(LaterItem { key: n.id.to_string(), title: n.title.clone(), at: Some(n.remind_at?), waiting_for: None })
        })
        .collect()
}

/// For the lead: the open notes, one line each, with the newest entry's start. None when there
/// are none.
pub async fn for_prompt(store: &Store) -> monism_store::Result<Option<String>> {
    let notes: Vec<Note> = store.notes().await?.into_iter().filter(Note::is_open).collect();
    if notes.is_empty() {
        return Ok(None);
    }
    let mut out = String::from(
        "NOTES (the user's ideas, plans and to-dos; note with note_id changes one, start_worker with note_id works on \
         one)\n",
    );
    let at = |t: Time| t.format("%Y-%m-%d %H:%M UTC").to_string();
    for n in notes.iter().take(40) {
        let _ = write!(out, "{} {} \"{}\"", n.id, n.kind, n.title);
        if let Some(p) = &n.project {
            let _ = write!(out, " project {p}");
        }
        if let Some(d) = n.due_at {
            let _ = write!(out, " due {}", at(d));
        }
        if let Some(r) = n.remind_at {
            let _ = write!(out, " remind {}", at(r));
        }
        if !n.tasks.is_empty() {
            let work = n.tasks.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
            let _ = write!(out, " work {work}");
        }
        if let Some(last) = n.entries.iter().rev().find(|e| e.kind != EntryKind::Event) {
            let who = match last.by {
                NoteBy::User => "user",
                NoteBy::Monism => "you",
            };
            let _ = write!(out, " — last ({who}): {}", one_line(&last.text, 100));
        }
        out.push('\n');
    }
    if notes.len() > 40 {
        let _ = writeln!(out, "(and {} older)", notes.len() - 40);
    }
    Ok(Some(out))
}

/// The card that reminds you of `note`.
pub fn reminder_card(note: &Note, now: Time) -> NewCard {
    let due = note
        .due_at
        .map(|d| if d <= now { "Due now".to_string() } else { format!("Due {}", d.format("%a %b %-d, %H:%M UTC")) });
    let last_said = note.entries.iter().rev().find(|e| e.by == NoteBy::User && e.kind == EntryKind::Said);
    let body = match (due, last_said) {
        (Some(d), _) => Some(d),
        (None, Some(e)) if words(&e.text) != words(&note.title) => {
            Some(format!("You said: “{}”", one_line(&e.text, 140)))
        }
        _ => None,
    };
    NewCard {
        key: Some(format!("{CARD_KEY}{}", note.id.get())),
        title: note.title.clone(),
        body,
        tone: CardTone::Info,
        task_id: None,
        situation_id: None,
        priority: Priority::P1,
        links: vec![],
        checks: vec![],
        facts: vec![],
        actions: vec![],
        visual: None,
        signal_id: None,
        keep: false,
        project: note.project.clone(),
        refs: vec![],
        origin: None,
        reply: None,
        artifacts: vec![],
        by: CardBy::Rule,
    }
}

/// The note a reminder card is about (`note:3`), if it's one.
pub fn of_card_key(key: &str) -> Option<monism_protocol::NoteId> {
    key.strip_prefix(CARD_KEY)?.parse().ok()
}

/// You put away the reminder card of note `id`: done, or (with a reason) not needed. Nothing
/// happens to a note that's no longer open, or no longer there.
pub async fn card_put_away(
    store: &Store,
    id: monism_protocol::NoteId,
    why: Option<&str>,
    now: Time,
) -> monism_store::Result<Option<Note>> {
    let note = match store.note(id).await {
        Ok(n) => n,
        Err(monism_store::StoreError::NotFound(_)) => return Ok(None),
        Err(e) => return Err(e),
    };
    if !note.is_open() {
        return Ok(None);
    }
    let why = why.map(str::trim).filter(|w| !w.is_empty()).map(|w| one_line(w, 300));
    let changed = store
        .change_note(id, now, move |n| {
            n.remind_at = None;
            match why {
                Some(why) => {
                    n.status = NoteStatus::Dropped;
                    n.entries.push(event(now, NoteBy::User, &format!("Not needed: {why}")));
                }
                None => {
                    n.status = NoteStatus::Done;
                    n.entries.push(event(now, NoteBy::User, "Done"));
                }
            }
        })
        .await?;
    Ok(Some(changed))
}

/// What work on a note found, as monism's entry: its summary, its write-up, its proof.
pub fn found(task: &Task, report: &Report, now: Time) -> NoteEntry {
    let mut text = format!("**{}**: {}", task.title, report.summary.trim());
    if let Some(b) = report.blocker.as_deref().filter(|b| !b.trim().is_empty()) {
        let _ = write!(text, "\n\nBlocked: {}", b.trim());
    }
    if let Some(w) = report.writeup.as_deref().filter(|w| !w.trim().is_empty()) {
        let _ = write!(text, "\n\n{}", w.trim());
    }
    let mut links: Vec<String> = vec![];
    if let Some(p) = report.proof.as_deref().map(str::trim).filter(|p| p.starts_with("http")) {
        links.push(p.to_string());
    }
    links.extend(report.artifacts.iter().filter_map(|a| a.url.clone()));
    NoteEntry {
        at: now,
        by: NoteBy::Monism,
        kind: EntryKind::Found,
        text: clip(&text),
        via: None,
        task_id: Some(task.id),
        links,
    }
}

/// monism's own addition to a note.
pub fn added(text: &str, now: Time) -> NoteEntry {
    NoteEntry::new(now, NoteBy::Monism, EntryKind::Note, clip(text))
}

/// Your words, kept as you wrote them.
pub fn said(text: &str, via: Option<&str>, now: Time) -> NoteEntry {
    NoteEntry { via: via.map(str::to_string), ..NoteEntry::new(now, NoteBy::User, EntryKind::Said, clip(text)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;
    use monism_protocol::NoteId;

    fn t(min: i64) -> Time {
        "2026-12-05T10:00:00Z".parse::<Time>().unwrap() + TimeDelta::minutes(min)
    }

    #[test]
    fn said_must_be_the_users_own_words() {
        let msg = "Remind me to  get groceries\ntomorrow at 6pm, and idea: a CLI for ADRs";
        assert_eq!(said_in(msg, "get groceries tomorrow at 6pm").as_deref(), Some("get groceries tomorrow at 6pm"));
        assert_eq!(said_in(msg, "IDEA: a cli for ADRs").as_deref(), Some("idea: a CLI for ADRs"), "as they wrote it");
        assert_eq!(said_in(msg, "buy groceries"), None, "the model's paraphrase isn't the user's words");
        assert_eq!(said_in(msg, "   "), None);
    }

    fn note(id: i64, kind: NoteKind, status: NoteStatus, remind: Option<i64>, updated: i64) -> Note {
        Note {
            id: NoteId(id),
            kind,
            title: format!("n{id}"),
            status,
            due_at: None,
            remind_at: remind.map(t),
            project: None,
            entries: vec![],
            tasks: vec![],
            source: None,
            created_at: t(0),
            updated_at: t(updated),
            done_at: (status == NoteStatus::Done).then(|| t(updated)),
        }
    }

    #[test]
    fn the_brief_shows_todos_soonest_first_then_ideas_then_recently_finished() {
        use NoteKind::*;
        use NoteStatus::*;
        let notes = vec![
            note(1, Idea, Open, None, 5),
            note(2, Todo, Open, None, 9),
            note(3, Todo, Open, Some(60), 1),
            note(4, Todo, Open, Some(30), 1),
            note(5, Note, Open, None, 50),
            note(6, Todo, Done, None, 20),
            note(7, Todo, Done, None, -3 * 24 * 60),
        ];
        let shown: Vec<i64> = for_brief(notes.clone()).iter().map(|n| n.id.get()).collect();
        assert_eq!(shown, [4, 3, 2, 1, 5, 6, 7], "finished ones last, the newest first");
        let many: Vec<monism_protocol::Note> = (10..30).map(|i| note(i, Todo, Done, None, i)).collect();
        assert_eq!(for_brief(many).len(), RECENT, "only the last few finished");
        let later: Vec<String> = later_items(&notes).into_iter().map(|i| i.key).collect();
        assert_eq!(later, ["n3", "n4"]);
    }

    #[test]
    fn reminder_cards_are_keyed_by_their_note() {
        let mut n = note(3, NoteKind::Todo, NoteStatus::Open, Some(0), 0);
        n.title = "Get groceries".into();
        n.entries.push(said("remind me to get groceries tomorrow at 6pm", None, t(0)));
        let card = reminder_card(&n, t(10));
        assert_eq!(card.key.as_deref(), Some("note:3"));
        assert_eq!(of_card_key("note:3"), Some(NoteId(3)));
        assert_eq!(of_card_key("task:3:done"), None);
        assert_eq!(card.body.as_deref(), Some("You said: “remind me to get groceries tomorrow at 6pm”"));
        assert_eq!(card.priority, Priority::P1);
    }
}
