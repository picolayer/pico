//! The lead's side of notes (see [`crate::notes`]): keeping and changing them (`note`), linking
//! work to them, adding what that work found, and reminders when they come due.

use super::{Core, CoreError, Result, Trigger};
use crate::model::NoteInput;
use crate::notes;
use monism_protocol::{NoteBy, NoteId, NoteKind, Priority, Report, SignalKind, Task, Time, one_line};
use monism_store::NewNote;
use serde_json::json;

/// A reminder this far in the past is a mistake (a time read in the wrong zone), not "now".
const PAST_SLACK_MINUTES: i64 = 2;

/// `t` as an RFC 3339 time, if given.
fn time(t: Option<&str>) -> Result<Option<Time>> {
    t.map(str::trim).filter(|t| !t.is_empty()).map_or(Ok(None), |t| {
        chrono::DateTime::parse_from_rfc3339(t)
            .map(|t| Some(t.with_timezone(&chrono::Utc)))
            .map_err(|_| CoreError::Invalid(format!("{t:?} isn't an RFC 3339 time")))
    })
}

impl Core {
    /// `note`: keep a new note, or change one. Only the user's own words become their entries.
    pub(super) async fn keep_note(&mut self, a: NoteInput, t: &Trigger) -> Result<()> {
        let s = &t.signal;
        let now = self.now();
        // What the user said in this step, if they said anything.
        let message = match &s.kind {
            SignalKind::UserMessage { text } => Some(text.as_str()),
            SignalKind::DecisionAnswered { answer, .. } => Some(answer.as_str()),
            _ => None,
        };
        let said = match (a.said.as_deref().map(str::trim).filter(|w| !w.is_empty()), message) {
            (Some(said), Some(message)) => Some(notes::said_in(message, said).ok_or_else(|| {
                CoreError::Invalid(
                    "said must be the user's own words, copied exactly from their message (or left out)".into(),
                )
            })?),
            (Some(_), None) => {
                return Err(CoreError::Invalid(
                    "said is only for the user's own words, and nothing here is from them: use add".into(),
                ));
            }
            // A new note from the user's message keeps all of it, as they wrote it.
            (None, Some(message)) if a.note_id.is_none() => Some(message.trim().to_string()),
            (None, _) => None,
        };
        let added = a.add.as_deref().map(str::trim).filter(|w| !w.is_empty()).map(str::to_string);
        let remind = match (time(a.remind_at.as_deref())?, a.remind_in_minutes) {
            (Some(at), _) => Some(at),
            (None, Some(m)) => Some(now + chrono::TimeDelta::minutes(m.into())),
            (None, None) => None,
        };
        if remind.is_some_and(|at| at < now - chrono::TimeDelta::minutes(PAST_SLACK_MINUTES)) {
            return Err(CoreError::Invalid(format!(
                "that reminder is in the past (NOW is {}): give the time in UTC",
                now.format("%Y-%m-%d %H:%M UTC")
            )));
        }
        let due = time(a.due.as_deref())?;
        let project = a.project.as_deref().map(|p| one_line(p, 40)).filter(|p| !p.is_empty());
        let title = a.title.as_deref().map(notes::title).filter(|t| !t.is_empty());

        let note = match a.note_id {
            None => {
                let title = title
                    .or_else(|| said.as_deref().map(notes::title))
                    .ok_or_else(|| CoreError::Invalid("a new note needs a title".into()))?;
                let mut entries = vec![];
                entries.extend(said.as_deref().map(|w| notes::said(w, None, now)));
                entries.extend(added.as_deref().map(|w| notes::added(w, now)));
                if entries.is_empty() {
                    return Err(CoreError::Invalid("a new note needs the user's words or yours".into()));
                }
                let new = NewNote {
                    kind: a.kind.unwrap_or(NoteKind::Note),
                    title,
                    due_at: due,
                    remind_at: if a.no_reminder { None } else { remind },
                    project,
                    entries,
                    tasks: vec![],
                    source: None,
                };
                self.store.insert_note(&new, now).await?
            }
            Some(id) => {
                let status = a.status;
                let (kind, no_reminder) = (a.kind, a.no_reminder);
                self.store
                    .change_note(id, now, move |n| {
                        if let Some(w) = said {
                            n.entries.push(notes::said(&w, None, now));
                        }
                        if let Some(w) = added {
                            n.entries.push(notes::added(&w, now));
                        }
                        if let Some(t) = title {
                            n.title = t;
                        }
                        if let Some(k) = kind {
                            n.kind = k;
                        }
                        if let Some(p) = project {
                            n.project = Some(p);
                        }
                        if due.is_some() {
                            n.due_at = due;
                        }
                        if no_reminder {
                            n.remind_at = None;
                        } else if remind.is_some() {
                            n.remind_at = remind;
                        }
                        if let Some(status) = status.filter(|st| *st != n.status) {
                            let what = match status {
                                monism_protocol::NoteStatus::Done => "Done",
                                monism_protocol::NoteStatus::Dropped => "Not needed",
                                monism_protocol::NoteStatus::Open => "Back on the list",
                            };
                            n.status = status;
                            if status != monism_protocol::NoteStatus::Open {
                                n.remind_at = None;
                            }
                            n.entries.push(notes::event(now, NoteBy::Monism, what));
                        }
                    })
                    .await?
            }
        };
        // A reminder card for it that's up, but no longer true (done, put off), goes.
        if !note.is_open() || note.remind_at.is_some_and(|at| at > now) {
            self.store.dismiss_card_key(&format!("{}{}", notes::CARD_KEY, note.id.get()), now).await?;
        }
        let entry = json!({"note": note.id, "signal": s.id, "title": note.title, "status": note.status});
        self.store.append_log(now, "note_kept", s.task_id, &entry).await?;
        Ok(())
    }

    /// Work `task` started for note `id`: linked to it, and the note says so.
    pub(super) async fn link_note(&mut self, id: NoteId, task: &Task) -> Result<()> {
        let now = self.now();
        let (task_id, title) = (task.id, task.title.clone());
        self.store
            .change_note(id, now, move |n| {
                if !n.tasks.contains(&task_id) {
                    n.tasks.push(task_id);
                }
                let mut started = notes::event(now, NoteBy::Monism, &format!("Started: {title}"));
                started.task_id = Some(task_id);
                n.entries.push(started);
            })
            .await?;
        Ok(())
    }

    /// Work on a note reported: what it found goes into each note it's linked to, by code (the
    /// model never re-reads it).
    pub(super) async fn note_heard(&mut self, task: &Task, report: &Report) -> Result<()> {
        let linked: Vec<NoteId> =
            self.store.notes().await?.into_iter().filter(|n| n.tasks.contains(&task.id)).map(|n| n.id).collect();
        let now = self.now();
        for id in linked {
            let entry = notes::found(task, report, now);
            self.store.change_note(id, now, move |n| n.entries.push(entry)).await?;
        }
        Ok(())
    }

    /// Notes whose reminder is due: a card each (the reminder itself: Done on it checks the note
    /// off), a notification about it, and an entry saying so. The reminder is then cleared.
    pub(super) async fn remind_notes(&mut self, now: Time) -> Result<()> {
        for note in self.store.notes_to_remind(now).await? {
            let card = self.store.show_card(&notes::reminder_card(&note, now), now).await?;
            self.store
                .change_note(note.id, now, move |n| {
                    n.remind_at = None;
                    n.entries.push(notes::event(now, NoteBy::Monism, "Reminded you"));
                })
                .await?;
            let body = match note.kind {
                NoteKind::Todo => "Reminder".to_string(),
                _ => "You asked to be reminded".to_string(),
            };
            self.notify_about(Priority::P1, Some(card.id.to_string()), note.title.clone(), body);
            let entry = json!({"note": note.id, "card": card.id, "title": note.title});
            self.store.append_log(now, "note_reminded", None, &entry).await?;
        }
        Ok(())
    }
}
