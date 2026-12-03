# Keeping up with Claude Code's protocol

monism drives Claude Code over its stream-json protocol (`claude -p --input-format stream-json
--output-format stream-json`). That protocol isn't versioned or documented as stable, and Claude
Code ships several releases a week. This is how monism stays correct as it changes.

## How lines are read

`crates/agents/src/claude.rs` reads every line the CLI writes **typed first**:

1. Parse it into [`claude-codes`](https://github.com/meawoppl/rust-code-agent-sdks)' `ClaudeOutput`,
   a typed model of the protocol that tracks Claude Code releases and is tested against a specific
   CLI version (`TESTED_VERSION`, currently 2.1.334).
2. Map the typed message to monism's events: init → `Started`, assistant text and tool use,
   tool results, `result` → `TurnEnded` (with the structured report), `can_use_tool` → a
   permission request.
3. Only when the typed model can't read a line (a field changed type, a new message appeared),
   fall back to a **tolerant reader** that picks out the few fields monism needs by name. The turn
   still works.
4. Every fallback is reported as **drift**: `Event::Drift { message_type, reason, agent_version,
   tested_version }`, once per kind of message per session. A CLI newer than `TESTED_VERSION` is
   reported as drift of type `version` when the session starts, even if nothing has fallen back yet.

So a new Claude Code release never breaks a running daemon, and it never goes unnoticed either.

## Where drift shows up

- **The daemon log:** a `WARN agent protocol drift` line with the message type, the reason, and
  the agent and tested versions.
- **The raw log:** a `protocol_drift` entry per report, with the task it came from.
- **The live test** (`MONISM_LIVE=1 cargo test -p monism-agents --test claude_live -- --ignored`)
  fails if the installed `claude` produced any drift. Run it after upgrading Claude Code.

Drift never reaches your brief: the task carries on, and it's a maintenance job, not your decision.

## Updating for a new Claude Code release

1. **Check what changed.** Run the live test. If it passes, the new release is compatible; you're
   done (optionally bump `TESTED_VERSION` after step 3).
2. **Re-record the fixtures** with the new CLI (each costs a fraction of a cent, cheapest model):

   ```sh
   F=crates/agents/tests/fixtures/claude
   scripts/record-claude-fixture.py $F/report.jsonl "Report status done with summary 'hello from probe'."
   scripts/record-claude-fixture.py $F/permission.jsonl \
     "Use the Bash tool to run exactly: touch monism-probe.txt   Then report status done with summary 'touched'." --tools Bash
   scripts/record-claude-fixture.py $F/two-turns.jsonl \
     "You are testing a protocol. Do not use tools. End this turn with status needs_decision, question 'Use tabs or spaces?', options ['tabs','spaces'], summary 'Need indentation choice'.|||Decision: spaces. Now end with status done and summary 'Using spaces'."
   ```

3. **Update the typed model.** `cargo update -p claude-codes` (or bump its version in the root
   `Cargo.toml`), then set `TESTED_VERSION` in `claude.rs` to the CLI version that release of
   `claude-codes` was tested against.
4. **Run `cargo test -p monism-agents`.** The contract test (`claude_contract.rs`) checks that:
   - every recorded line parses with the strict typed model;
   - `TESTED_VERSION` matches `claude-codes`;
   - the recordings came from that version.

   The unit tests check that every recorded line takes the typed path (no drift). The backend
   tests replay the new recordings through the real process plumbing.
5. **If `claude-codes` hasn't caught up yet**, nothing is broken: the tolerant reader keeps the
   daemon working and the drift stays visible. Either wait, or contribute the change upstream.
6. **If the change touches what monism uses** (a renamed `result` field, a new permission flow),
   update both paths in `claude.rs`: the typed mapping and the tolerant reader's field names. Add
   a fixture that shows the new shape.
7. **Run the live test again**; it should pass with no drift.

## Why not just read loosely

A loose reader (pick fields out of raw JSON) never fails, which is exactly the problem: when the
protocol moves, it silently reads `null` where a value used to be. Reading typed first makes every
change visible the moment it happens, with the version that caused it, while the fallback keeps the
daemon running until the model is updated.
