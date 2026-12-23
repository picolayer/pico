# Keeping up with Codex's protocol

Pico drives Codex through `codex app-server`, the program its own editor extensions talk to: JSON
messages, one a line, both ways. Its shapes are published with every release
([schema/json](https://github.com/openai/codex/tree/main/codex-rs/app-server-protocol/schema/json)),
and `codex app-server generate-json-schema --out DIR` writes those of the Codex installed.

## A session

`crates/agents/src/codex.rs` sends, `codex/read.rs` reads and answers:

1. `initialize`, and `initialized`: the version is in what comes back.
2. `account/read`: with nobody signed in it ends here, before a run fails half-way through.
3. `account/rateLimits/read` (the plan's windows) and `thread/start` (or `thread/resume`), under
   Pico's own permissions (`codex/access.rs`). Codex says which permissions it took: one that didn't
   take Pico's is too old, and isn't run.
4. `turn/start` with the prompt, for each turn. Items (what it says, commands, files) come as they
   finish; `turn/completed` ends it.

What Codex asks (a command outside its sandbox, a change to a file outside its folders, a server's
tool) becomes the same `Event::Permission` as Claude Code's, under the names Claude Code gives its
tools (`Bash`, `Edit`), so one set of rules decides for both. Anything it asks that nobody can be asked
(a form, more permissions for the whole turn) is refused, so it never waits.

## What's different from Claude Code

- **It says no cost**, only tokens: what a run cost isn't known, and Pico doesn't guess.
- **Tokens are counted per thread**, from its start, and an agent it starts itself has a thread of its
  own. What a turn used is the difference, of all its threads.
- **Its report's form is strict** (OpenAI's structured outputs): every property is required, the
  optional ones may be null (`codex/schema.rs`).
- **Commands run in the system's sandbox**, without network, and it asks for what the sandbox stops.
  It's never given the repository's `.git`, so each commit is asked for, and Pico's rules allow it.

## Updating for a new Codex release

A Codex newer than `TESTED_VERSION` works as long as the messages Pico uses keep their shape, and is
reported as drift (`Event::Drift`, in `hub.log`) once per session, as Claude Code's is.

1. Write the new release's schemas out, and compare the messages above with the old ones.
2. Change `codex.rs` and `codex/read.rs` for what moved, and the transcripts in
   `crates/agents/tests/fixtures/codex`: they're written by hand from the schemas, not recorded.
3. Set `TESTED_VERSION`, and run `cargo test -p pico-agents`.
