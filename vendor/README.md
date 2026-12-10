# Patched libraries

Copies of libraries with a change Pico needs that their own settings don't allow. Each is used
through `[patch.crates-io]` in the root `Cargo.toml`, and is excluded from the workspace, so our
lints and tests don't run on it. Keep the changes small and listed here; when a library releases
a version with a way to set the thing, drop its copy and the patch.

## gpui-base 0.13.0

- `src/input/base/blink_cursor.rs`: the text caret is 2 points wide instead of 1 (its width is a
  private constant). Marked `// Pico:`.

To update: copy the new version from `~/.cargo/registry/src/*/gpui-base-<version>/` over
`vendor/gpui-base`, make the change again (search for `Pico:` in the old copy), and set the
version in the root `Cargo.toml` if it moved.
