# How we write Rust here

Idiomatic Rust, not Java or another language in Rust's syntax, and none of the patterns that mark
code written to get past the compiler rather than to be right. The workspace lints in `Cargo.toml`
enforce what can be enforced; `cargo clippy --workspace --all-targets -- -D warnings` passes before
every commit.

## Ownership

- Borrow by default. Clone only where a second owner is really needed, never to quiet the borrow
  checker.
- Data read in many places is shared, not copied: `Arc<str>` for text in the protocol,
  `SharedString` in the UI. Cloning a ref-counted pointer is spelled `Arc::clone(&x)` so it reads as
  a count, not a copy (`clone_on_ref_ptr`).

## Shared state

- One owner per piece of state. Between threads, send messages (channels).
- A `Mutex` guards a small critical section and is never held across `.await`. `Arc<Mutex<_>>` is
  not a way to satisfy the compiler.
- Blocking work (SQLite, files, network calls in sync clients) runs on `spawn_blocking` or a thread
  of its own, never on the async executor.

## Errors

- `Result` everywhere. `anyhow` in binaries and glue; `thiserror` for errors a caller matches on.
- No `unwrap` outside tests (`unwrap_used`). `expect` only for a real invariant, with a message that
  says why it holds.
- No `unreachable!`/`panic!` for a case the types could rule out: change the types so it can't
  happen.

## Types

- Enums for states (`RowState::Sending | Failed | Kept`), not booleans and parallel `Option`s.
- No boolean or tuple parameter soup: a function taking several flags wants a type.
- No stringly typed data: map enums to strings with a `match`, not through a serializer.
- Newtypes where two values of the same primitive type could be confused.

## Not Java

- No `Manager`, `Service`, `Factory`, `Helper`, `Impl` names. Name things for what they are.
- No getters and setters for plain data: public fields, or a method that does something.
- A trait needs two implementations (a test double counts) or a real extension point. Generics over
  trait objects unless dispatch must be dynamic.
- No inheritance-shaped trait hierarchies, and no builder for a struct with three fields.

## GPUI

- Components talk through events (`EventEmitter` + `subscribe`), not stored boxed callbacks.
- Never update a window from inside its own update; emit an event and act after.
- Draw from cheap values (`SharedString`, shared `Arc`s); no allocation per row per frame that a
  shared value avoids.

## Unsafe, logging, comments

- `unsafe` is denied workspace-wide. A module that needs it says why in an `allow(unsafe_code,
  reason = …)` and puts a `SAFETY:` note on every block.
- `tracing`, not `println!`/`eprintln!` (`print_stdout` is denied).
- Comments say why, and what something means for the person using Pico; not what the next line
  does, and no narration.

## Tests

Every feature comes with behaviour tests (stories), end-to-end tests and budget checks with
benchmarks; see the README. `unwrap` is fine in tests and benchmarks: they should fail loudly.
