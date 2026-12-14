# Pico Legacy

> This is the first Pico, now **Pico Legacy** (the `legacy` branch). The new Pico, in Electron and
> React over a Rust hub, is on `main`.

**Spotlight for Agentic Development.**

One lead agent you talk to. It hands work to worker agents (Claude Code today), watches them,
and shows you a short **brief** plus the **decisions** it needs from you, never transcripts.

Design and decisions: [docs/design.md](docs/design.md). Demo scenarios: [docs/demo.md](docs/demo.md).

## Install it (macOS)

One app: **Pico.app** carries the daemon (`Contents/MacOS/pico`) and runs it in the background
as its own login item (its LaunchAgent, `com.picolayer.pico`, is inside the app and registered
with `SMAppService`; System Settings → General → Login Items shows it as Pico, and turns it off):
it starts at login, comes back if it stops, and keeps going when you quit the app. The daemon takes
your login shell's `PATH` itself (launchd's has none of `claude`, `gh` or Homebrew). Each time the app starts it checks the agent is its own,
and restarts the daemon from it when the app is new, so an update or a reinstall (drag the new
Pico.app over the old) brings the daemon along, with the same data.

- From a release: the `.dmg` on the GitHub release (built and notarized by
  `.github/workflows/release.yml` on a `v*` tag).
- From source: `cd ui && bun run tauri build --bundles app` (it builds the daemon into the app,
  `scripts/bundle-daemon.sh`), then copy `target/release/bundle/macos/Pico.app` to `/Applications`.

Settings → Developer → Daemon shows whether it's running, restarts it, opens its logs, and links
`pico` on the command line to the app's (`~/.local/bin/pico`). To run a daemon yourself instead
(`pico serve` in a terminal), start Pico with `PICO_DAEMON=external`, or have yours running
first: the app leaves a daemon it didn't start alone. To use a daemon on another machine (installed
on its own from the release's `pico-…-linux-x86_64.tar.gz`), set `PICO_URL` and `PICO_TOKEN`.

To stop the background daemon: turn Pico off in System Settings → General → Login Items (or
delete the app). Sign a build you install with Developer ID: launchd holds the login item to the
team that signed the app, so a new build takes over from the last one. Signed ad hoc (the default,
`signingIdentity: "-"`) the first install runs, but macOS refuses each build after it. With the
certificate in your keychain:

```sh
cd ui && APPLE_SIGNING_IDENTITY="Developer ID Application: …" bun run tauri build --bundles app
```

(add `APPLE_API_KEY`, `APPLE_API_ISSUER` and `APPLE_API_KEY_PATH` to notarize it). Releases are
signed and notarized the same way.

## Run it

The command is `pico`. macOS has its own `pico` (an old name for `nano`); with Pico installed
ahead of it on your `PATH`, `nano` still opens the editor.

```sh
cargo build --release
./target/release/pico serve            # the daemon: lead loop, workers, HTTP API on 127.0.0.1:7517
./target/release/pico say "in ~/code/ingest: the retry test is flaky, fix it"
./target/release/pico brief            # what needs you, in progress, done (with proof), blocked
./target/release/pico answer d1 retry  # or: answer d1 1; --scope standing to never be asked again
./target/release/pico stop             # kill switch: stops every worker now
./target/release/pico open             # the panel in your browser, signed in
```

### The panel

The desktop app is the panel behind a hotkey, like Spotlight: **⌥Space** shows it (set
`PICO_HOTKEY`, e.g. `Ctrl+Shift+Space`, to change it), clicking elsewhere puts it away, and the
menu bar icon shows how many cards need you. It needs the daemon running.

```sh
cd ui && bun install
bun run tauri dev        # the desktop app, with hot reload
bun run tauri build      # Pico.app / .dmg (or .msi, .deb, .AppImage)
```

Keys: type and **↵** to tell Pico something · **↑↓** pick a card · **⌘1–9** answer it (Ctrl on
Linux and Windows) · **⌘↵** answer the lead's own question with what you typed · **⌘.** stop all ·
**esc** clear, then close.

The daemon serves the same panel at `http://127.0.0.1:7517` (`pico open` signs the browser in;
`cd ui && bun run build` first, release builds embed it). For UI work, `bun run dev` serves it on
`:5173` against a running daemon; `cargo run -p pico-daemon --example fixture` is a daemon with
scripted workers and a busy day already in it (token `e2e-token`).

The lead thinks with **your Claude Code login**, like Orca and T3 Code: each step is one short
headless `claude -p` run (Opus by default) with no tools, no MCP servers, none of your settings or
hooks, and no saved session, whose structured output is the step's actions. No API key needed;
just have `claude` installed and logged in. If `ANTHROPIC_API_KEY` (or `ANTHROPIC_AUTH_TOKEN`) is
set, it uses the Messages API instead (`claude-opus-5-5`). With neither, or `serve --offline`, it
runs without a model and only understands `in <path>: <instructions>`. Workers run `claude`
headless with your Claude Code login too.

Files live in `$PICO_HOME` (default `~/Library/Application Support/pico`): `pico.db`
(Turso), `token` (API token, 0600) and an optional `pico.toml`:

```toml
silence_minutes = 20      # a quiet worker raises a card after this long
p1_batch_minutes = 2      # P1 notifications this close together go out as one
default_repo = "/Users/me/code"
log_retention_days = 30   # the event log keeps this long (0: forever)

[lead]
via = "auto"                              # auto, claude-code (your login), api, offline
model = "opus"                            # for claude-code: opus, sonnet, ...; for api: a model id

[worker]
model = "sonnet"                          # passed to claude --model
setting_sources = "project"               # skip your user settings and hooks for workers
allowed_tools = ["Bash(cargo test:*)"]    # never asked about these

[autonomy]                                # what the lead may approve alone
allow_tools = ["Read", "Glob", "Grep"]
allow_commands = ["git status", "git diff", "cargo test"]
```

### The iPhone app

`phone/` is the iPhone app (SwiftUI, iOS 26+). It reaches the Mac over
[Tailscale](https://tailscale.com): turn it on on both, signed in to the same account.

```sh
cd phone && xcodegen          # makes Pico.xcodeproj from project.yml
open Pico.xcodeproj         # signs with the team in project.yml (change it for another account), then run on your iPhone
```

Link it: on the Mac, Settings → Phone → Link an iPhone, and scan the code (in the app, or with
the Camera app). Unlink it there, or from the phone's Settings. To try it in the Simulator, run
a daemon with `PICO_TAILNET_ADDRESS=::1` and paste the code's link (Copy link). Tests:
`xcodebuild test -project phone/Pico.xcodeproj -scheme Pico -destination 'platform=iOS Simulator,name=iPhone 18 Pro'`.

## Seeing what happened

Everything Pico sees and does goes into its **event log**, tagged with the task it's about:
your messages and answers (and from which client), every lead step with the full context the model
saw, its tool calls, timing and tokens, failed model calls, every worker's text, tool calls and
results (clipped; the worker's own transcript has everything), permission requests, turn reports
with cost, exits, protocol drift, cards and answers, refused tool calls, failed requests, live
clients connecting and dropping, and what you did in the panel (opened it, picked a card, answered
by key or mouse and after how long, errors).

```sh
pico log -f                       # follow everything
pico log --task t3 -n 200         # one task
pico log --kind lead_step --json  # the lead's steps, in full
pico log --kind ui,api            # what you did, and from where
pico trace t3                     # a task start to finish: decisions, timeline, transcript path
```

Also on disk, in the data directory: `logs/daemon.YYYY-MM-DD.log` (the daemon's own log as JSON
lines, kept 14 days; panics included), and, when the app runs it, `logs/daemon.stderr.log` (what it
printed before it could log) and launchd's record of it (`launchctl print
gui/$(id -u)/com.picolayer.pico`: running, its pid, how often it restarted, its last exit). Workers' full transcripts are Claude Code's own session
files (`~/.claude/projects/*/<session>.jsonl`); `pico trace` prints the path. The HTTP API has the
same: `GET /v1/log?task=t3&kind=…&after=…&tail=…` and `GET /v1/tasks/t3/trace`. Nothing leaves
your machine; logs contain prompts and code.

## Layout

| Crate | What it is |
|---|---|
| `crates/protocol` | Shared types: signals, tasks, decisions, reports, the brief, the HTTP API |
| `crates/store` | All SQL and the Turso connection: raw log, signals, tasks, decision log; atomic, cancel-safe writes |
| `crates/agents` | The agent SDK: `Backend`/`Session`/`Events`, the Claude Code backend; with `testkit`, a scripted backend and `fake-claude` |
| `crates/core` | The lead: intake, triage, queue, handlers, the lead model, brief, notifications; with `testkit`, the `World` harness |
| `crates/home` | Where Pico keeps its files; how clients find the daemon and its token |
| `crates/daemon` | The HTTP API and live event stream, the lead loop task, the web UI and the `pico` CLI |
| `ui/` | The panel: Svelte 5, bits-ui, lucide icons; TypeScript types generated from `crates/protocol` |
| `ui/src-tauri` | The desktop app (Tauri 2): global hotkey, menu bar icon, borderless panel window |
| `phone/` | The iPhone app (SwiftUI): cards, decisions, tasks, chat and history; linked over Tailscale with a code |
| (elsewhere) | Pico's website and waitlist live in the public repo [picolayer/website](https://github.com/picolayer/website) |

## Tests

```sh
cargo test --workspace          # everything below except live tests; ~1 s
cargo insta review              # after a change to what the brief or the lead's context looks like
PICO_LIVE=1 cargo test -p pico-agents --test claude_live -- --ignored   # real claude CLI, cheapest model

cd ui
bun run test                    # the panel's behavior (Vitest + Testing Library); ~3 s
bun run e2e                     # the panel against the real daemon, in Chromium and WebKit (Playwright)
bun run check                   # types and Svelte diagnostics
bun run types                   # regenerate ui/src/lib/api/types from the Rust types (CI: then git diff --exit-code)
```

The layers, from the outside in:

1. **Behavioral scenarios** (`crates/core/tests/*.rs`), the main suite. Each file is one area of
   the design: `handoff`, `decisions`, `permissions`, `liveness`, `priority`, `safety`, `restart`,
   `notifications`. They run a real `Core` on an in-memory store through
   [`testkit::World`](crates/core/src/testkit.rs), with a **fake clock**, a **scripted lead model**
   (queue the tool calls the model "decides"; assert on what the system did and what the model was
   shown) and **scripted workers** (turns of text, permission requests and reports). A scenario reads
   like the behavior it checks:

   ```rust
   let mut w = World::new().await;
   w.agents.push(Script::new()
       .turn(|t| t.end(report(Report::needs_decision("Retry or skip?", &["retry", "skip"], None))))
       .turn(|t| t.end(report(Report::done("Added a retry", Some("cargo test: 20/20"))))));
   w.model.will(vec![start_worker("Fix flaky test", "/code/ingest", "Fix it")]);
   w.say("fix the flaky test").await;
   let card = w.the_card().await;
   w.answer(card.id, "retry").await;
   assert_eq!(w.task(1).await.status, TaskStatus::Done);
   ```

   `w.advance_minutes(n)` moves time and runs the timers; `w.restart()` throws away the lead and its
   worker processes and recovers from the store alone (the design's restart test).
2. **Snapshots** (`crates/core/tests/snapshots.rs`): the brief as text and JSON, and the full context
   the lead model sees. Reviewed like code.
3. **The daemon over HTTP** (`crates/daemon/tests/api.rs`): real router, lead loop and store with
   scripted model and workers; also runs the `pico` binary against it.
4. **The Claude backend** (`crates/agents/tests/claude_backend.rs`): the real backend spawning
   `fake-claude`, which replays transcripts recorded from the real CLI
   (`crates/agents/tests/fixtures/claude/`) and checks what we send back.
5. **Protocol contract** (`claude_contract.rs`): every recorded CLI line must parse with the strict
   `claude-codes` types, and the pinned `TESTED_VERSION` must match them. At runtime Pico reads
   Claude Code's output typed first and falls back to a tolerant reader only for lines the typed
   model can't read, reporting each as drift. [docs/claude-protocol.md](docs/claude-protocol.md)
   is the update process for a new Claude Code release.
6. **Live** (`claude_live.rs`, ignored by default): the real `claude` CLI, cheapest model, no tools.
   Fails if the installed CLI produced any drift: run it after upgrading Claude Code.

7. **The panel's behavior** (`ui/src/lib/panel.test.ts`): the real Svelte panel rendered in jsdom
   and driven with keys and clicks against a scripted daemon (`ui/src/test/fakes.ts`: push briefs
   and lead messages, drop the connection, fail a call). Covers answering from the keyboard and
   the mouse, scopes, optimistic removal and rollback, the conversation and "thinking", esc, stop
   all, reconnecting and signing out.
8. **End to end** (`ui/e2e`): Playwright against a fresh fixture daemon per test (real store, lead
   loop, HTTP API and live events; scripted workers), serving the built UI, in Chromium and WebKit
   (the desktop app's engine on macOS). Answering a permission lets the worker finish; an answer
   from the CLI shows up live; a pasted token signs in.

Store tests (`crates/store/tests`) and unit tests (triage, autonomy rules, the API request body)
sit alongside.

### Adding a scenario

Pick the file for the area (or start one), build a `World`, queue scripts for the workers and tool
calls for the lead, drive it with `say`/`answer`/`advance_minutes`/`restart`, and assert on the
brief, tasks, cards, messages, what workers were told (`w.prompts_to(task)`), what the model was
shown (`w.model.last_request()`), notifications (`w.notes.sent()`) and the raw log
(`w.log_kinds()`).

Test doubles (`ScriptedBackend`, `fake-claude`, `ScriptedModel`, `FakeClock`, `World`) live behind each crate's
`testkit` feature, which the crates' own tests turn on; normal builds don't include them.
