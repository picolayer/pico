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

## Open questions

- Phone transport: Tailscale (no code, needs Tailscale everywhere) vs iroh (built in).
- How the dependency map is maintained (by hand first).
- First autonomy rules beyond read-only tools.
- Remembering answers. Decision cards used to offer "remember for: just this / this task / this
  situation / always"; it's hidden from the panel for now (2026-12-03) because it cluttered every
  decision, so the panel answers just this once. The daemon, the decision log and the CLI
  (`monism answer d3 2 --scope standing`) still support scopes. Revisit: when it's worth offering,
  and how without crowding the card (after deciding? only when the same question comes back?).
