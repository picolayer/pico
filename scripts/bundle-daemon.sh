#!/bin/sh
# The daemon, built for the app to carry (Tauri's beforeBuildCommand runs this): `pico` built as
# the app is (debug for `tauri build --debug`, release otherwise) and put where tauri.conf.json's
# bundle.macOS.files takes it from, so the app has it at Contents/MacOS/pico. With
# APPLE_SIGNING_IDENTITY set (a release), it's signed with the hardened runtime first, as
# notarizing wants of every program in the app.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
if [ "${TAURI_ENV_DEBUG:-false}" = true ]; then
  cargo build -p pico-daemon --bin pico
  built=target/debug/pico
else
  cargo build --release --locked -p pico-daemon --bin pico
  built=target/release/pico
fi
mkdir -p ui/src-tauri/binaries
cp "$built" ui/src-tauri/binaries/pico
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  codesign --force --options runtime --timestamp --sign "$APPLE_SIGNING_IDENTITY" ui/src-tauri/binaries/pico
fi
echo "bundle-daemon: $built → ui/src-tauri/binaries/pico"
