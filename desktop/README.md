# Pico React

Pico's desktop app, in Electron and React, over the Rust hub (`crates/hub`): the spotlight
panel, Settings, the Dock and menu bar icons, the menus, the hotkey, themes and `config.toml`.
It replaced a GPUI build of the same app ([docs/compare.md](../docs/compare.md)).

- `src/main`: the main process. It starts or finds the hub, holds its token, follows its
  stream, and relays to the windows. It also owns the windows, menus, hotkey and config watching.
- `src/preload`: what a window may ask for (`window.pico`, see `src/shared/api.ts`).
- `src/renderer`: the panel and Settings, in React. Controls are shadcn's, in the `base-mira`
  style on Base UI, with Tailwind (`src/renderer/components/ui`: our code now, edit freely; add
  more with `bunx shadcn@latest add <name>`). The look is CSS variables: Pico's themes, font and
  corners set them, and shadcn's tokens are made from them (`src/shared/look.ts`).
- `src/shared`: what both sides use, with no Electron in it: the protocol, config rules,
  editing `config.toml` while keeping its comments, themes, the look, and the panel's state.

```sh
bun install
bun run dev            # the app, reloading as you edit
bun run format         # format the code (oxfmt: .oxfmtrc.json)
bun run lint           # oxlint, and a check that everything is formatted
bun run test           # unit tests (Vitest)
bun run e2e            # the real app, windows hidden, against a hub of its own (Playwright)
bun run bundle         # dist/mac-arm64/Pico React.app, signed ad hoc
```

`PICO_DIR` runs it over another data folder (and `PICO_HUB_PORT` its hub on another port);
`PICO_TEST=1` hides its windows and leaves the hotkey, Dock and menu bar alone. Never signed
with a certificate found on this Mac: `scripts/bundle` signs ad hoc.
