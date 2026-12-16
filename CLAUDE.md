# Working on Pico

- **The spec** is [docs/model.md](docs/model.md). **How we write Rust** is [docs/rust.md](docs/rust.md): read it
  before changing code.
- **One feature at a time.** Build it, hand it over runnable with how to try it, and change it until the user is
  satisfied; only then propose the next. Don't start the next feature unasked.
- **Every feature ships with** behaviour tests (stories), end-to-end tests, and budget checks with benchmarks.
- **Before every commit:** for the hub, `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, and `cargo budgets` when it changed; for the app (`desktop/`), `bun run format`
  (oxfmt), `bun run typecheck`, `bun run lint` (oxlint, and a check that everything is formatted), `bun run test`
  and `bun run e2e`. Not `bun run profile`: that's for releases only.
- **Before every release:** ask the user to confirm first (the profiles show on screen for about two minutes),
  then `scripts/release-check` (docs/releasing.md): every check, the budgets and the profiles,
  against the last release's numbers. Anything slower, or a broken budget, is fixed before the release.
- **No forks of dependencies.** When a library can't do something, say so and offer a choice.
- **UI components** are shadcn (`base-mira`: Base UI, Tailwind) in `desktop/src/renderer/components/ui`: our
  code, themed by Pico's CSS variables. Add with `bunx shadcn@latest add`, then adjust; build our own only what
  shadcn doesn't have.
- **Commits:** Conventional Commits, a CHANGELOG entry, and every request in docs/requests.md, ticked when done.
- **The previous app** (`~/Developer/pico`) is the reference for what worked: port its good behaviour, don't lose it.
