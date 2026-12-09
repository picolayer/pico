# Stories audit

How the app measures up to [the user stories](stories.md), detail by detail, on the Mac and the
iPhone. Done on 2026-12-08 by reading the code (not by timing the running app), so "path today"
counts steps and reading, not seconds. Re-run it when a story's details change; tick items below
as they ship.

**Legend:** ✓ there · ◐ partly · ✗ missing · — doesn't apply.

## What to build, in order

Ordered by how much time each saves, times how often it's hit. Effort: S (a day or less), M (a
few days), L (more).

| # | What | Stories | Where | Effort |
|---|---|---|---|---|
| 1 | **The next card is ready after you act.** Deciding, sending or Done leaves the neighbouring card selected (Mac) or shows it next (iPhone), instead of clearing the selection or going back to the list. Every card in a row of them costs an extra open today. | 2, 3, 5 | Mac `Panel.svelte:290`, `pico.svelte.ts:1316,1652`; iPhone `DecisionDetailView.swift:240-247`, `CardDetailView.swift:355` | M |
| 2 | **Return takes the suggested option** on an open decision when nothing's typed (now it starts a new request). | 3 | `pico.svelte.ts:2002-2006` | S |
| 3 | **Honest glance counts.** The island, the menu bar and the Live Activity count every open card, including ones you've seen and "work finished" cards; count only what needs you and you haven't seen. The Live Activity also shows urgency (red, pink, amber), like the Mac's island. | 1 | `Island.svelte:77`, `pico.svelte.ts:1333,1796`, `island.ts:22`; `Island.swift:28`, `AppModel.swift:217`, `PicoActivity.swift` | M |
| 4 | **The suggested option shows its reason** in a few words, not only behind ⚖. | 3 | `Card.svelte:64`; `DecisionDetailView.swift:94`, `CardsView.swift:425` | S |
| 5 | **A closed decision card has its one line**, like a note card (the gist, or the suggestion), so triage doesn't need opening decisions. | 2 | `Card.svelte:106,118` | S |
| 6 | **Decide from the lock screen.** Decision notifications get their options as actions (with the suggested one first), lose the internal ids ("d12:", "from t5"), and batched ones ("3 things need you") open the cards. | 9 | `lead/handlers.rs:304-309,205,412-441`, `workers.rs:557`, `notify.rs:69`; `Notifications.swift:79` | M |
| 7 | **Replies send fast.** iPhone: no confirmation dialog before Send (take-back covers it). Mac: the draft has focus when the card opens, so ⌘↵ sends; ⌘1 is Send on a reply card. | 5 | `CardDetailView.swift:290-323`; `NoteCard.svelte:223-232,389` | S |
| 8 | **Open a running task on the Mac**: a task row and a request's task chip open the task in the reader (what it's doing, its steps so far, its thread), as the iPhone's task screen does. | 7 | `TaskRow.svelte`, `Request.svelte:56`, `pico.svelte.ts:2070` | M |
| 9 | **History finds things**: search (title, project, what you chose), decisions carry their project, a card closed without anything else says what it was rather than "Done", and more than the last 100. | 8 | `HistoryList.svelte`, `daemon/lib.rs:1031`, `history.rs:54,75`, `client.ts:288`; `HistoryView.swift` | M |
| 10 | **One order on both.** The iPhone puts every decision in a "Decide" section above even P0 cards; the Mac sorts by urgency with decisions first within each level. Pick one (see Open questions). | 2, 9 | `CardsView.swift:129-135`; `pico.svelte.ts:2150` | S |
| 11 | **Task status you can tell apart** in the Mac's request chips: paused isn't running, blocked isn't failed, waiting on you isn't waiting for usage (the iPhone and the inline pill already do this). | 7 | `TaskChips.svelte:14-25` | S |
| 12 | **The phone keeps a request's row while its work runs**, as the Mac does (it settles 90 s after "On it." now). | 6, 7 | `RequestsView.swift:39,103-107` | S |
| 13 | **Say when a source is down** (Slack signed out, GitHub failing) on the panel, so an empty list means empty. | 10 | brief has no source health; `slack/socket.rs:225`, `Settings.svelte:115` | M |
| 14 | **Asked twice, it says it's already running**, with the task's chip, instead of starting it again. | 6 | `core/lead/handlers.rs:141`, `prompt.rs` | M |
| 15 | **Decisions written to the stories**: the lead's `ask_user` rules gain what the worker rules have (say once what all options share; explain terms you might not know), and both say how Pico knows (the evidence), while still leaving out how it searched. | 3, 4 | `prompt.rs:22-33,225-239` | S |
| 16 | **Where and how long for tasks**: the branch, and time since it started, not since its last step. | 7 | `TaskRow.svelte:44`, `TaskLine`; `TasksView.swift:88` | S |
| 17 | **PR and issue chips on the iPhone's rows**, as on the Mac's closed cards. | 2 | `CardsView.swift:444-465` | S |
| 18 | **The new mark follows you across devices**: opening a card on one clears it on the other. | 1, 2 | `pico.svelte.ts:1880`; `AppModel.swift:162-213` | M |

## Open questions

- **Decisions above everything, or by urgency?** Story 2 says "decisions above news". The Mac
  puts a P0 note above a P2 decision; the iPhone puts every decision first. The recommendation is
  the Mac's: urgency first, decisions first within each level, since a P0 outage outranks a P2
  choice. Then the iPhone follows.
- **"On it." on the Mac.** The Mac shows the task's chip in place of the words (a test checks the
  words don't show); the iPhone shows both. The chip says more with less, so the Mac is likely
  right and story 6 should say "the task's chip" rather than "On it."

## Story by story

### 1. Glance

| Detail | Mac | iPhone |
|---|---|---|
| Points of light say how many and how urgent | ✓ count plus one point for the most pressing (`Island.svelte:291-317`) | ◐ pose and count only, in the accent; no urgency (`PicoActivity.swift:58-79`) |
| Pico's pose follows the brief | ✓ (`tray.ts:85-93`); one colour, so urgent looks like normal | ✓ the Live Activity's pose |
| Running work never looks like waiting | ◐ separate side of the island; but "work finished" cards count as needing you | ◐ same leak (`Island.swift:28`) |
| Nothing lights up for what you've seen | ✗ every open card counts | ✗ same |

**Path today:** Mac, no clicks: one number and one point. iPhone: no taps while a Live Activity
runs, else open the app.

### 2. Triage

| Detail | Mac | iPhone |
|---|---|---|
| Most urgent first; decisions above news | ◐ by urgency; decisions first only within a level | ◐ every decision first, even above P0 |
| Title is the concern | ◐ asked of decisions; cards only "a few words"; task cards "title: blocked" | ◐ same data |
| Project and PR/issue chips | ✓ | ◐ project only on rows |
| One line of what Pico found | ◐ notes yes, decisions no | ✓ |
| Age | ✓ | ✓ |
| New mark only on unopened | ✓ per machine | ✓ per device, not shared |
| Same card never twice | ◐ left to the lead (`merge_cards`); no dedupe by PR or thread | ◐ same |
| Arrow keys move, the open card follows | ✓ | — |

**Path today:** Mac, one action to open, then about 3–4 short pieces per card; decisions need
opening for their gist. iPhone, one tap (two if on another tab).

### 3. Decide

| Detail | Mac | iPhone |
|---|---|---|
| The question is the concern, says why | ◐ why shown on open; "how Pico knows" is left out by the prompt | ◐ same |
| Suggested first, with its reason | ◐ first and starred; reason behind ⚖ | ◐ same; row says "Suggested: X" |
| Options one line; pros, cons, undo one step away | ✓ | ✓ plus ⚠ on one-way options and a confirm |
| Shared context said once, above | ◐ worker rules only | ◐ same |
| A key per option; Return takes the suggestion | ◐ ⌘1–9 yes, off while the reader is open; Return no | — |
| Hazed with time to take back | ✓ 5 s, ⌘Z | ✓ |
| Next card ready | ✗ selection cleared | ✗ back to the list |
| A typed question goes to its chat | ✓ heuristic ("?" or a question word) | ✓ same |

**Path today:** Mac, 2 clicks or ⌥Space, ↓, ⌘1. iPhone, 2 taps (3 for a one-way option), then
back on the list.

### 4. Ask before deciding

| Detail | Mac | iPhone |
|---|---|---|
| "Ask about this…" on the card | ◐ a button that opens the chat over the card | ✓ a field on the decision's screen |
| The answer in sight, beside the options | ◐ above the options once back; covered while asking (the chat has the options in its footer) | ◐ below the options, may need a scroll |
| The answer knows more than the card | ◐ task, steps, earlier answers, the code; not the Slack thread or the lead's history | ◐ same |
| Terms explained without asking | ◐ worker rules only; nothing in the UI | ◐ same |

**Path today:** about 3 clicks or taps plus typing, on both.

### 5. Reply for me

| Detail | Mac | iPhone |
|---|---|---|
| Who asked and what, first | ✓ | ◐ the message sits after the body and facts |
| Draft in your voice, editable in place | ✓ not focused on open | ✓ |
| Send is the main step; take back after | ✓ ⌘↵ only inside the draft; ⌘1 starts a step, not Send | ◐ every Send asks to confirm |
| Name opens a DM; links open in Slack | ✓ | ✓ |

**Path today:** Mac, 2 clicks. iPhone, 3 taps and maybe a scroll, then back on the list.

### 6. Hand off work

| Detail | Mac | iPhone |
|---|---|---|
| The prompt is there, with focus | ✓ (hidden in Settings) | ◐ on the home tabs, not focused at launch |
| Chips as you type; Tab takes a suggestion | ✓ | ◐ links in a strip, people as plain text |
| The shield says the level | ✓ by icon; name on hover | ✓ |
| "On it." and the task's chip, live | ◐ chip, no words (see Open questions) | ◐ both; the row settles after 90 s |
| Asked twice: already running | ✗ | ✗ |

**Path today:** Mac, the hotkey, the sentence, Return. iPhone, 2 taps and the sentence.

### 7. Check on work

| Detail | Mac | iPhone |
|---|---|---|
| Status in the chip's icon | ◐ request chips merge paused/running, blocked/failed | ✓ |
| Where and how long | ◐ repo and time since last step; no branch | ◐ same |
| What it's doing; the thread a click away | ◐ summary shown; nothing opens a running task | ✓ |
| Waiting for you is a card | ✓ | ✓ |

**Path today:** Mac, 0–1 clicks to read; no further. iPhone, 1–2 taps.

### 8. Look back

| Detail | Mac | iPhone |
|---|---|---|
| Says what you decided | ◐ `Chose "X"` for decisions; most cards just "Done" | ◐ same |
| By day, project chip | ◐ decisions have no project | ◐ same |
| Opens as it was, and what came after | ◐ as it was, plus the raw log; nothing after (a merge) | ◐ same |
| Search | ✗ and the Mac loads only the last 100 | ✗ |

**Path today:** 1–2 clicks, then scrolling and memory.

### 9. On the phone

| Detail | iPhone |
|---|---|
| The notification says the concern | ◐ starts with ids ("d12:", "t5 blocked:"); batched ones open nothing in particular |
| The card's screen is the Mac's card | ◐ different order (Decide section) |
| Touch and hold for right click | ✓ |
| The prompt on screen | ◐ home tabs only |

**Path today:** from a notification, 2 taps plus unlocking; no deciding from the lock screen; the
Dynamic Island opens the last tab (no link to the card).

### 10. Nothing needs me

| Detail | Mac | iPhone |
|---|---|---|
| Pico, content, nothing else | ✓ (the "done" pose shows whenever anything's done, not only recently) | ✓ same |
| Says when a source is down | ◐ only the daemon itself | ◐ only the Mac being unreachable |
| Running work visible, quietly | ✓ | ✓ |
