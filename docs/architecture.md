# Architecture

How the code is laid out and how its parts talk. [features.md](features.md) is what's built of what Pico Legacy did.
[model.md](model.md) is the design (what Pico's
concepts are and why); this is where each part of it lives now. [stories.md](stories.md) is how things
that weren't clear were worked through, and what was picked. [rust.md](rust.md) is how we write Rust.

## The shape

```
 pico-hub (Rust, its own process)          Pico (Electron)
 ┌────────────────────────────┐   HTTP    ┌──────────────────────┐   IPC   ┌─────────────────────┐
 │ events (SQLite, append-only)│ ◀──────── │ main process         │ ◀────── │ windows (React)     │
 │   │                        │  intents  │  hub client, token   │ intents │  panel / window /   │
 │   ▼                        │           │  config.toml, themes │         │  island: the inbox  │
 │ model: cards, requests     │ ────────▶ │  windows, menus,     │ ──────▶ │  settings           │
 │   │                        │  view +   │  hotkey, telemetry   │ view +  │                     │
 │   ▼                        │  patches  │                      │ patches │                     │
 │ API + live stream (SSE)    │  (SSE)    └──────────────────────┘         └─────────────────────┘
 └────────────────────────────┘
```

- **The hub is the only writer.** Everything that happens is an event appended to its log; what
  clients show (the view) is built from the log and can be built again from it.
- **Clients send intents and draw views.** The app never changes a card itself: it asks the hub
  (answer, undo, snooze…) and draws the patch that comes back on the stream.
- **The main process holds everything privileged**: the hub's token, the file system, config.
  Windows only draw and send, through a typed bridge.

## The hub (`crates/`)

| Crate / file | Does |
|---|---|
| `protocol` | What hub and clients say, a module for each thing: `view.rs` (`View`, `Patch`), `card.rs` (`Card`, `CardState`: up, held, later; `Answer`, `Snooze`), `work.rs` (tasks and runs), `message.rs` (`Say`, `Request`, `Heard`, `Message`), `entity.rs` (person, project, context, ref, extension), `agents.rs` (the agents, their plans' limits, what waits for them, which does what, where usage went), `settings.rs` (how Pico works, and a `Change` to it), `text.rs` (free text: whole, or kept as a file), `key.rs`, `problem.rs` (an error code a client can put in its own words). `check`: the limits on what clients send, used by every `problem()`. |
| `hub/src/events.rs`, `log.rs` | `Kind` is every event there is; the log keeps them in an append-only SQLite table (triggers refuse updates and deletes). |
| `hub/src/model.rs`, `cards.rs`, `requests.rs`, `world.rs` | The view, built one event at a time. `Cards::next_due` / `next_time` say which held answer closes or snoozed card wakes next. `World` keeps the entities (each as last claimed) and every message, said or heard. |
| `hub/src/store.rs` | `Store`: the one content-addressed store beside the log. Each thing kept is named by its SHA-256, streamed to a temporary file while hashed (up to a size), then renamed into place (removed if that fails), and never changed; the same bytes are kept once. In memory for tests. |
| `hub/src/texts.rs` | Long texts, in a `Store` in `texts/` (`<sha256>.txt`): past `INLINE_TEXT` a `Text` is kept and named by its hash. |
| `hub/src/files.rs` | Files attached to what you say, in a `Store` in `files/` (`<sha256>`), refused past the largest taken. |
| `hub/src/hub.rs` | `Hub`: checks an intent, appends its event, applies it, broadcasts the patch — under one lock, so clients hear changes in log order. `settle()` closes held cards and wakes snoozed ones whose time has come. |
| `hub/src/server.rs`, `server/` | The axum API behind a bearer token, a file for what each group of calls is about (`cards`, `work`, `agents`, `world`, `files`, `settings`, `live`: the view and the SSE stream, resumable from a cursor), each with its own routes; `failure.rs`: why a call failed. `server.rs` puts them together, and settles cards on time. |
| `hub/src/engine.rs`, `engine/` | What does the work: hears that something changed (`Hub::news`), and runs the lead on what you said and agents on tasks, at most six at once. All it learns goes through `doing.rs`; it keeps nothing the log doesn't have. `steps.rs` is the lead's, `runs.rs` the work's, `agent.rs` how an agent's process starts and ends, `accounts.rs` the accounts: asked for, learned from runs as they go, signed in to again. |
| `hub/src/doing.rs`, `work.rs` | What the engine asks of the hub, each an event or several at once: what the lead made of a request, a run started, asking, ended. `Work` is the tasks, built from events like the rest of the model. |
| `hub/src/accounts.rs`, `agents.rs`, `backends.rs` | The agents and their accounts. `Accounts` is what's known of each, from events: who's signed in, how much of its limits is used, whether it's out and until when. `agents.rs` is what the hub does with it (what starts next, on which agent), `backends.rs` what the agents' programs say, in the hub's terms. |
| `hub/src/pick.rs` | Which agent does something, or what it waits for: one pure function of the settings and the accounts. |
| `hub/src/spend.rs` | Where usage and time went, kept by the hour as events come, for 30 days; `GET /v1/usage` adds it up. |
| `hub/src/lead.rs`, `brief.rs` | What the lead and a run are told, and the shape of what they answer (`Step`; `report.rs`: `Report`), as a JSON schema made from the type. |
| `hub/src/outcome.rs` | A run's end, made into a card: its options, and what each does (`Does`). |
| `hub/src/permission.rs`, `risk.rs` | What a run may do by itself, what's yours to allow, and signs of harm in a command. |
| `hub/src/worktree.rs`, `projects.rs`, `login.rs` | A task's git worktree; the repos in your code folders; your login shell's environment, for finding `claude`. |
| `hub/src/main.rs` | `pico-hub serve | card | demo`. |
| `agents` | Driving a coding agent's process: `Backend` and `Session`, Claude Code's (`claude.rs`, [claude-protocol.md](claude-protocol.md)), Codex's (`codex.rs`, [codex-protocol.md](codex-protocol.md)) and, for tests, one that follows a script. Each says what a run used, where its plan stands, and why a run couldn't go (out of usage, signed out), in the same words. |
| `client` | A blocking Rust client of the API (used by `pico-hub card` and `demo`, and the hub's end-to-end tests). |

Keys: a card is `c<seq>` (the event that put it up), a task `t<seq>`, one of its runs `r<seq>`, a message `m<seq>` (what you said, or what
Pico heard elsewhere: `POST /v1/heard`), and an entity its own key, `kind:id` (`person:U0123`,
`project:acme/app/ingest`, `ref:github/acme/app#43`, `context:work`: `POST /v1/entities`, which
replaces what was known). A card names what it's `about` (entities) and what it came `from`
(messages); both must be known first, and the view carries the card's messages with it
(`sources`: they never change) and every entity once (`entities`: they do, a PR merging say). A PR's `closes` names the issues it fixes; the app shows each issue with every PR that closes it (`about.ts`). An extension is an entity too (`extension:ci`: its name and the fields it offers, each a tag, text or a progress bar); it sets its fields on cards with `POST /v1/cards/{key}/fields` (the card's `fields`, by `ci/status`), and the app draws them with its own components, each an `ext:ci/status` part to place in Settings. Extensions never run code in the app: what they give is data, drawn as text. A card answered `threat` reports, as it closes, each person whose message it came from (a `reported` event; a person's `reported` is the hub's count, never a claim's).
Developer mode shows card keys on rows.

What clients send is checked before anything is kept (`pico_protocol::check`), and refused (422,
`invalid`, naming the field) past its limit. Names, titles, ids and links are one line each — at
most 200, 300, 100 and 2,048 characters, with no control characters and none that turn the text's
direction (U+202A–U+202E, U+2066–U+2069), which would make a name or link read as something else.
A card's summary is a line of at most 500; why it suggests what it does, and a fact's value, a few
lines of at most 2,000. Free text — what you say, a message's text, a card's paragraph — is a
`Text`, up to 1 MB: past 4 KB the hub writes it to `texts/<sha256>.txt` (whole, then renamed into
place) and the log and the view carry `{preview, hash, bytes}` instead of the string (its first
1,000 characters). `GET /v1/texts/{hash}` gives the whole text (`window.pico.fullText` in the app).
Logs from before keep their texts whole, as strings, and still load.

### Doing the work

You say something (`said`) → the engine gives the lead one step: what you said, the work there is,
your projects. It answers once (`handled`), with words back and work to start, tell or stop, all
kept or none. → Each task started is run: an agent in the task's own folder, or a worktree of its
project, which ends its turn with a report (`run_ended`), then is gone. → The report is a card.
An answer to it that means more work starts another run, told what the last one handed over; no
session is ever taken up again. Only a permission is asked with the run still there: it waits.

- **Which agent, or why not now**, is worked out each time something could start (`pick.rs`): from the
  settings and the accounts, nothing else. What can't start says what it waits for (`waits`, on the
  task or the request).
- **Out of usage is the account's state, with an end.** A run that's refused goes back to the queue as
  if it hadn't started, and an event says until when the account is out. The hub's timer (the one that
  settles cards) writes that usage is back when that time comes; nobody is asked meanwhile, and the
  model never looks at a clock. One run goes first; the rest follow once it has gone well.
- **What's left of a plan** is what the agents say as they run, and what their programs answer without
  a run (`POST /v1/agents/look`: Settings showing it, or Pico coming up). Pico never reads their
  credentials: signing in again runs the agent's own sign-in.
- **Each run keeps what it used** with its end, and the lead's step with what it made of what you said:
  tokens and cost as the agent gave them, marked where it gave none.
- **Killed at any moment, nothing is lost.** What was asked and not dealt with is asked again; a
  run that was going is cut off in the log, its worktree as it was, and another carries on.
- **What agents write is information.** The lead is told so; a run's report chooses only a card's
  words and options, never what Pico does by itself.
- **A run may** read, and change files in its own folders; it may commit, where the repo has no
  hooks. Anything else is a card. It can't read Pico's folder, whose token would let it answer its
  own questions.
- **Tests never run the real agents.** `PICO_CLAUDE` names what runs instead: `off`, or
  `scripts/acting-claude`, which acts by simple rules (`scripts/acting.py`; `acting-codex` acts as
  Codex by the same ones). The one live test is ignored unless asked for.

## The desktop app (`desktop/src/`)

### `shared/` — no Electron, used by both sides

| File | Is |
|---|---|
| `protocol.ts` | The hub's types, mirrored, and `apply(view, patch)`. |
| `api.ts`, `ipc.ts` | What a window can ask the app (`window.pico`), and the IPC messages by name, typed both ways. |
| `config.ts`, `edit.ts` | `config.toml`: `FIELDS`, one entry per setting (its table, key, and how it's read and checked), drives parsing and editing; the template written the first time; changing one setting while keeping the file's comments and order. A new setting is a `Config` field, a `FIELDS` entry and a line in the template. |
| `panel.ts` | The inbox's state as a reducer: the view, sends not yet confirmed, the lens (find, filters, ordering, grouping), which row is picked and which card open. |
| `snooze.ts`, `cards.ts`, `about.ts` | Snooze options (parse, when each ends, menu order, names); how cards look (their lines of parts, and `arranged` / `linesOf` / `withLines` for Settings' list, where `line2` / `line3` mark where a line starts); what a card is about, looked up in the view's entities (`aboutOf`: context, project path, refs, people, sources). |
| `look.ts`, `themes.ts`, `legible.ts`, `color.ts` | Themes → CSS variables; contrast and colour-blindness adjustments (WCAG maths in `color.ts`). |
| `i18n/` | Catalogs (`en.ts`; every other language is typed as English), Intl formatting, the made-up test languages. |
| `agents.ts`, `agent-words.ts` | The agents' types, mirrored, and what the app works out of them: what's by the gear, what waits for what (`holdups`), the settings of a role; and all of that in words. |
| `spoken.ts`, `time.ts` | What a screen reader is told; ages, and how long until or for. |
| `links.ts`, `media.ts` | What counts as a link, and a page's title, site and icon (`pageInfo`); media types by extension. |
| `developer.ts`, `surfaces.ts`, `hover.ts`, `hotkey.ts`, `updates.ts` | Developer mode's files, window sizes, the island opening on hover, hotkey parsing, update states. |

### `main/` — the main process

| File | Does |
|---|---|
| `index.ts` | Wires the parts: applies the settings (language, Dock, hotkey, view, look), updates, the windows' remaining IPC, the app's lifecycle (one instance at a time). |
| `settings-files.ts` | `config.toml` and the themes folder: read, written a setting at a time (refusing a write that would make a readable file unreadable), watched. |
| `settings-window.ts`, `menus.ts` | The Settings window; the app menu and the menu bar icon. |
| `hub-link.ts` | The link to the hub: started or found, followed (its view kept and relayed to the windows), and the windows' requests (say, answer, snooze…) passed on. |
| `hub.ts` | Finds or starts `pico-hub`, calls its API, follows its stream (reconnecting from the last cursor, and finding the hub again if it moved). |
| `surface.ts`, `spotlight.ts`, `window.ts`, `island.ts`, `mac.ts` | The three views (one at a time, Settings → View) and the macOS details they need (the notch, panels that don't activate the app). |
| `pages.ts`, `ipc.ts` | Loading a page; typed `hear` / `respond` / `tell`. |
| `attach.ts`, `dictation.ts`, `permissions.ts`, `hold.ts`, `fonts.ts` | What the prompt attaches (screenshots and recordings, files, `@` search, link previews); dictation; what macOS allows Pico (asked once, then System Settings); Pico held while macOS's own tool is in front; the font families installed, asked of macOS. |
| `developer.ts`, `telemetry.ts`, `feedback.ts` | Developer mode: the telemetry log and card feedback (`developer/` in Pico's folder). |

### `preload/index.ts`

The bridge: `window.pico`, every call typed by `shared/api.ts` and `shared/ipc.ts`.

### `renderer/` — the windows, in React

| Path | Is |
|---|---|
| `panel/`, `window/`, `island/`, `settings/` | One page each (`*.html` + `main.tsx`). The first three show the same inbox. |
| `inbox/` | The inbox: `Inbox.tsx` (prompt, keys, rows, popups), `CardRow.tsx`, `About.tsx` (what a card is about: its row parts, and the details open), `Preview.tsx` + `Previews.tsx` (the popup over anything on a card, one for every row: `PreviewTrigger` around a part, and each kind's look in `peek()`), `People.tsx` (a person's popup content and their own card), `Lens.tsx` (filters, display options, find), `Snooze.tsx` + `CustomSnooze.tsx`, `Feedback.tsx`, `Prompt.tsx` (Find's field, and the caret both fields draw), `Announcer.tsx`, `actions.ts` (sending, and acting on cards), `Rows.tsx`, `RequestRow.tsx` (what you said, and what came of it), `Gauge.tsx` (what's left, by the gear), `Holdups.tsx` (the lines under the list: what waits for an agent, and what to do about it), `attention.ts` (your time: a card open in front of you, and writing), `keys.ts`, `icons.tsx`, `LongText.tsx`, `LinkOut.tsx`, `card-button.ts`. `composer/`: the prompt (Lexical): `Composer.tsx`, `Suggest.tsx` (`@`), `Tools.tsx` (attach, capture, dictate), `nodes.tsx` (its chips), `uploads.ts`, `links.ts`, `peeks.tsx`, `draft.ts` (long pastes). |
| `settings/` | Settings (`Settings.tsx`: categories, search, sections), every setting in it (`entries.tsx`, from a file for each category: `general`, `appearance`, `inbox`, `agents`, `usage`, `permissions`), what it asks of the app (`hooks.ts`: the hub's view, the agents' accounts, dictation, permissions), and its pieces (`Went`: where usage went; `Choice`, `CardDesigner`, `SnoozeOptions`, `FontPicker`, `IconPicker`, `Developer`). |
| `components/ui/` | shadcn (`base-mira`, on Base UI) controls, ours to edit; Pico's changes are noted at the top of each. `components/` holds our own (`segments`, `calendar`). |
| `i18n.tsx`, `developer.tsx`, `look.ts`, `settings-context.tsx`, `fonts.ts`, `api.ts`, `clock.ts`, `mount.tsx` | Providers and hooks: the language and direction, developer mode, the theme, the settings, the fonts installed, `window.pico`, the shared clock; mounting a page. `lib/utils.ts` is shadcn's `cn`. |
| `styles.css`, `styles/` | Tailwind and Pico's CSS: a file for each part, imported in order. |

## How things flow

- **How Pico works changes** (Settings, on any device) → `PUT /v1/settings` with one `Change` → the hub
  keeps it as an event (`setting_changed`) and its patch (key `settings`) reaches every client's
  view. A new one is a field of `Settings` (with what it is until chosen), a `Change`, and an entry in
  Settings that reads the view's `settings`.
- **Something on the hub changes** → its patch goes out on the stream → `main/hub.ts` `follow` →
  `hub-link.ts` keeps its own copy of the view and relays the patch to every window following →
  `panel.ts` `reduce` applies it → the rows that changed draw again (`Rows` and `CardRow` are
  memoized), and only those in sight are made (`Rows` places them with TanStack Virtual).
- **You act on a card** → `Inbox` calls `window.pico.answer` (or `snooze`…) → main calls the hub →
  the hub's patch comes back the same way as any other change; the call itself only returns why
  it failed, shown on the card.
- **A setting changes** (Settings, or `config.toml` by hand) → `settings-files.ts` writes the
  file with `edit.ts`'s `set` (or the watcher sees a hand edit) → main reads it again (`applySettings`) and sends the settings to every window → each applies the
  look and language.

## Rules that hold it together

- The hub's log is never changed; new behaviour is new events, applied in `cards.rs` / `model.rs`,
  with a test that the view built again from the log is the same.
- Every user-facing word comes from the catalog (`useT()` / `messages()`); tests in a made-up
  language fail on any that doesn't.
- Every control is named for a screen reader; axe runs over each view and popup in the tests.
- Colours come from the theme's variables, never written in CSS (so contrast and colour-blindness
  settings reach them).
- Speed has budgets (`bun run profile`, `scripts/release-check`); a change that misses one isn't
  done.

## Tests

| Where | What |
|---|---|
| `crates/*/tests`, `#[cfg(test)]` | The hub's behaviour as stories, its API end to end, its budgets with 100k events. |
| `desktop/test` | Unit tests of `shared/`, the main process's parts (Electron stubbed where needed) and the prompt's pure helpers (Vitest); what they build views from in `fixtures.ts`. |
| `desktop/e2e` | The real app and a real hub, windows hidden (Playwright): one spec per feature, plus `a11y` and `i18n` sweeps. Specs take `test` from `e2e/app.ts`, which closes every app a test launched, even when it fails, and its helpers: `launch` (with a `config.toml` to start from), `openSettings`, `written` (config.toml as written now). |
| `desktop/profile` | Frame timings on screen, against the budgets. |

## Checking it

`/check` (in Claude Code, `.claude/skills/check`) reviews all of it against
[checks.md](checks.md), fixes what's real and lists bigger refactors to decide on. Add rules to
checks.md as they come up.
