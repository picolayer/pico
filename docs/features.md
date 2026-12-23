# Features

What Pico Legacy did, and where each part of it is in this Pico. Legacy's own list, a row for every
feature on its Mac and iPhone apps, is `docs/features.md` on the branch `legacy`; this one groups
those rows into the slices they're built in. From slice 2 on they're built side by side; how things
that weren't clear were settled is in [stories.md](stories.md).

**Keep it current.** A change that adds or changes a feature updates its row here, in the same commit.

| Mark | Means |
|---|---|
| ✓ | built |
| ◐ | built in part (the note says what's missing) |
| — | not built yet |
| no | left out on purpose (the note says why) |

The iPhone app is a slice of its own, the last: nothing here is on the iPhone yet.

## Built before parity: the inbox

| Legacy feature | Here | Notes |
|---|---|---|
| The hotkey, the panel, the island, the menu bar and Dock icons, the app menu | ✓ | And a window. |
| Cards: closed and open, options, the suggestion and why, facts, unread, priority marks | ✓ | What a card shows is arranged in Settings. |
| Answers held, and taken back (⌘Z) | ✓ | For as long as you choose: Settings → Inbox, Time to undo. |
| Later | ✓ | Snooze: any time, options of your own. |
| Find; filters; ordering and grouping; unread only and first | ◐ | Not yet by who it's from, who's involved, or project. |
| People, projects, contexts, PRs and issues on cards, each with its popup; a PR's issues | ◐ | Drawn from what the hub is told; nothing looks them up yet (slices 6 and 8). |
| The prompt: more than a line, files, screenshots, recordings, dictation, `@` people and files, links, long pastes | ◐ | Not yet: `@` projects, `#` channels, `#123`, a draft kept across restarts, `/` commands. |
| It's an attack | ◐ | Reported and counted; what follows from it is slice 6. |
| Themes, fonts, contrast, colour blindness, motion, languages, permissions | ✓ | |
| Developer mode: ids, telemetry, feedback on a card | ✓ | |
| Updates | ✓ | From the first release. |

## 1. Say it, and Pico does it

| Legacy feature | Here | Notes |
|---|---|---|
| Tell Pico something: it answers, starts work, says more to work there is, or stops it | ✓ | The lead: one step for each thing said, remembering nothing between them but the log. |
| What you asked, with what came of it under it: the reply, each piece of work and its state | ✓ | |
| Stop work | ✓ | ■ on it, or ⌘. on what you said. |
| Couldn't be dealt with (no agent installed, one that failed): why, and Try again | ✓ | Out of usage or signed out, it waits instead: see 5. |
| Work in a repo runs in a worktree of its own, on its own branch, from the default branch as it is at origin | ✓ | Your checkout is never changed. |
| Questions from work: context, options with what each does, pros, cons, whether it can be undone | ✓ | The answer starts a new run, with what the last one handed over. |
| Permission: the command in full, signs of harm, allow once or its kind for the task | ✓ | |
| Finished work: what it did, proof or that there's none, checks, findings, next steps one click each | ✓ | |
| Work that dies is tried again, then says why; a restart loses nothing | ✓ | |
| The latest line of what work is doing; its steps | — | Slice 4. |

## 2. Finishing work

| Legacy feature | Here | Notes |
|---|---|---|
| How finished work lands, per project: a pull request, or Merge into main on its card | — | |
| Commits ahead of main, files not committed, main moved on | — | Written for the next run already; not on the card. |
| Carrying on a finished change in its worktree | ✓ | A task keeps its worktree from run to run. |
| A project's setup: files to copy, a script that readies a worktree | — | |
| Work in your own checkout, one at a time | — | |
| Worktrees listed and removed; finished ones tidied; old branches on a card | — | |

## 3. Deciding faster

| Legacy feature | Here | Notes |
|---|---|---|
| Ask about a card before deciding; answer in your own words | — | |
| What a step will do; several steps at once | ◐ | What it leads to shows under it; one at a time. |
| Not needed, and why | — | |
| Always allow for a project; what work may do by itself (the shield) | — | |
| A card that answers you opens by itself; the next one opens after you act | — | |
| How long answers are held, by kind; what you send from the prompt held too | ◐ | One time for every kind. |
| Quick answers, in seconds | — | Asked now, the lead answers from what it knows. |

## 4. Seeing the work

| Legacy feature | Here | Notes |
|---|---|---|
| Tasks: working, waiting, blocked, done; a task's page with its steps, live | ◐ | Under what you said only. |
| History by day, found by any word; one in full, as it was | — | |
| What comes back later | ◐ | Show snoozed, in the inbox. |
| Threads: everything about one thing together; earlier in this thread, on a card | — | |
| Chat | no | model.md: no chat. A quick question goes on its card. |
| Reading what work made: markdown, tables, a window of its own, your editor | — | Paragraphs are plain text now. |

## 5. Agents and usage

| Legacy feature | Here | Notes |
|---|---|---|
| Codex beside Claude Code | ✓ | The same for both: worktrees, permissions, reports, usage, stopping. Pico's lead, on Codex, uses none of your MCP servers' tools that ask first. |
| Which agent, model and effort for the lead and for work; an agent kept to some projects | ✓ | Settings → Agents. Nothing chosen: its own default, and what that is now. |
| What's left of each account, by the gear (used or left); each limit and when it resets | ✓ | The tightest limit of the account the next work goes to. No agent is run to read it; Claude Code says it only as it works. |
| Work waits for usage and resumes by itself; or with Resume | ✓ | One line under the inbox, not a card for each; its list says what waits. |
| Another agent takes over when one is out | ✓ | Off until you say so. |
| Usage kept for critical work (P0, or P0 and P1), with Run Now on what waits | ✓ | |
| Where usage went, by project, task and card: tokens, cost, agents' time, yours, how long work waited for you | ✓ | Over 24 hours, 7 and 30 days, from this build on. Codex gives no cost. |
| Sign in again where it expired | ✓ | The agent's own sign-in, in your browser. Tried only against stand-ins so far. |
| Usage kept for the projects and contexts you name, not only by priority | — | |
| Where it went by PR or issue; what had no project, by where it came from; why a task cost what it did; what of an account Pico used | — | |
| More than one account for an agent | — | One each. |

## 6. Slack

| Legacy feature | Here | Notes |
|---|---|---|
| Connect; what comes to Pico (mentions, DMs, whole channels, groups) | — | |
| Messages sorted into cards, work or nothing | — | |
| Replies drafted in your voice, changed, sent, taken back; ✅ instead | — | |
| Quarantine; senders always treated as adversarial | — | |
| A source out of reach says so over the inbox | — | |

## 7. Notifications

| Legacy feature | Here | Notes |
|---|---|---|
| macOS notifications, or the island's peek; what counts as needing you | — | |
| Pico's pose in the menu bar and the island; how many need you | — | |

## 8. What Pico knows

| Legacy feature | Here | Notes |
|---|---|---|
| People: who they are, learned and edited | ◐ | Shown; not learned or edited. |
| Projects: a colour and icon, renamed, what each is part of; contexts | — | Found in your code folders for work. |
| PRs and issues looked up and kept current | — | |
| What Pico learned, yours and your team's; how you write | — | |
| Scheduled and recurring work; time zone | — | |

## 9. The iPhone

| Legacy feature | Here | Notes |
|---|---|---|
| Link a phone; the inbox, cards, tasks, history, settings on it | — | |
| Notifications you can act on; the Live Activity; widgets | — | |
| Pico Camera, shortcuts, the Action button | — | |
