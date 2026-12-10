# Pico

Make decisions ten times faster, without having to know what bots or agents are. Pico rebuilt
from scratch on the design in [docs/model.md](docs/model.md), one feature at a time: each is built,
tried, and changed until it's right before the next begins.

The previous app (`~/Developer/pico`) stays the daily driver, and the reference for what it did
well, until this one covers it.

## What's here

| Part | Is |
|---|---|
| `crates/hub` | The hub: one per person, the only writer. An append-only event log, views built from it, and an HTTP API with a live stream of changes. Runs as its own process (`pico-hub serve`). |
| `crates/protocol` | What the hub and its clients say to each other: view models, patches, intents. |
| `crates/client` | A Rust client of the hub's API, used by the hub's end-to-end tests. |
| `desktop/` | The desktop app, in Electron and React: the spotlight panel, Settings, the menus, the hotkey ([desktop/README.md](desktop/README.md)). |

## Run it

```sh
cd desktop && bun install
bun run bundle && open "dist/mac-arm64/Pico React.app"   # the app as an app: Dock, menu bar, its own name
bun run dev                                               # quicker, reloading as you edit
```

Both start the hub too (built with `cargo build --release -p pico-hub`) if it isn't running; it
keeps running after the app quits. Its files, and `config.toml`, are in
`~/Library/Application Support/pico-next`. The first hotkey is ⌥⇧Space while today's Pico (which
has ⌥Space) is installed, ⌥Space otherwise.

Change settings in Settings (⌘, or the menu bar icon) or in `config.toml`; both are the same
settings and apply at once. Appearance: `theme` (pico, graphite, indigo, paper, or your own in
`themes/<name>.toml`: `base = "pico"` and only the colours you change, under `[dark]` and
`[light]`), `mode` (system, light, dark), `font` and `font_size`, and corners: `radius` for
everything and `[appearance.radii]` for `window`, `group`, `row`, `control`, `badge` (points, or
`"full"` for a pill). `open "dist/mac-arm64/Pico React.app" --args --settings` starts with
Settings open.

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
cd desktop && bun run typecheck && bun run lint && bun run test && bun run e2e
```
