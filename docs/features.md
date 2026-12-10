# Features

Every feature you can use, and where it's built: the daemon's API (what the apps call), the Mac app (its
panel, and the island, which shows the same panel), and the iPhone app. The CLI (`pico`) is listed by
route at the end.

**Keep it current.** A change that adds or changes a feature updates its row here, in the same commit. A
feature built on one side and not the other says so, and why. A new daemon route gets a row under
[Routes](#routes): `ui/src/lib/features.test.ts` fails until it has one (and when a route the Mac or
the iPhone calls isn't in the router any more).

| Mark | Means |
|---|---|
| ✓ | built |
| ◐ | built in part (the note says what's missing) |
| — | not built yet |
| n/a | doesn't apply there (the note says why) |

## The prompt

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Tell Pico something, or ask it | `POST /v1/messages` | ✓ | ✓ | Return sends on both. Asked for work already going (the same work in the same repo), Pico says it's on it instead of starting it again. |
| A placeholder for the time of day | | ✓ | ✓ | |
| The draft is kept across restarts | | ✓ | ✓ | A sent draft never comes back. |
| The draft follows between windows | | ✓ | n/a | The panel and the island share it; the phone has one window. |
| Reply to a card or decision from the prompt ("↳ title", ✕ to stop) | `POST /v1/messages` | ✓ | ✓ | Goes as `Re c5 "title": …`; a card goes, unless Pico keeps it. |
| Suggestions while typing: `@` people, `#` channels, projects, files | `GET /v1/suggest` | ✓ | ✓ | Taken as the Mac sends them: `Sam Lee (@sam on Slack)`. |
| `#123`: PRs and issues on the cards | | ✓ | ✓ | Found on the device, without asking the Mac. |
| Links as chips while typing (named, with the page's title) | `GET /v1/preview` | ✓ | ✓ | iPhone: over the prompt, once you've typed on past a link. Sent as typed, on both. |
| Attach files | `POST /v1/attachments` | ✓ | ✓ | Mac: + menu, paste, drop. iPhone: Photos, Take Photo, Files; Pico Camera (photos and videos). 100 MB each. |
| Paste a picture to attach it | `POST /v1/attachments` | ✓ | ✓ | iPhone: + → Paste, when you've copied one (a text field there can't take a picture). A screenshot stays a PNG. |
| Paste long text as a file | `POST /v1/attachments` | ✓ | ✓ | More than 20 lines or 2,000 characters goes along as `pasted-….txt` ("Pasted text, 84 lines"), and the lead reads it there. A shorter paste is just text. |
| Drop files from Finder, paste Finder's files as paths | | ✓ | n/a | The Mac's files. |
| Screenshot, screen recording | `POST /v1/attachments` | ✓ | n/a | iPhone screenshots go through Photos. |
| Dictate | | ✓ | n/a | Mac: ⌥Space or the + menu. iPhone: the keyboard's microphone. |
| What work may do without asking (the shield: ask, accept edits, approve for me, full access) | `GET`/`PUT /v1/settings` | ✓ | ✓ | Also in iPhone Settings. |
| Keyboard shortcuts (Tab, ↑↓, ⌘1–9, ⌘⌫, ⌘G, ⌘., Esc) | | ✓ | n/a | ↵ with nothing typed takes an open decision's suggestion; ⌘↵ with nothing typed sends an open card's drafted reply. |

## What you asked, and Chat

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| What you just asked, over the prompt, with what Pico is doing | `GET /v1/events` | ✓ | ✓ | |
| Quick answers ("Looking it up…") | `GET /v1/events` (`answering`) | ✓ | ✓ | |
| Queued behind usage, working (N tasks), waiting on you | | ✓ | ✓ | |
| The tasks and cards a request started, as chips | | ✓ | ✓ | |
| Files sent with it | | ✓ | ✓ | |
| A card that answers your message opens by itself | | ✓ | ✓ | Mac: it comes up selected. iPhone: it opens when you're on the home screen, not typing; otherwise it's the request's chip. |
| Chat: everything said, both ways | `GET /v1/events`, `GET /v1/messages` | ✓ | ✓ | Including what you said from elsewhere (`reply_to`). |
| Stop all work | `POST /v1/stop` | ✓ | ✓ | Mac: ⌘. ; iPhone: Tasks → Stop All. |

## Cards

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| The inbox: most urgent first (decisions first in each level), or newest or oldest; grouped by priority, project or type, or not | | ✓ | ✓ | The same order on both. Display options over the inbox (Mac: also ⌘G). Kept per device. |
| Inbox filters: unread only, type, from, involved, project, priority | ✓ | ✓ | ✓ | Mac: a menu with "Add filter…", each choice a checkbox (several at once); iPhone: the system's menus, with checkmarks. Each filtered field is a chip with ×. Involved: who sent it, who else is in its group DM and who it mentions (the daemon asks Slack: `source.people`), or whom the card names. |
| People as pills on cards (who sent it, who's in its conversation, whom it names): hover (iPhone: touch and hold) for position, Slack and GitHub; a click (tap) opens all Pico knows, to edit | ✓ | ✓ | ✓ | `GET /v1/people`, `PUT /v1/people/{id}`; Slack's directory read every 6 hours (`people::seen`); the lead keeps what it learns with `remember_person` (what someone may do only from your words) and sees it as PEOPLE. |
| With unread first, the card you open keeps its place until it closes (or another opens) | | ✓ | ✓ | Opening it makes it read; it moves to the read ones once you're done with it, not under your cursor. |
| Phone numbers in what people wrote: a link that calls, with a way to copy | | ✓ | ✓ | Slack's `<tel:…>` links and numbers written with their country code (`+44 7700 900123`). Mac: click calls (FaceTime / iPhone), the button beside copies; iPhone: tap asks Call or Copy. |
| Feedback on a card, without putting it away (developer mode) | ✓ | ✓ | ✓ | `POST /v1/feedback` keeps what you said with the card as it was; `GET /v1/feedback`, `PUT /v1/feedback/{id}` (dealt with, or open again). Mac: Feedback on the open card, the list in Settings → Developer; iPhone: More → Feedback…, Settings → Feedback on Cards. Not yet told to the lead (dismissing with a reason is). |
| A PR's linked issues beside it | ✓ | ✓ | ✓ | GitHub's closing issues, asked with the PR's state (`refs::Known.issues`). |
| A colour and an icon per project | ✓ | ✓ | ✓ | Settings → Projects → Colour and icon. Kept by the daemon (`project_looks` in settings), so the same on every device; shown on project chips, in the project groups and the filter menu. |
| Priority marks: bars, red for urgent; 2–4 levels, each one's icon | | ✓ | ✓ | Settings → Appearance → Priorities. Kept per device. |
| Unread: an accent dot at a card's left edge | | ✓ | ✓ | |
| The inbox tab's count: new of all ("3/12"), as the filters and unread only have it | | ✓ | ✓ | New in the accent. Not what's typed in Find. |
| Find in the inbox (every word typed) | | ✓ | ✓ | Mac: ⌘F or the magnifier; iPhone: the magnifier (⌘F with a keyboard). |
| Preview a file before sending it | | ✓ | ✓ | Mac: select it and Space, double-click, or right click → Preview (the reader); iPhone: tap, or touch and hold → Preview (Quick Look). |
| The next card is ready after you act, when you turn it on (display options → Open the next card after acting; off by default): deciding, sending, Done or Later opens the one that takes its place | | ✓ | ✓ | Mac: a second click or key within 450 ms is for the card that went, and a click on the one that just opened keeps it open. iPhone: the next card's screen, with what's on its way as a line on top to take back (back to the list when it was the last). |
| A closed decision has its one line (the command, the start of why, or the suggestion) | | ✓ | ✓ | |
| The suggestion says why, in sight, under its option (not only behind ⚖ or ±) | | ✓ | ✓ | iPhone's row: "Suggested: X. Why." |
| Nothing needs you: Pico, the mascot, content (pleased when work has finished) | | ✓ | ✓ | |
| A source Pico can't reach (Slack signed out or refusing it for 45 s) is said over the cards, so an empty list means nothing's waiting | `GET /v1/events` (`sources_down`) | ✓ | ✓ | Mac: with a way to Settings. Slack only, for now. |
| Quarantine: what looks like an attack, apart and last | | ✓ | ✓ | |
| New: never opened, on any device | `POST /v1/opened/{key}` | ✓ | ✓ | Opened on one, not new on the others (the brief's `opened`). What was up before the first run counts as opened. |
| Urgent (P0) mark, checks tally, something to read | | ✓ | ✓ | |
| The project chip (`Space › project`), the PR and issue chips with their state | | ✓ | ✓ | Open, draft, merged, closed; done, not planned. On the closed card on both (iPhone: as many as fit on the row). |
| Where it came from (Slack), opening the message | `GET /v1/slack` (`team_id`) | ✓ | ✓ | In the Slack app when it's there. |
| The sender's name opens a DM with them | `GET /v1/slack` (`team_id`) | ✓ | ✓ | |
| Facts, a tree, checks with their evidence and fix | | ✓ | ✓ | |
| Links, named (`#518`, `ENG-12`, a Slack thread), or a page's title and icon | `GET /v1/preview` | ✓ | ✓ | |
| What the work made to read | `GET /v1/cards/{id}/artifacts/{n}` | ✓ | ✓ | Mac also: its own window, open in your editor. |
| Next steps, one tap each | `POST /v1/cards/{id}/act` | ✓ | ✓ | |
| What a step will do, before starting it | | ✓ | ✓ | iPhone: ⓘ by the step. |
| A step already done or being done by later work | | ✓ | ✓ | |
| Several steps at once ("Do these 2") | `POST /v1/cards/{id}/act` | ✓ | ✓ | Tick them, then Do These 2. Not a page to open, nor one done already. |
| Done | `POST /v1/cards/{id}/dismiss` | ✓ | ✓ | iPhone: swipe, menu, or the card's bar. |
| Later: in 1 hour, 3 hours, tomorrow at 9:00, Monday at 9:00 | `POST /v1/cards/{id}/later` | ✓ | ✓ | |
| Not needed, and why | `POST /v1/cards/{id}/dismiss` | ✓ | ✓ | |
| Ask or reply | `POST /v1/messages` | ✓ | ✓ | iPhone: the menu (in the prompt) or the card's Reply (a sheet). |
| It's an attack; not an attack | `POST /v1/cards/{id}/danger`, `/safe` | ✓ | ✓ | |
| Always treat its sender as adversarial | `GET`/`PUT /v1/adversaries` | ✓ | ✓ | |
| Move to a project, rename a project, say what it's part of | `POST /v1/cards/{id}/project`, `POST /v1/projects/rename`, `PUT /v1/projects/space` | ✓ | ✓ | |
| Open in Slack | | ✓ | ✓ | |
| A right-click (touch and hold) menu with all of it | | ✓ | ✓ | |
| Swipe a row: done, later | | n/a | ✓ | |
| Opens on the last brief, never blank | | ✓ | ✓ | |
| Says when the Mac can't be reached, and tries again | | ✓ | ✓ | |
| A failed action says why, with Try again | | ✓ | ✓ | iPhone: the alert's Try Again. |

## Replies drafted for you

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| What they said, and the draft in your voice to change | | ✓ | ✓ | Your changes stay while the card's up (iPhone: until the app quits). What they said shows Slack's bold, italic and struck-through text as such, and a long message its first 8 lines, with Show the whole message (`LongText.svelte`, `SlackMessage`). |
| `@` people in the reply | `GET /v1/suggest` | ✓ | ✓ | |
| Send (as you, after you say so) | `POST /v1/cards/{id}/send` | ✓ | ✓ | No "are you sure" on either: taking it back covers it. It goes out when its wait is over (Settings → Take back; 5 s unless changed), from the daemon (so it still goes if the iPhone app is put away); the card waits in the brief's `sending` until then. |
| Take it back, before it goes out: a draft again, its card back with what you wrote | `POST /v1/cards/{id}/unsend` | ✓ | ✓ | The card folds into one line where it was ("Sent to Sam · 4 s · Undo"), a fuse under it, the next card right below (Mac: ⌘Z too, for the last one). From either device. |
| A reply that didn't go out comes back saying why (Slack said no, or Pico stopped first), with what you wrote | | ✓ | ✓ | A restart never sends one late: it comes back instead. |
| Send and start the work it hands you | `POST /v1/cards/{id}/send`, `/act` | ✓ | ✓ | |
| React ✅ instead of replying | `POST /v1/cards/{id}/react` | ✓ | ✓ | Only an answer to someone's message. |

## Decisions

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Why, each option with what it does, the suggested one first | | ✓ | ✓ | |
| Pros and cons, and whether it can be undone; pick from there | | ✓ | ✓ | |
| Choose | `POST /v1/decisions/{id}/answer` | ✓ | ✓ | One-way choices ask first. |
| Ask about it first, and the answers | `POST /v1/decisions/{id}/ask` | ✓ | ✓ | |
| Answer in your words (a question asks instead) | `POST /v1/decisions/{id}/answer`, `/ask` | ✓ | ✓ | |
| Take an answer back before it counts: the decision folds into one line where it was ("Chose “Retry it” · 4 s · Undo"), a fuse under it; taken back, it's open again | `POST /v1/decisions/{id}/unanswer` | ✓ | ✓ | Held in the daemon (`decisions.held`, the brief's `held`), so it counts even if the app is put away; a restart never counts one late. Mac: ⌘Z takes back the last. Asking about it waits until it's taken back. |
| What waits to be taken back, and how long: off, 3, 5, 10 or 30 s; Slack replies, letting work use a tool, questions from work, Pico's questions, work gone quiet, what you tell Pico | `GET`/`PUT /v1/settings` (`hold`) | ✓ | ✓ | Settings → Contexts → Take back on both. 5 s for everything unless changed (what you tell Pico joins "everything" once, for settings kept before it could wait). |
| Take back what you sent from the prompt: a chip at the start of the prompt counts down ("Sent · 4 s"); a click (tap) or ⌘Z puts it back in the prompt with its files | | ✓ | ✓ | Held by the app, not the daemon: it goes when the seconds are up, or at once when you send the next. |
| A permission request's command, in one line | | ✓ | ✓ | |
| Later | `POST /v1/decisions/{id}/later` | ✓ | ✓ | |
| Move to a project | `POST /v1/decisions/{id}/project` | ✓ | ✓ | |
| A long question as a headline and points | | ✓ | ✓ | Its first sentence; then a numbered point a line. |

## Tasks

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Working, blocked, done, with a mark for each state | `GET /v1/events` | ✓ | ✓ | Each state its own mark, a request's chips too: only work going on moves; paused or queued, waiting on you, blocked, failed and stopped each look different. |
| Where a task works and for how long: the repo, its branch, and at work "for 25m" (else when it last did something) | `GET /v1/events` (`started_at`, `branch`) | ✓ | ✓ | |
| The latest line, the blocker, the proof (or that there's none) | | ✓ | ✓ | |
| `t24` in what Pico says opens the task | | ✓ | ✓ | |
| What you asked stays over the prompt while the work it started is at it (or waits on you), then settles into Chat | | ✓ | ✓ | |
| Open a task, at work or after: where it is, what it says now, its blocker or proof, its thread, and its steps so far (refreshed while it works) | `GET /v1/tasks/{id}/steps` | ✓ | ✓ | Mac: a click on a task row or a request's task chip opens it in the reader. iPhone: the task's page. |
| A task chip's popover, with the thread of related tasks | | ✓ | ✓ | iPhone: a sheet over what you're reading (`t24`, a request's chip), Open for all of it; the task's page lists its thread too. |
| Work in a git repo runs in a worktree of its own (`~/.pico/worktrees/<repo>/<task>`), on its own branch (`pico/t84-…`) from the default branch or one the lead names; your checkout when the lead says the work needs it (`checkout: yours`) | — (the lead) | n/a | n/a | Made as the worker starts, off the lead's loop, shown as the worker's first step (Setup). A follow-up from a finished task's card carries on in its worktree. Workers are told where they are (`$PICO_WORKTREE`, `$PICO_BRANCH`, `$PICO_REPO`). |
| A worker in a worktree may not change your checkout: edits to it and commands that name it are refused, whatever access work has | — (the lead) | n/a | n/a | Also Claude Code deny rules (`Edit(//<repo>/**)`); Codex's sandbox keeps it to the worktree. Logged as `outside_worktree`. |
| How finished work lands, per project: a pull request the worker opens (automatic for a GitHub repo), Merge into main on its card (rebased by Pico, main fast-forwarded, never over your uncommitted changes; and pushed, if you choose), or the branch kept | `POST /v1/cards/{id}/act` | ✓ | ✓ | Settings → Projects → When work is done. A conflict goes back to the worker to resolve (or the card says where, without its session). Merged, the worktree and branch go and the card is done. |
| A task's card shows its branch: commits ahead of main, files not committed, main moved on | `GET /v1/events` | ✓ | ✓ | Facts, from git, when the card goes up. |
| Work in your checkout goes one at a time in each repo; the next waits for it | — (the lead) | n/a | n/a | Waits on its own, not for usage; starts within a minute of the other finishing. |
| New work starts from origin's default branch when yours is behind (fetched first, 5 s at most, never asking for a password) | — (the lead) | n/a | n/a | |
| The lead carries on a finished task's change in its worktree (`continue_in`) | — (the lead) | n/a | n/a | For work still going, it messages the worker instead. |
| Old branches of Pico's (30 days, never landed) come up on one card, to delete together | `POST /v1/cards/{id}/act` | ✓ | ✓ | P3. Shown again only when the list changes. A worktree with work not committed stays. |
| Finished work's worktrees are tidied: within the hour once nothing is left in them (nothing committed beyond the base: the branch goes too), or after 7 days (the branch stays); never one with work not committed | — (the lead) | n/a | n/a | |

## History and Later

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| What you handled, by day, with how | `GET /v1/history` | ✓ | ✓ | The last 500. Decisions carry their project (named for them, or their task's repo). |
| Find in history: every word in a title, project or what became of it | | ✓ | ✓ | On the device, over what's loaded. |
| One of them in full: the card or decision as it went, and what the work did | `GET /v1/history/{key}` | ✓ | ✓ | |
| What comes back later: bring it back now, or call off scheduled work | `POST /v1/later/{key}/cancel` | ✓ | ✓ | |

## Threads

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Threads: everything about one thing together, in the order it happened: what started it (you, a Slack message, something Pico was due to do), the work, what Pico said, the cards and decisions and what became of them | `GET /v1/threads`, `GET /v1/threads/{key}` | ✓ | ✓ | Linked from what's stored, never by the model: a task and its situation, a message and what it started, a card and the work started from it, a Slack thread (a DM: its messages with no half-hour gap). Any item's key finds its thread. |
| Earlier in this thread, on an open card or decision: the last few before it, all of them, or the whole thread | `GET /v1/threads/{key}` | ✓ | ✓ | In either layout. Pico's own "On it." left out. |
| Layout: Tabs (Inbox, Tasks, History, Chat), or Now and Threads | | ✓ | ✓ | Settings → Appearance, per device; Tabs by default. Now is the inbox with a line for the work going on (it opens Threads on Working). Threads filter: all, needs you, working, done, from me, from others; and find. |

## Usage

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| How much is left, by the gear | `GET /v1/agents/usage` | ✓ | ✓ | iPhone: a ring around the gear (touch and hold it for Usage). |
| Each account's plan windows, and what Pico used of it | `GET /v1/agents/usage` | ✓ | ✓ | |
| Out of usage: when it's back, and what waits | `GET /v1/events` (`usage`) | ✓ | ✓ | |
| What waited for usage resumes on its own when it's back (on), or waits for you to resume it from its card (off) | `GET`/`PUT /v1/settings` (`auto_resume`) | ✓ | ✓ | Settings → Agents on both. Off, new work on the agent goes as usual; the card says it has usage again and offers Resume. |
| Reserved usage: the last 10–50% of each agent's plan windows kept for critical work (P0, or P0 and P1; projects and contexts you name); other work goes to an agent with more or waits for the reset, on a card with Run now | `GET`/`PUT /v1/settings` (`reserve`) | ✓ | ✓ | Settings → Agents on both. The lead gives each worker its context; tasks keep it. |
| An agent kept to some projects takes only their work; the rest starts on another agent | `GET`/`PUT /v1/settings` (`agent_projects`) | ✓ | ✓ | Settings → Agents on both: per agent, a list of projects (none: any). |
| What the lead and its workers run on: harness, model and effort (low to max); unset, `pico.toml` | `GET`/`PUT /v1/settings` (`models`) | ✓ | ✓ | Settings → Agents on both. The workers' model goes to agents of the same kind; the effort to all. The lead is rebuilt on change. Each default says what it is now (`models_in_use`). |
| All used: how long until it resets, in place of 100% | `GET /v1/agents/usage` | ✓ | ✓ | Beside the gear (Mac) or by Usage in Settings (iPhone), and on each full window in Settings → Usage. With every account out, when the first is back. |
| Beside the gear: % used (the default) or % left, chosen in Settings → Usage | | ✓ | ✓ | The iPhone's is a ring around the gear: it fills with what's used, or what's left. |
| Where it went: tokens, cost, the agents' time, yours and how long work waited on you, per project, PR or issue, task and card, over 24 hours, 7 or 30 days | `GET /v1/spend` | ✓ | ✓ | Settings → Usage → Where it went. CLI: `pico spend`. Projects and tasks add up to the whole; a card or a PR counts all the work behind it. |
| What had no project: work in a whole code folder (`~/Developer`), by folder, and steps that started no work, by what started them (a Slack channel, your messages, scheduled checks, quick answers…), with how many steps and how big each was | `GET /v1/spend` (`unowned`) | ✓ | ✓ | Settings → Usage → Where it went → Projects. Projects you merged count as one (`monism` → `pico`). |
| Why a task cost what it did: subagents started, how widely it searched (files and the web), files read again, the same commands run again, failed tool calls, how often it was sent back | `GET /v1/spend` (`why`) | ✓ | ✓ | From its workers' tool calls in the log. Settings → Usage → Where it went → Tasks; `pico spend`. |
| What a System-1 model (a fast classifier, like Jev) could have done: the tokens of lead steps that only picked or sorted | `GET /v1/spend` | ✓ | ✓ | Nothing to do, dismiss, merge, recommend, close a decision, flag a risk, move or set a space, camera mode, cancel something scheduled. Anything written (a reply, a card, a worker's instructions) isn't. |
| Your time: a card open while the app is in front of you (at most 10 minutes a look), and the time between keystrokes writing a message, an answer, a question or a reply | `POST /v1/attention` | ✓ | ✓ | A pause of more than 30 seconds isn't writing. The iPhone counts a card while its detail is open. |

## Settings

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Pico's version on the Mac | `GET /v1/health` | ✓ | ✓ | |
| Check for Updates | | ◐ | n/a | Not set up yet (picolayer/pico#40). The iPhone updates from TestFlight or the App Store. |
| Theme (system, light, dark) | | ✓ | ✓ | Kept on each device. |
| Accent | | ✓ | ✓ | Kept on each device. |
| App icon: fourteen styles (soft 3D, Pico's own; classic, 3D, bevel, pixel, white 3D, neon tube, metal, halftone, CRT, eclipse, blueprint, blueprint 3D, and Pico the mascot in pixels), in the accent or a colour of their own (gradients for some) | | ✓ | ✓ | The Dock's, drawn while Pico runs (`ui/src/lib/icons/art.ts`); the home screen's, from icon sets drawn by `ui/scripts/app-icons.ts`. A developer build's own is the blueprint 3D (the iPhone's Debug builds). |
| What needs you, as counted at a glance (the island, the menu bar, the Dock, the Live Activity, the Cards tab's badge): decisions and cards, not work finished (good news waits on nothing) | | ✓ | ✓ | The same rule in the daemon's island (`island.rs`). Only what you haven't opened, on any device, lights up (the island's colour, Pico's pose, the Live Activity's colour); what you've seen still counts, quietly. |
| Pico in the menu bar: its pose shows what's going on (working, its ring spinning; needs you; blocked; done; asleep while the daemon is away), or a plain ring | | ✓ | n/a | The Mac's menu bar. The iPhone has Pico in the Dynamic Island instead. |
| Pico in the Mac's island: beside the notch, in its pose, while there's something to show (working, needs you, blocked, just done) | | ✓ | n/a | The island look has no menu bar icon; Pico sits on the island's left (`Island.svelte`), as in the iPhone's Dynamic Island. Off in Settings → Appearance. |
| Pico in the Dynamic Island: a Live Activity while work runs or something needs you, Pico's pose and a count (3 running, 2 need you, 1 blocked, ✓ 4 done); asleep, "Mac disconnected", when the Mac's Pico stops (it says so as it quits) or nothing has come from the Mac for 15 minutes (it slept or lost its network; the daemon refreshes it every 10), or while the app can't reach the Mac; on the Lock Screen too | `POST /v1/devices/{id}/island` | n/a | ✓ | The iPhone's. "Need you" is in the colour of what needs you most (red urgent, pink a decision, amber a card), as the Mac's island. While Pico is open it moves it itself; the rest of the time the daemon starts, moves and ends it by push (the push key, `pico push key`). Off in Settings → Appearance. |
| Look (panel or island), where the icon shows, how the island opens, ⌥Space dictates, open files in, Quit | | ✓ | n/a | The Mac's. |
| Slack: connected as whom, connect (manifest, tokens), disconnect | `GET /v1/slack`, `GET /v1/slack/manifest`, `POST /v1/slack/connect`, `POST /v1/slack/disconnect` | ✓ | ✓ | |
| How you write: learned from your messages, learn again | `GET`/`POST /v1/slack/style` | ✓ | ✓ | |
| What comes to Pico: whole channels, Slack groups | `PUT /v1/slack/channels`, `GET`/`PUT /v1/slack/groups` | ✓ | ✓ | |
| Who's treated as adversarial | `GET`/`PUT /v1/adversaries` | ✓ | ✓ | |
| Contexts (work, personal, …) | `GET`/`PUT /v1/contexts` | ✓ | ✓ | |
| Time zone the lead and workers tell and read times in (the Mac's, or one you choose) | `GET`/`PUT /v1/settings` (`time_zone`) | ✓ | ✓ | Settings → Contexts on both. The lead's NOW, schedules and usage resets are on it; workers get `TZ`. |
| What Pico learned, yours and your team's | `GET`/`PUT /v1/learned` | ✓ | ✓ | |
| A project's setup for its worktrees: worktrees on or off, files to copy from your checkout (`.env`), a script that readies each new one (`bun install`) | `GET`/`PUT /v1/settings` (`project_setups`) | ✓ | ✓ | Settings → Projects on both. The lead sets it too when you ask (`set_project_setup`). A failed script doesn't stop the work: the worker is told what went wrong. |
| The worktrees on disk: branch, commits ahead of its base, files not committed; remove one (twice with work not committed, which it loses); open it | `GET /v1/worktrees`, `POST /v1/worktrees/{id}/remove` | ✓ | ✓ | Settings → Projects. Open is the Mac's only (its folder, in your editor). Not while its work is going. |
| Developer mode: ids on everything | `GET`/`PUT /v1/settings` | ✓ | ✓ | The panel's own events: Mac only (`POST /v1/ui-events`). |
| The daemon, carried by the Mac app and run as its login item (status, restart, logs, `pico` command) | — (the app) | ✓ | — | Settings → Developer → Daemon. Mac only: the iPhone talks to the Mac's daemon. |
| Sign in again where it expired | `POST /v1/signin/renew` | ✓ | n/a | It opens the Mac's browser. |

## Phones and notifications

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Link a phone (a code to scan), see linked phones, unlink | `POST /v1/devices/link`, `GET /v1/devices`, `POST /v1/devices/{id}/unlink` | ✓ | ✓ | The Mac shows the code; the phone scans it (`POST /v1/link`) and can unlink itself. |
| Send a test notification | `POST /v1/devices/{id}/test` | ✓ | n/a | The Mac sends it, to the phone. |
| Notifications | `POST /v1/devices/{id}/push` | ✓ | ✓ | Mac: its own, or the island's peek. iPhone: while you're away from the Mac. They say the concern, with no ids ("Blocked: Fix CI", a decision's question, "Suggested: retry"). Several together ("3 things need you") open the first. |
| Act from the notification (lock screen) | | n/a | ✓ | Take the suggestion (a decision with one), ask, later, done, tell Pico. Face ID first. |

## Reading

| Feature | API | Mac | iPhone | Notes |
|---|---|---|---|---|
| Markdown: headings, lists (nested), quotes, code, rules, bold, links | | ✓ | ✓ | |
| Tables | | ✓ | ✓ | |
| Tables printed by `psql` or MySQL | | ✓ | ✓ | Numbers right-aligned. |
| A first heading that repeats the title is dropped | | ✓ | ✓ | |
| Bare links named for what they are | | ✓ | ✓ | |

## Only on one

| Feature | Where | Why |
|---|---|---|
| The island, the hotkey, the menu bar icon, the app menu, the Dock icon, the panel window | Mac | They're the Mac's. |
| Screen capture, dropping files, opening in your editor, reading in a window of its own | Mac | |
| Swipe actions, haptics, pull to refresh, the lock screen's buttons, `pico://ask` (the Action button) | iPhone | |
| Pico Camera: Pico's own camera (photos, and videos up to a minute) from the Camera Control, the Action button, a control in Control Center or on the Lock Screen, a shortcut, `pico://camera`, or the prompt's +, over whatever's open, even while the iPhone is locked (Face ID, then Pico opens with it; without it, it waits for the next open); what it takes lands in the prompt, back on the home screen, ready for a note | iPhone | The Mac has screen capture and the hotkey. `PicoCamera` (a locked camera capture extension; `CaptureView`, `CameraEngine`, shared with the app), `Model/Captures.swift`, `CameraSheet`. |
| Pico's shortcuts, there once it's installed (Shortcuts, Siri, Spotlight, the Action button): Open Pico, Ask Pico, Tell Pico (without opening it), What Needs Me (said back), Pico Camera; controls: Pico Camera, Ask Pico | iPhone | The Mac has the hotkey. `App/Shortcuts.swift`, `Shared/Intents.swift`. |
| Settings → Buttons and Shortcuts: how to put Pico on the Action button and the Camera Control, in Control Center and on the Lock Screen, and its shortcuts | iPhone | `ButtonsView`. |
| Pico Camera's modes: swipe between them (or slide on the Camera Control): Ask (in the prompt, for a note), Describe and Find similar (sent at once with their prompt), and your own, with a name, an icon and a prompt; Settings → Pico Camera, or ask Pico (`camera_mode`). Kept on the Mac. | iPhone | The Mac has no camera. `GET/PUT /v1/camera/modes`, `crates/core/src/camera.rs`, `Shared/CameraMode.swift`, `CameraModesView`. Stories and their tests: docs/camera.md. |

## Routes

Every route the daemon has, and who calls it. `ui/src/lib/features.test.ts` reads the router
(`crates/daemon/src/lib.rs`), the Mac's client (`ui/src/lib/api/client.ts`) and the iPhone's calls
(`phone/Pico`), and fails when one isn't here.

| Route | Mac | iPhone | CLI |
|---|---|---|---|
| `GET /v1/health` | ✓ | ✓ | |
| `POST /v1/link` | | ✓ | |
| `GET /v1/brief` | | ✓ | ✓ |
| `GET /v1/events` | ✓ | ✓ | |
| `POST /v1/messages` | ✓ | ✓ | ✓ |
| `GET /v1/messages` | | | ✓ |
| `GET /v1/decisions/{id}` | | | ✓ |
| `POST /v1/decisions/{id}/answer` | ✓ | ✓ | ✓ |
| `POST /v1/decisions/{id}/ask` | ✓ | ✓ | ✓ |
| `POST /v1/decisions/{id}/unanswer` | ✓ | ✓ | |
| `POST /v1/decisions/{id}/later` | ✓ | ✓ | |
| `POST /v1/decisions/{id}/project` | ✓ | ✓ | ✓ |
| `POST /v1/stop` | ✓ | ✓ | ✓ |
| `GET /v1/log` | | | ✓ |
| `GET /v1/usage` | | | ✓ |
| `GET /v1/agents/usage` | ✓ | ✓ | |
| `GET /v1/spend` | ✓ | ✓ | ✓ |
| `POST /v1/attention` | ✓ | ✓ | |
| `GET /v1/tasks/{id}/trace` | | | ✓ |
| `GET /v1/tasks/{id}/steps` | ✓ | | |
| `POST /v1/opened/{key}` | ✓ | ✓ | |
| `POST /v1/ui-events` | ✓ | | |
| `POST /v1/cards/{id}/dismiss` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/later` | ✓ | ✓ | ✓ |
| `POST /v1/later/{key}/cancel` | ✓ | ✓ | ✓ |
| `GET /v1/history` | ✓ | ✓ | ✓ |
| `GET /v1/history/{key}` | ✓ | ✓ | ✓ |
| `GET /v1/threads` | ✓ | ✓ | |
| `GET /v1/threads/{key}` | ✓ | ✓ | |
| `POST /v1/cards/{id}/act` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/send` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/unsend` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/react` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/danger` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/safe` | ✓ | ✓ | ✓ |
| `GET /v1/adversaries` | ✓ | ✓ | ✓ |
| `PUT /v1/adversaries` | ✓ | ✓ | ✓ |
| `POST /v1/cards/{id}/project` | ✓ | ✓ | ✓ |
| `POST /v1/projects/rename` | ✓ | ✓ | ✓ |
| `PUT /v1/projects/space` | ✓ | ✓ | ✓ |
| `GET /v1/worktrees` | ✓ | ✓ | |
| `POST /v1/worktrees/{id}/remove` | ✓ | ✓ | |
| `GET /v1/cards/{id}/artifacts/{n}` | ✓ | ✓ | |
| `GET /v1/slack` | ✓ | ✓ | ✓ |
| `GET /v1/slack/manifest` | ✓ | ✓ | |
| `POST /v1/slack/connect` | ✓ | ✓ | |
| `POST /v1/slack/disconnect` | ✓ | ✓ | |
| `PUT /v1/slack/channels` | ✓ | ✓ | |
| `GET /v1/slack/groups` | ✓ | ✓ | ✓ |
| `PUT /v1/slack/groups` | ✓ | ✓ | ✓ |
| `GET /v1/slack/read` | | | ✓ |
| `GET /v1/slack/search` | | | ✓ |
| `GET /v1/slack/people` | | | ✓ |
| `POST /v1/slack/drafts` | | | ✓ |
| `GET /v1/slack/style` | ✓ | ✓ | ✓ |
| `POST /v1/slack/style` | ✓ | ✓ | ✓ |
| `POST /v1/signin/renew` | ✓ | | |
| `GET /v1/contexts` | ✓ | ✓ | |
| `PUT /v1/contexts` | ✓ | ✓ | |
| `GET /v1/learned` | ✓ | ✓ | ✓ |
| `PUT /v1/learned` | ✓ | ✓ | ✓ |
| `GET /v1/feedback` | ✓ | ✓ | ✓ |
| `POST /v1/feedback` | ✓ | ✓ | ✓ |
| `PUT /v1/feedback/{id}` | ✓ | ✓ | ✓ |
| `GET /v1/people` | ✓ | ✓ | |
| `PUT /v1/people/{id}` | ✓ | ✓ | |
| `GET /v1/camera/modes` | | ✓ | |
| `PUT /v1/camera/modes` | | ✓ | |
| `GET /v1/settings` | ✓ | ✓ | ✓ |
| `PUT /v1/settings` | ✓ | ✓ | ✓ |
| `POST /v1/attachments` | ✓ | ✓ | ✓ |
| `GET /v1/suggest` | ✓ | ✓ | ✓ |
| `GET /v1/preview` | ✓ | ✓ | |
| `GET /v1/devices` | ✓ | | ✓ |
| `POST /v1/devices/link` | ✓ | | |
| `POST /v1/devices/{id}/unlink` | ✓ | ✓ | |
| `POST /v1/devices/{id}/push` | | ✓ | |
| `POST /v1/devices/{id}/island` | | ✓ | |
| `POST /v1/devices/{id}/test` | ✓ | | ✓ |
