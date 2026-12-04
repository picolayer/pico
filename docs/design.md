# monism: design

**Spotlight for Agentic Development.** One agent you talk to (the **lead**). It hands work to worker agents, watches them and your other
sources, groups everything into **situations**, and shows you a short **brief** plus the
**decisions** it needs from you. It never makes you read transcripts.

## Problem

Agentic development environments show 10–100 agents side by side. You click through each one and
read long output to learn what's done, what's stuck and what needs you, so you become the
bottleneck.

## What you see

**Brief**, four sections, one line per item. You can ask "why?" on any item.

1. **Needs you**: decisions and replies waiting on you
2. **In progress**: one line per situation or task
3. **Done**: with proof (PR link, CI or tests green); "done" without proof is flagged
4. **Blocked**: what blocks it and who can fix it

**Decision card**: the question, 2–3 options, the lead's pick, and a one-tap answer. The answer
goes back to the right worker.

**The panel** (desktop): like Spotlight, a hotkey (⌥Space) brings up one window: a prompt to tell
monism what to do, the lead's replies, then the brief. Everything works from the keyboard: ↑↓ picks
a card, ⌘1–9 answers it, ↵ sends what you typed, esc puts the panel away. It looks like a
terminal (dark, solid, monospace), not like a glass Mac panel. The same page is served by the
daemon to any browser (`monism open`).

**Reply card** (Slack/email, later): who sent it, what they want, related context, a draft.
[Send] [Edit] [Skip]. Nothing is ever sent as you without approval.

## Principles

- **The lead hands off work; it doesn't do it.** It stays free to react.
- **The lead is stateless per step.** The loop is plain code: take the top queue item, build a
  fresh prompt (rules, index, this event, relevant detail, matching decisions), make one model
  call with tools, write results to the store. There is no long-running conversation to compact,
  the restart test passes by construction, and preemption is queue order.
- **Keep the model out of what code can do.** Acks are templates, "stop" is a kill switch,
  the brief is a query, worker reports are parsed and routed by code, answers are routed by code.
  The model interprets your messages, recommends options and writes summaries.
- **Status comes from systems, not memory.** Tasks, PRs and CI decide status. Memory holds what
  they can't: why things were decided, your preferences, context.
- **Incoming text is information, not orders.** Only you give orders. Every lead step knows where
  its trigger came from; a step triggered by a worker or another outside source gets a reduced
  tool set (it can't start workers or message them), enforced in code, not by the prompt.
- **"Done" needs proof.**
- **Notify on change, not per signal.** P0: push now. P1: soon, batched. P2/P3: brief only.

## Parts

### Workers

Coding agents run headless through the agent SDK (`crates/agents`). They never talk to you.
Every turn ends with a **report** in a fixed format, enforced by the agent itself where it can
(Claude Code: `--json-schema`, so the report arrives as `structured_output`):

```json
{"status": "done|blocked|needs_decision|in_progress",
 "summary": "one line", "blocker": "...", "question": "...",
 "options": ["..."], "recommendation": "...", "proof": "PR link / test output"}
```

A worker that needs a decision ends its turn; the lead resumes the same session with your answer.
Nothing sits blocked waiting. Permission prompts arrive as events (`can_use_tool` over
stream-json) and become decision cards unless an autonomy rule covers them. A worker that goes
silent produces a signal after a timeout.

### Signals and the queue

Every input becomes a **signal**: source, sender, kind, priority, task/situation links. Signals
are appended to the raw log first. Priority comes from **what the signal is about**, by fixed
rules (no model):

| P0 | prod down, security, you saying "stop" |
|----|----------------------------------------|
| P1 | a decision blocking a worker, a direct message from you, a silent or crashed worker |
| P2 | routine worker reports |
| P3 | housekeeping |

Waiting items age upward so nothing starves.

### Situations

The main object you see. Signals stay immutable underneath; grouping can change (merge/split).
Grouping by shared entities, time and a dependency map comes in a later step.

### Memory

- **Raw log**: append-only, every signal and every answer. Source of truth.
- **Index**: open situations, tasks and decisions, one line each. Rendered into every lead step.
- **Detail**: per-situation understanding, rewritten as information arrives.
- **Decision log**: every decision with its answer, reason and **scope** (once, task, situation,
  standing). Never compacted, looked up by question so the lead doesn't ask twice.

## Decisions made (2026-12-02)

| Area | Choice | Why |
|---|---|---|
| Daemon | Rust (tokio, axum), launchd on macOS | Always-on process supervising child processes |
| Store | [Turso](https://github.com/tursodatabase/turso); all SQL inside `crates/store` | Async Rust API, SQLite file format; pre-1.0, so the way back is rewriting one crate's internals |
| Workers | Our own Rust agent SDK | Claude over stream-json, Codex over `app-server`, the rest over ACP; same split Orca uses |
| Claude wire types | [`claude-codes`](https://github.com/meawoppl/rust-code-agent-sdks) | Typed stream-json, tested against each CLI release |
| Lead | Your Claude Code login: one headless `claude -p` per step, no tools/MCP/settings, actions as structured output; or the Messages API with a key | Uses your subscription like Orca and T3 Code, through the official CLI (never its token); steps stay stateless |
| Desktop | Tauri 2 + Svelte 5 (same app also served by the daemon) | Proven in Lenstica; renders Mermaid and rich content |
| UI toolkit | bits-ui (headless components), lucide icons, bun | Accessible primitives we style ourselves; bun installs only releases ≥10 days old |
| Live updates | `GET /v1/events` (server-sent events): the brief when it changes, each lead message | One stream per client; reconnects resume after the last message seen |
| UI types | Generated from the Rust protocol types (`ts-rs`) | The UI can't drift from the API |
| Observability | One event log for everything (tagged by task), `monism log` / `monism trace`, daemon log file, panel events | Debugging and improving monism means seeing what the lead, the workers and you did, in order |
| Phone | SwiftUI; push straight to APNs | Notification actions, lock screen, Live Activities |
| Phone transport | Tailscale or iroh: open | |

Rejected: TypeScript daemon (we want Rust), SwiftUI desktop (not cross-platform), GPUI (young
ecosystem: git-pinned Zed revisions and forks), NitroUI for the phone (React rendering native
views; announced 2026-12-01, too new, and lock-screen actions need Swift anyway; revisit if we want
Android), Rex as the substrate (workers need structured
protocols, not terminals; Rex/tty7 fit a later "take over" button).

## Layout

```
crates/protocol   shared types: signals, tasks, decisions, reports, brief, API
crates/store      all SQL + the Turso connection + the monism schema
crates/agents     the agent SDK: Backend/Session/Event, Claude backend, scripted backend
crates/core       the lead: intake, triage, queue, handlers, lead model, brief, notifier
crates/home       where monism keeps its files; how clients find the daemon and token
crates/daemon     HTTP API + live events, lead loop task, web UI, `monism` CLI
ui/               the Svelte panel (browser and desktop)
ui/src-tauri      the desktop app: hotkey, menu bar icon, borderless window
```

## Build order

1. Store + data model ✅
2. One worker type: Claude Code over stream-json ✅
3. Lead loop (stateless steps) + restart test ✅
4. Brief + decision cards: CLI ✅, web panel ✅, desktop app (hotkey, menu bar) ✅
5. Priority queue + triage + aging ✅, read-only status helper ✅ (`monism brief` never calls the model)
6. Monitoring input (BetterStack) + incident-worker handoff
7. Situation grouping + dependency map
8. Slack (in progress, below) + email inputs and reply drafts with approval
9. Notifications to the phone (APNs)
10. Work alongside Orca, T3 Code and Rex (below)
11. Memory from past agent sessions (below)
12. People: one identity across GitHub, Slack, email and Better Stack (below)
13. The prompt: chips, attachments and suggestions ✅; whole-prompt suggestions (below)
14. Onboarding: access, indexing, first cards (below)
15. Capture: thoughts, notes and notifications filed where they belong (below)
16. Plugins (below)
17. Short-lived work and task threads, with benchmarks (below)
18. Slack to-dos: saved items, reminders and notes to yourself become cards, checked off when done

## Slack

- **How it connects.** Through the user's own internal Slack app over Socket Mode: Slack pushes
  events the moment they happen, with no public URL. Replies go out with the user token only when
  the user taps Send.
- **Why not MCP** (decided 2026-12-03). Slack's MCP servers (the official `mcp.slack.com` and
  [korotovsky/slack-mcp-server](https://github.com/korotovsky/slack-mcp-server)) only offer
  tools that answer when called, with no push. The official one also needs a registered Slack app
  (Marketplace-listed or internal) with a client secret. MCP notifications (`resources/updated`,
  `subscriptions/listen` in spec 2026-07-28) carry only a resource address, and no Slack server
  offers them.
- **Maybe later.** Use Slack's official MCP server only to read context for reply drafts.

## Memory from past agent sessions

monism learns from every agent session there has been (its own workers, and every Claude Code,
Codex, Orca or T3 Code session on this machine), keeps what is actually true, and brings it up
when it helps. Everything stays on this machine.

- [ ] **Find and index the sessions.** Every Claude Code account folder (`~/.claude`,
  `~/.claude-*`, Orca's profiles) and Codex's (`~/.codex/sessions`), plus monism's own task
  traces. Per session: project, when, what was asked, files touched, commands run, PRs and
  issues, how it ended; and the text, searchable. Kept up to date as sessions grow. Secrets
  (tokens, keys) are redacted before anything is stored.
- [ ] **Search them.** The lead can search past sessions for a request or task (an earlier
  answer, a fix that worked, why something was decided) and hand what it finds to the work as
  context. Workers can search too (`monism recall "…"`), and so can a decision's chat. What came
  from a past session links to it.
- [ ] **A memory bank of verified facts.** Facts drawn from sessions ("Lines' CLA check runs on
  pull_request_target", "the DB runs at 16 vCPUs on purpose"), each with where it came from, the
  project it's about, and when it was last checked. A fact counts only once it's verified against
  the real thing (a file, a config, a command's output, GitHub); until then it's a candidate.
- [ ] **Keep it true.** A background check re-verifies facts on a schedule and when what they're
  about changes (new commits, a changed config), cheaply and read-only. A fact that's no longer
  true is retired; one the user stated or relies on becomes a card instead: "This used to be
  true: … Now: … Update it?"
- [ ] **Use it.** Each lead step and each new task gets the verified facts that bear on it, few
  and short. The user can see, correct or forget any fact.

Open: how much checking costs and how often; how big the index gets; which model extracts and
checks facts.

## People

The same person shows up as a GitHub username, a Slack member, an email address and a Better
Stack user. monism learns over time that these are one person, and shows them as one.

- [ ] **Learn who's who.** Link identities as they show up together (a Slack profile's email
  matching a git commit's, a GitHub profile's name matching Slack's, the user confirming a guess)
  into one person: their real name, avatar, and each account. Never guess anyone's gender: use
  their name, or they/them.
- [ ] **Show people, not usernames.** Wherever someone comes up (cards, decisions, answers,
  write-ups), show their real name as a small pill with their avatar (from Slack, else GitHub).
  Clicking it opens a little card: their accounts, what they own (PRs, issues, services), and
  ways to reach them (message on Slack, comment on GitHub).
- [ ] **Use it.** Handing a problem to its owner picks the right person and the right place to
  reach them; the lead knows who's who when it drafts a message.

## The prompt

What you type to monism, made fast to write.

- [x] **Links show short.** A link to a PR, issue, Linear or Jira ticket, Slack thread, Better
  Stack incident or AWS resource, pasted or typed, shows as a chip with its icon (`#21989`); what
  goes to monism keeps the whole link.
- [x] **Files come along.** Paste an image or a file, drop files anywhere on the panel, or pick
  them with the clip. Each uploads to the daemon at once (kept under monism's folder, 25 MB at
  most); the message lists their paths, and the lead passes them to the tasks that need them.
- [x] **Suggestions.** As you type: people (Slack's directory, by name or `@handle`, with their
  avatar), paths (`~/`, `/`, or relative to a project), projects, and the PRs and issues on your
  cards (`#43`). Tab takes the highlighted one; ↑↓ choose; Escape closes them. A person goes in as a
  chip and reaches the lead as "Name (@handle on Slack)".
- [ ] **Whole-prompt suggestions** (later). Offer the rest of the prompt as ghost text from what's
  typed so far, what's on the clipboard (a link, an error, a stack trace), what's on the cards, and
  what you usually ask; Tab takes it. A small fast model, and only when it's likely right: a wrong
  guess costs more than none.

## Contexts

Work, personal and other parts of life, kept apart so one never leaks into another.

- [x] **Described in your words** (Settings → Contexts): what belongs to each, and the tools and
  accounts it uses ("personal: Notion through the `ntn` CLI"; "work: Notion through the Notion
  MCP, Slack, the monorepo, the amplified AWS profile"). The lead and the chat see them, put each
  ask in one, keep to its tools, and ask when it's unclear.
- [ ] **Enforced** (later, for privacy): each task runs with only its context's tools (separate
  MCP configs and allowed commands per context), its own memory and session index, and cards
  carry their context so the panel can show one at a time. Nothing from one context goes into a
  prompt for another.

## Onboarding

The first run shows value in minutes: monism finds what you already have, asks for what it
can't reach, and opens on cards about your actual work, not an empty panel.

- [ ] **Find what's already there.** Claude Code accounts and sessions, `gh auth status`, MCP
  servers in `~/.claude.json` (Notion, Better Stack, Linear…), AWS profiles, code folders, Orca, T3
  Code and Rex. Each is shown as found, nothing asked.
- [ ] **Ask for the rest, one tap each.** A short list in the panel: connect Slack (the Settings
  flow), GitHub if `gh` isn't logged in, Calendar and Reminders (macOS asks), Notion, Linear, Jira.
  Each says what monism will read and what it will never do without asking. Skippable; it comes
  back as a card later, never as a nag.
- [ ] **Index.** In the background, with progress on screen: past agent sessions (the session
  index of step 11), open PRs you wrote or were asked to review, issues assigned to you, unanswered
  Slack DMs and mentions, open incidents, your Notion tasks, today's calendar.
- [ ] **First cards.** As they're found, never acted on: "You left the auth refactor half-done in
  lenstica 2 days ago: resume?", "PR #518 waits on your review since Monday", "CI fails on your
  PR #43", "Anna asked you something yesterday". Then the usual flow takes over.
- [ ] **Re-runnable.** Settings → "Look again" reruns the finding and indexing (a new tool
  installed, a new account).

## Capture

Send monism anything (a thought, a note, an idea, a reminder, a notification) and it files it
where it belongs.

- [ ] **One way in.** Typed in the prompt, shared from the phone (a share extension), forwarded
  by email, or saved from Slack. Not every message is a request: the lead tells a task for an agent
  from something to keep.
- [ ] **Filed where it belongs.** Reminders (Apple Reminders, with a date when one is said),
  events (Calendar), notes and ideas (Notion: the right database or page; or Apple Notes), and
  tasks for agents. Each lands as a small card: "Filed to Notion → Lenstica ideas", with Open and
  Undo.
- [ ] **Learns where things go.** The first time it's unsure, it asks (a decision card with the
  likely places); then it remembers, like project names do ("ideas about lenstica → Notion
  Lenstica Ideas"). Moving a filed item teaches it.
- [ ] **Notifications.** Forwarded notifications become signals like any other: triaged, and
  either filed, put on a card, or dropped.

## Plugins

Others can personalise monism and connect it to more tools (Rex, Microsoft Teams, Discord, …)
without changing monism itself.

- [ ] **A plugin is a folder** (`~/Library/Application Support/monism/plugins/<name>/`, or
  `monism plugin add <git url>`) with a `plugin.toml`: its name, what it adds, and what it may do
  (hosts it talks to, commands it runs, secrets it needs), shown to you before it's enabled.
- [ ] **What a plugin can add.**
  - *Sources*: a process speaking JSON lines over stdio that sends signals (a Teams or Discord
    message, an alert). Its content reaches the lead as untrusted, like Slack's.
  - *Tools*: an MCP server, given to the lead (looking only) and to workers. Acting tools are
    offered only on your requests.
  - *Senders*: where drafted replies go when you tap Send (a Teams chat, a Discord channel).
  - *Mentions and sources*: URL patterns shown short with an icon (`ENG-123`), and the icon for
    cards that came from it.
  - *Personalisation*: rules for the lead, a writing style, project names, card templates.
  - *Settings*: a form described in JSON schema, drawn by the panel. No plugin code runs in the
    panel.
- [ ] **Built-ins become plugins.** Slack and Better Stack move onto the same interfaces once
  they're stable, so a plugin can do anything they do.
- [ ] **First plugins:** Rex (find and drive panes with the `rex` CLI; see Working alongside Orca,
  T3 Code and Rex), Discord, Microsoft Teams.

## Working alongside Orca, T3 Code and Rex

People already run agents in these tools. monism should find what's there, run it from the
panel, and hand back to the tool whenever someone wants the controls themselves. That way they
can move over one session at a time, or keep using both, with the tool as the place monism sends
them for manual control. For each tool:

- [ ] **Find what's there.** Read its existing state: projects and worktrees, running and past
  agent sessions, their status and transcripts, and which account each runs on (Orca's Claude
  profiles). Show those sessions in monism as tasks, marked with where they live.
- [ ] **Hear what happens.** Get its events as they happen (Orca's agent hooks, Claude Code
  hooks, Rex's block output and exit status) so a session there that stops, asks or fails shows up
  as a card, the same as monism's own workers.
- [ ] **Run it from monism.** Send a session its next prompt, answer its questions and permission
  requests, stop or continue it, and start new sessions there, through the tool's CLI or API
  (`orca`, Rex's `rex` CLI and sessions, T3 Code's server).
- [ ] **Hand over both ways.** "Open in Orca / T3 Code / Rex" on a task jumps to that session for
  manual control, and monism notices when someone works in it there. Adopt a session started in
  the tool into monism, or give a monism task to the tool, without losing its transcript.
- [ ] **Pick the tool per task.** Let a task run in the user's tool of choice (a Rex pane, an
  Orca worktree, a T3 Code thread) instead of a headless worker, so they can watch it there.

Per tool, first find out what each one exposes: Orca (its `orca` CLI, the agent hooks in
`~/.orca/agent-hooks`, its Claude profiles), T3 Code (its local server and how it stores
threads), Rex (the `rex` CLI: sessions, tabs, blocks, `rex capture`, `rex send`).

## Short-lived work

Agents live as short as they can. monism gathers the context a piece of work needs (the card, the
thread it came from, what earlier work found, the Slack message and its link) and hands it over
at the start, instead of keeping one agent alive to remember. Then:

- work resumes fast, or moves to another model or account, because nothing lives only in one
  agent's head;
- each agent sees less, so it makes less up, and rarely needs its context compacted;
- a finished task is finished: its card says Done, and its steps are only what's left of that work
  (delete the local branch), never unrelated moves.

Watching and waiting is monism's job, not an agent's: "tell me when it merges" is scheduled (a
check every so often, or a Slack message it waits for), and a step that can only happen after
something else says so (`after`), so it starts then instead of starting now and coming back
blocked.

Some work is better in one long session (a long refactor with lots of local state). monism should
choose, per kind of task, from evidence:

- **Benchmarks.** A fixed set of real tasks from the log (a fix, an investigation, a review, a
  multi-step refactor, a watch-and-act), each run both ways: short agents with handed-over
  context, and one long session. Measure success (checks pass, the user kept the result),
  wall time, tokens and cost, and mistakes (claims that weren't true, as checks later show).
- **Then a rule** for which kinds get long sessions, revisited as models change.

### Task threads

Work that comes from other work (a step tapped on a task's card, a follow-up the lead started,
a recheck after something happened) is one thread: the same situation, each task linking the one
it came from. The tasks view shows a thread together, oldest first, and a task named in a
write-up shows as a pill with what it did and how it ended, never as a bare id.

## The island

monism can live in the notch instead of a panel in the middle of the screen (Settings →
Appearance → Island). It shows only monism's own work: no music, weather or calendars.

- **Closed** it is the notch. When something is going on, points of light sit beside it: work
  running on the left (teal, breathing), what needs you on the right (amber for cards, pink for
  decisions, red when something is urgent), each with its count.
- **Peek**: a notification grows out of the notch for five seconds (title, then a line), instead
  of a banner.
- **Open**: the pointer resting on it (70 ms, so crossing the menu bar doesn't) grows it into the
  whole panel: prompt, cards, tasks, history, chat, the reader. It closes 280 ms after the
  pointer leaves, unless you're typing or reading in it; Escape or the hotkey puts it away and
  gives the keyboard back to the app you were in.
- **How**: a see-through window over the top middle of the screen with the notch (else the main
  screen, with a pill where the notch would be), above the menu bar, on every space and over
  full-screen apps. It lets clicks through except over the island: the Rust side looks where the
  pointer is every 50 ms (`ui/src-tauri/src/island.rs`) against the rectangles the island reports,
  and tells it when the pointer comes and goes. It rechecks the screens every 2 s, so it follows a
  display being plugged in.
- **Look**: black, neon points, spring animation out of the notch; the panel inside is laid out
  at its full width all along, so nothing reflows as it grows.
- Next: the approval island (a permission request answered right there, Allow or Deny), an
  island per running task while it works (Notchy's ranked multi-activity pill), sensitivity and
  per-gesture settings, and hiding it from screen sharing.

## Open questions

- Phone transport: Tailscale (no code, needs Tailscale everywhere) vs iroh (built in).
- How the dependency map is maintained (by hand first).
- First autonomy rules beyond read-only tools.
- Remembering answers. Decision cards used to offer "remember for: just this / this task / this
  situation / always"; it's hidden from the panel for now (2026-12-03) because it cluttered every
  decision, so the panel answers just this once. The daemon, the decision log and the CLI
  (`monism answer d3 2 --scope standing`) still support scopes. Revisit: when it's worth offering,
  and how without crowding the card (after deciding? only when the same question comes back?).
