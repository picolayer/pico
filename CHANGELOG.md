# Changelog

What changed in Pico, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html), and commits follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).

## [Unreleased]

### Added
- **Settings window** (⌘, from the app menu, or Settings… in the menu bar icon's menu): categories
  on the left, General and Appearance, their settings on the right. Every change is written into
  `config.toml`, keeping your comments, and applies at once; a mistake in the file shows at the top.
- **Themes**: pico, graphite, indigo and paper, each light and dark; `mode` picks light, dark or
  the system's. Your own go in `themes/<name>.toml`, starting from a built-in one (`base`) and
  changing only the colours you name; they reload when saved.
- **Font and size**: `font` (any installed font, or the system's) and `font_size` (10–24 points);
  the prompt and small text scale with it.
- **Corners**: from square (0) to a pill (`"full"`), for everything (`radius`) or per element
  (`[appearance.radii]`: `window`, `row`, `control`, `badge`).
- **Settings in `config.toml`** (beside the hub's files), written with the defaults and what each
  does the first time Pico starts; edits apply at once, and a mistake shows in the panel while the
  last good settings stay: `hotkey` (e.g. `"alt+shift+space"`), `dock_icon`, `menu_bar_icon`.
- **In the Dock and the menu bar** by default, each one off with a setting; a click on the Dock
  icon opens the panel. `script/bundle` builds `Pico Next.app` (its own name, icon and bundle id).
- **The spotlight panel** (feature 1): ⌥⇧Space (⌥Space once today's Pico is gone) opens a floating
  panel over everything, on every Space, with no Dock icon; a menu bar icon opens it or quits.
  What you type and send with Return shows at once and is kept by the hub, newest first, with how
  long ago. Esc clears what you typed, then puts the panel away; so does clicking elsewhere. ↑ and
  ↓ pick a row. Light and dark follow the system.
- **The hub**: an append-only event log (SQLite), the view built from it, and an HTTP API on this
  Mac behind a token: the view, what you say, and a live stream of changes that resumes from a
  cursor. Started by the app when it isn't running; it keeps running after the app quits.
### Changed
- The panel shows and goes at once, with no fade.
- What you send shows as sent straight away; its row says "sending" only if the hub takes over a
  second (before, "sending" flashed for a moment every time).

### Also added
- How we write Rust (docs/rust.md), enforced by workspace lints: no unwrap outside tests, explicit
  ref-counted clones, no unsafe outside one documented module, tracing instead of prints.
- Behaviour, end-to-end and budget tests, and benchmarks. On 100k events: saying something takes
  42 µs, reading the view 7 µs, catching up 28 µs, starting the hub 61 ms (95th percentile).
