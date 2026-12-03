# monism

One lead agent you talk to. It hands work to worker agents (Claude Code today), watches them,
and shows you a short **brief** plus the **decisions** it needs from you, never transcripts.

Design and decisions: [docs/design.md](docs/design.md).

## Run it

```sh
cargo build --release
./target/release/monism serve            # the daemon: lead loop, workers, HTTP API on 127.0.0.1:7517
./target/release/monism say "in ~/code/ingest: the retry test is flaky, fix it"
./target/release/monism brief            # what needs you, in progress, done (with proof), blocked
./target/release/monism answer d1 retry  # or: answer d1 1; --scope standing to never be asked again
./target/release/monism stop             # kill switch: stops every worker now
```

The lead uses the Claude Messages API (`claude-opus-5-5`) with `ANTHROPIC_API_KEY` (or
`ANTHROPIC_AUTH_TOKEN`, or an `ant auth login` profile). Without credentials, or with
`serve --offline`, it runs without a model and only understands `in <path>: <instructions>`.
Workers run `claude` headless with your own Claude Code login.

Files live in `$MONISM_HOME` (default `~/Library/Application Support/monism`): `monism.db`
(Turso), `token` (API token, 0600) and an optional `monism.toml`:

```toml
silence_minutes = 20      # a quiet worker raises a card after this long
p1_batch_minutes = 2      # P1 notifications this close together go out as one
default_repo = "/Users/me/code"

[worker]
model = "sonnet"                          # passed to claude --model
setting_sources = "project"               # skip your user settings and hooks for workers
allowed_tools = ["Bash(cargo test:*)"]    # never asked about these

[autonomy]                                # what the lead may approve alone
allow_tools = ["Read", "Glob", "Grep"]
allow_commands = ["git status", "git diff", "cargo test"]
```

## Layout

| Crate | What it is |
|---|---|
| `crates/protocol` | Shared types: signals, tasks, decisions, reports, the brief, the HTTP API |
| `crates/store` | All SQL and the Turso connection: raw log, signals, tasks, decision log; atomic, cancel-safe writes |
| `crates/agents` | The agent SDK: `Backend`/`Session`/`Events`, the Claude Code backend; with `testkit`, a scripted backend and `fake-claude` |
| `crates/core` | The lead: intake, triage, queue, handlers, the lead model, brief, notifications; with `testkit`, the `World` harness |
| `crates/daemon` | The HTTP API, the lead loop task and the `monism` CLI |

## Tests

```sh
cargo test --workspace          # everything below except live tests; ~1 s
cargo insta review              # after a change to what the brief or the lead's context looks like
MONISM_LIVE=1 cargo test -p monism-agents --test claude_live -- --ignored   # real claude CLI, cheapest model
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
   scripted model and workers; also runs the `monism` binary against it.
4. **The Claude backend** (`crates/agents/tests/claude_backend.rs`): the real backend spawning
   `fake-claude`, which replays transcripts recorded from the real CLI
   (`crates/agents/tests/fixtures/claude/`) and checks what we send back.
5. **Protocol contract** (`claude_contract.rs`): every recorded CLI line must parse with the strict
   `claude-codes` types, and the pinned `TESTED_VERSION` must match them. At runtime monism reads
   Claude Code's output typed first and falls back to a tolerant reader only for lines the typed
   model can't read, reporting each as drift. [docs/claude-protocol.md](docs/claude-protocol.md)
   is the update process for a new Claude Code release.
6. **Live** (`claude_live.rs`, ignored by default): the real `claude` CLI, cheapest model, no tools.
   Fails if the installed CLI produced any drift: run it after upgrading Claude Code.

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
