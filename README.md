# Pico

Make decisions ten times faster, without having to know what bots or agents are. Pico rebuilt
from scratch on the design in [docs/model.md](docs/model.md), one feature at a time: each is built,
tried, and changed until it's right before the next begins.

The previous app (`~/Developer/pico`) stays the daily driver, and the reference for what it did
well, until this one covers it.

## What's here

[docs/architecture.md](docs/architecture.md) maps the code: each part, how data flows between
them, and the rules that hold it together.

| Part | Is |
|---|---|
| `crates/hub` | The hub: one per person, the only writer. An append-only event log, views built from it, and an HTTP API with a live stream of changes. Runs as its own process (`pico-hub serve`). |
| `crates/protocol` | What the hub and its clients say to each other: view models, patches, intents. |
| `crates/agents` | Drives Claude Code and Codex, which do the work: starts them, hears them, answers what they ask. |
| `crates/client` | A Rust client of the hub's API, used by the hub's end-to-end tests. |
| `desktop/` | The desktop app, in Electron and React: the spotlight panel, Settings, the menus, the hotkey ([desktop/README.md](desktop/README.md)). |

## Run it

```sh
cd desktop && bun install
bun run bundle && open "dist/mac-arm64/Pico.app"   # the app as an app: Dock, menu bar, its own name
bun run dev                                               # quicker, reloading as you edit
```

Both start the hub too (built with `cargo build --release -p pico-hub`) if it isn't running; it
keeps running after the app quits. Its files, and `config.toml`, are in
`~/Library/Application Support/Pico` (Pico Legacy's data, which was there, is moved to
`Pico Legacy` the first time; what was in `pico-next` is moved in). The first hotkey is ⌥⇧Space while today's Pico (which
has ⌥Space) is installed, ⌥Space otherwise.

Change settings in Settings (⌘, or the menu bar icon) or in `config.toml`; both are the same
settings and apply at once. Appearance: `theme` (pico, graphite, indigo, ink, paper, nord, or your own in
`themes/<name>.toml`: `base = "pico"` and only the colours you change, under `[dark]` and
`[light]`), `mode` (system, light, dark), and `font` (an installed family, or `system`) with
`font_size`. Inbox → Cards: what a card shows, on how many lines (one to three) and in what
order, as a shell prompt is arranged: `show` under `[inbox.cards]`, a list of parts for one line
or a list of lines (any of id, unread, priority, type, title, summary, age, context, project,
refs, source, people; the title always; a line with nothing to show for a card takes no room;
and `spacer`, which sends what follows to the end of the line, and `space`, one cell, as often as
you like). An extension's field is a part too, `ext:<extension>/<field>`, listed once the
extension has told the hub about itself.
Opened, a card shows all of what it's about: the messages it came from, quoted, with a link to
where they were said; each PR and issue and how it stands; the people. How people show,
`people`: avatar (their picture, or their initials), username, name or first-name (a tag), or
avatar-username, avatar-name or avatar-first-name (the tag with their avatar). Inbox → Scrollbar, `scrollbar` under `[inbox]`: off, the inbox scrolls with no scrollbar drawn.
Inbox → Icons: each
type's icon, `decision_icon` and `note_icon` (one of those Settings offers, by Lucide's name).
A section that can go back to how it first was has ↺ by its name. Inbox →
Snooze: what every snooze menu offers, `options` under `[inbox.snooze]`, each "in" an amount of
minutes, hours, days or weeks (`"in 15 minutes"`) or a day at a time (`"tomorrow at 09:00"`,
`"monday at 09:00"`: a weekday is the next one after today), at most 12.
Language, `language` under `[app]`: system (macOS's preferred languages) or one Pico speaks.
Appearance → Accessibility, under `[accessibility]`: `contrast` (system, standard: WCAG AA, more: WCAG AAA),
`color_vision` (typical, red-green, blue-yellow) and `motion` (system, full, reduced); every theme,
yours too, is drawn to them.
`open "dist/mac-arm64/Pico.app" --args --settings [category]` starts with Settings open.

Say it, and Pico does it: work you hand off runs in Claude Code or Codex (installed, and signed in),
under your own account; which does what, and on which model, is in Settings → Agents. What you said shows Pico's answer and each piece of work, with how it's going; ■, or
⌘. on it, stops the work, and Return on it opens its card, or tries again what couldn't be done.
Work in a repo in your code folders (`~/Developer`, `~/code`…) is done in a worktree of its own under
`~/.pico`, on a branch of its own; your checkout is never changed. It reads, and changes files there,
by itself; any command it needs that Claude Code's settings don't already allow is a card, to allow
once or for the task. Out of usage, or signed out, work waits, and goes on by itself; what's left is by
the gear, and where it went in Settings → Usage. What's finished is a card with its proof and what could come next.
`PICO_CLAUDE=off pico-hub serve` only keeps what you say. What's built of what Pico Legacy did is in
[docs/features.md](docs/features.md).

`target/release/pico-hub demo` puts up a few example cards in the running hub, and `pico-hub card FILE` one of your own (its content as JSON, as in
`crates/hub/src/demo.json`, which also has the people, projects, PRs and messages its cards are
about and came from). In the inbox, ↑ and ↓ pick, → or Return opens, Return takes the
suggestion (a note's Done), ⌘1–⌘9 take any option, ← or Esc closes, and ⌘Z takes an answer back
while it's held (5 s). ⌘S snoozes the card picked, as the button at a card's end does under the
pointer: a time from the menu (soonest first), Indefinitely, or Custom… (a day and time, or a
while from now); it's out of sight until then, and comes back new. ⌘F finds, ⇧⌘F adds a filter,
⌘G shows the display options (ordering, grouping, unread first, show snoozed: where a snoozed
card's menu can bring it back); the buttons beside the prompt do the same, and Show unread only.

Updates: Check for Updates… is in the app menu and the menu bar icon's; they start with the first
release (docs/releasing.md).

## Test it

Every feature comes with three kinds of tests:

- **Behaviour**: stories, named for what you can count on (`crates/hub/tests/stories.rs`), and
  the app's rules (`desktop/test`).
- **End to end**: the real hub binary over HTTP (`crates/hub/tests/e2e.rs`), and the real app
  against a real hub, its windows hidden, driven by typing and clicks as you would
  (`desktop/e2e`).
- **Benchmarks and budgets**: `cargo bench -p pico-hub` measures; `cargo budgets` fails when a
  time budget breaks, on a log of 100k events.

```sh
cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo budgets
cd desktop && bun run format && bun run typecheck && bun run lint && bun run test && bun run e2e
```

## Developer mode

Settings → General → Developer (or `enabled = true` under `[developer]`) turns it on, for
debugging and making Pico better. Everything it keeps is in Pico's folder
(`~/Library/Application Support/Pico`) and never leaves the Mac.

- **Ids**: every row shows its id, first unless you move it (Settings → Inbox → Cards). `c34` is the card event 34 put up in `hub.db`, `m12` what
  you said in event 12; an open card also says its seq, when it went up and where it stands. So a
  screenshot names the exact card:
  `sqlite3 hub.db "select seq, at, actor, kind, body from events where seq = 34 or body like '%\"card\":\"c34\"%'"`
  is its whole story (put up, opened, answered, snoozed…).
- **Telemetry**, `developer/telemetry.jsonl`: one JSON object a line, `{"at", "event", "page", …}`.
  `telemetry.started` (versions, the Mac, its screens), `settings.applied` and `settings.set`,
  `hub.call` (method, path, what was sent, status, ms), `hub.loaded`, `hub.patch`, `hub.away`,
  `view.open` / `view.dismiss` / `hotkey`, `key` (the key's name, "char" for what's typed, and the
  ms until a frame showed it), `click`, `popup`, `lens`, `send`, `card.open` / `card.answer` /
  `card.undo` / `card.snooze` / `card.unsnooze`, `long-task`, `error`, `window.console`,
  `window.gone`, `process.gone`, `app.metrics` (each process's CPU and memory, every minute),
  `feedback.added`, `app.quit`. Past 20 MB it starts again, the one before kept as
  `telemetry.1.jsonl`. The hub's own log is `hub.log`.
- **Feedback**, `developer/feedback.jsonl`: the button beside Snooze on a card leaves a comment
  (⌘Return keeps it). A line each: `{"id", "at", "card", "comment", "page", "version",
  "snapshot"}`, the snapshot being the card as it was. It's for going over later: it's kept out of
  `hub.db`, so Pico's lead never reads it.

## Adding a language

Every word Pico shows or says is in `desktop/src/shared/i18n/en.ts`. A language is a copy of it
(`<tag>.ts`, typed `Messages`, so a missing or misshapen word doesn't compile) added to `LANGUAGES`
and `CATALOGS` in `i18n/index.ts`; its plurals and times use its own tag. `e2e/i18n.spec.ts` runs
Pico in two made-up languages (en-XA, accented and longer; ar-XB, right to left) and fails on any
plain English left on screen or said to a screen reader.

