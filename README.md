# Pico

Make decisions ten times faster, without having to know what bots or agents are. Pico rebuilt
from scratch on the design in [docs/model.md](docs/model.md), one feature at a time: each is built,
tried, and changed until it's right before the next begins.

The previous app (`~/Developer/pico`) stays the daily driver, and the reference for what it did
well, until this one covers it.

## What's here

| Crate | Is |
|---|---|
| `crates/hub` | The hub: one per person, the only writer. An append-only event log, views built from it, and an HTTP API with a live stream of changes. Runs as its own process (`pico-hub serve`). |
| `crates/protocol` | What the hub and its clients say to each other: view models, patches, intents. |
| `crates/client` | A client of the hub's API, used by the app and the end-to-end tests. |
| `crates/app` | The desktop app, in GPUI: the spotlight panel, Settings, the menus, the hotkey. |
| `crates/update` | Updates: is there a newer release, fetch it, check its signature, swap it in. |
| `crates/release` | `pico-release`: the release key, and a built app packaged as an update. |
| `desktop/` | The same desktop app in Electron and React, to compare with the GPUI one ([docs/compare.md](docs/compare.md)). |

## Run it

```sh
script/bundle && open "target/Pico Next.app"   # the app as an app: Dock, menu bar, its own name
cargo run -p pico                              # quicker, for development
```

Both start the hub too, if it isn't running; it keeps running after the app quits. Its files, and
`config.toml`, are in `~/Library/Application Support/pico-next`. The first hotkey is ⌥⇧Space while
today's Pico (which has ⌥Space) is installed, ⌥Space otherwise.

Change settings in Settings (⌘, or the menu bar icon) or in `config.toml`; both are the same
settings and apply at once. Appearance: `theme` (pico, graphite, indigo, paper, or your own in
`themes/<name>.toml`: `base = "pico"` and only the colours you change, under `[dark]` and
`[light]`), `mode` (system, light, dark), `font` and `font_size`, and corners: `radius` for
everything and `[appearance.radii]` for `window`, `row`, `control`, `badge` (points, or `"full"`
for a pill). `open "target/Pico Next.app" --args --settings` starts with Settings open.

Updates: Check for Updates… in the app menu or the menu bar icon's, and every few hours while
`[updates] automatic` is on. They start with the first release (docs/releasing.md);
`script/try-update` tries one on this Mac before then.

## Test it

Every feature comes with three kinds of tests:

- **Behaviour**: stories, named for what you can count on (`crates/hub/tests/stories.rs`).
- **End to end**: the real hub binary over HTTP (`crates/hub/tests/e2e.rs`), and the real panel in
  a headless window driven by keyboard input (`crates/app/tests/spotlight.rs`), and Settings
  driven by clicks and typing, writing a real `config.toml` (`crates/app/tests/settings.rs`).
- **Benchmarks and budgets**: `cargo bench -p pico-hub` measures; `cargo budgets` fails when a
  time budget breaks, on a log of 100k events.

```sh
cargo test --workspace
cargo budgets
cargo clippy --workspace --all-targets -- -D warnings
```
