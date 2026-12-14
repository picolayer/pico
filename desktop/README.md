# Pico

Pico's desktop app, in Electron and React, over the Rust hub (`crates/hub`): the spotlight
panel, the window and the island (one at a time, Settings → View), Settings, the Dock and menu
bar icons, the menus, the hotkey, themes and `config.toml`.
It replaced a GPUI build of the same app ([docs/compare.md](../docs/compare.md)).

- `src/main`: the main process. It starts or finds the hub, holds its token, follows its
  stream, and relays to the windows. It also owns the windows, menus, hotkey and config watching.
  Each view is a surface (`surface.ts`): `spotlight.ts`, `window.ts`, `island.ts`.
- `native/screens.swift`: `pico-screens`, which tells the island where the notch is (Electron
  can't). `bun run build` builds it into `../target/native` (it needs Xcode's command line tools);
  the bundle carries it beside the hub.
- `src/preload`: what a window may ask for (`window.pico`, see `src/shared/api.ts`).
- `src/renderer`: the panel, the window, the island and Settings, in React; the inbox they share
  is `inbox/`. Controls are shadcn's, in the `base-mira`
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
bun run profile        # on screen, against the budgets in docs/model.md: the island opening and
                       # closing, the inbox in each view, Settings; every frame from Chromium's
                       # trace (PICO_RECORD=file.mkv also records the notch; PICO_CHROMIUM passes
                       # Chromium switches to try); bun profile/compare.ts compares the numbers
                       # with the last release's (../scripts/release-check does it all)
bun run bundle         # dist/mac-arm64/Pico.app, signed with the Developer ID
```

`PICO_DIR` runs it over another data folder, its windows' own data included (and
`PICO_HUB_PORT` its hub on another port);
`PICO_TEST=1` hides its windows and leaves the hotkey, Dock and menu bar alone, and in it
`PICO_NOTCH=185x32` gives the main screen a notch. `scripts/bundle` signs it with Pico's
Developer ID (the one Pico Legacy is signed with), by its SHA-1, hardened; `PICO_SIGN_ID` names
another.
