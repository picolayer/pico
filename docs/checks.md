# Checks

What `/check` looks for in the code: each part reviewed against every rule here, what's found
checked against the code, the real problems fixed. Add a rule as a line under its heading; say
what to look for, and why if it isn't obvious.

## Bugs

- Logic errors, races, leaks (listeners, timers, file descriptors never released), panics.
- Errors swallowed, or reported with the wrong code or message.
- Input from outside (a window over IPC, an HTTP request, config.toml) used unchecked, including
  lookups that can reach an object's prototype (use `Object.hasOwn`).
- React: stale closures, effects with wrong dependencies, memoized rows drawn again needlessly,
  focus lost or left in the wrong place.
- Labels wrapping buttons (a click on the label presses the button).
- Anything that breaks when the Mac sleeps, the hub restarts, or two copies run.

## Dead code and leftovers

- Unused exports, functions, props, parameters, types, dependencies.
- Catalog strings (`shared/i18n/en.ts`) no longer used.
- CSS rules matching nothing in the source.
- Leftovers from other frameworks (Radix's `data-state`, Next's `'use client'`), debug code,
  commented-out code, files committed by accident.

## Organization

- Code in the module it belongs to; files that do one thing.
- Duplication that a shared helper or component would remove.
- No hand-rolled copy of what a small, well-known library does well (keep what's small, complete
  and fits better than the library would).

## Comments

- Short, true, and about the code as it is: no history ("as the previous Pico did"), no
  narration of every case, no comment that's out of date.

## Best practice

- Rust: docs/rust.md; clippy clean; no blocking in async; no `unwrap` outside tests.
- TypeScript and React 19: derived state, keys, controlled inputs, `useEffectEvent` for events in
  effects; strict types, no `any`.
- Base UI and shadcn: use the component's own features (handles, `Field`, positioning) before
  writing one; Pico's changes to a shadcn component noted at its top.
- CSS: colours, sizes and corners from the theme's variables and rem (they follow the settings);
  one rule per thing; no `!important` without a reason.
- Settings rows: a label and a control, no descriptions.

## Accessibility and language

- Every control named for a screen reader; every word from the catalog; layout that turns
  around right to left.

## Tests

- Every bug fixed has a test that fails without the fix.
- No sleeps standing in for assertions; helpers shared, not copied between specs.

## Docs

- docs/architecture.md matches the code: new parts, moved parts, changed flows.
