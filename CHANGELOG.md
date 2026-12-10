# Changelog

What changed in Pico, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html), and commits follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).

## [Unreleased]

### Added
- **The spotlight panel** (feature 1): ⌥⇧Space (⌥Space once today's Pico is gone) opens a floating
  panel over everything, on every Space, with no Dock icon; a menu bar icon opens it or quits.
  What you type and send with Return shows at once and is kept by the hub, newest first, with how
  long ago. Esc clears what you typed, then puts the panel away; so does clicking elsewhere. ↑ and
  ↓ pick a row. Light and dark follow the system.
- **The hub**: an append-only event log (SQLite), the view built from it, and an HTTP API on this
  Mac behind a token: the view, what you say, and a live stream of changes that resumes from a
  cursor. Started by the app when it isn't running; it keeps running after the app quits.
- How we write Rust (docs/rust.md), enforced by workspace lints: no unwrap outside tests, explicit
  ref-counted clones, no unsafe outside one documented module, tracing instead of prints.
- Behaviour, end-to-end and budget tests, and benchmarks. On 100k events: saying something takes
  42 µs, reading the view 7 µs, catching up 28 µs, starting the hub 61 ms (95th percentile).
