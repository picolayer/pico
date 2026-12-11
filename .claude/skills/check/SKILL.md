---
name: check
description: Review all of Pico's code against docs/checks.md (bugs, dead code, organization, comments, best practice, a11y and i18n, tests, docs), verify what's found, fix the real problems, and report bigger refactors to decide on.
---

# /check

Review the whole codebase against the rules in `docs/checks.md`, then fix what's real.

1. **Read `docs/checks.md`** (the rules) and `docs/architecture.md` (the parts).
2. **Review in parallel.** Start one read-only reviewer per part, in a single message, each told
   to edit nothing and to report at most ~30 findings as `file:line — rule — what's wrong —
   fix`, most important first, and to say which areas are clean:
   - `crates/` (the hub, protocol, client; may run `cargo clippy` and `cargo test`)
   - `desktop/src/main`, `desktop/src/preload`, `desktop/src/shared`
   - `desktop/src/renderer` except `settings/` and `components/`
   - `desktop/src/renderer/settings`, `components`, `styles.css`, and the tests (`e2e`, `test`,
     `profile`)
   Give each the full text of `docs/checks.md` and the part's context from
   `docs/architecture.md`.
3. **Verify each finding** against the code before acting on it; drop what isn't so.
4. **Fix** the real problems, smallest first. A bug gets a test that fails without the fix.
   Keep each fix to what the finding names.
5. **Run everything**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`; in `desktop/`: `bun run lint`, `bun run typecheck`, `bun run test`,
   `bun run build && bunx playwright test`, `bun run profile`. A profile that misses compare
   against the last commit before calling it a regression.
6. **Commit** in parts (Conventional Commits, CHANGELOG for what users would notice, a line in
   docs/requests.md), and update docs/architecture.md if parts moved.
7. **Report**: what was fixed (bugs first, in plain words), what was kept on purpose and why, and
   the larger refactors found, for the user to decide on. Don't do those without asking.
