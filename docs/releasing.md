# Releasing

Nothing is released yet. When the first release comes, this is the plan for the desktop app
(`desktop/`, Electron):

1. **Signing:** a Developer ID Application certificate made for Pico itself (never one found on
   this Mac for another app), and an App Store Connect API key for notarizing.
   `desktop/electron-builder.yml` gets the identity, the hardened runtime and notarization;
   `scripts/bundle` stays ad hoc for local builds.
2. **Updates:** electron-updater with GitHub Releases: electron-builder publishes the app (zip and
   dmg) and `latest-mac.yml`; the app checks on Check for Updates… and every few hours while
   `[updates] automatic` is on, downloads in the background, and installs on Restart to Update.
   macOS only updates signed apps, so this needs step 1.
3. **The hub** ships inside the app (`Contents/Resources/pico-hub`). An updated app finding the
   hub of another version running asks it to stop (`POST /v1/stop`) and starts its own.
4. **Each release:** the version in `desktop/package.json` and `Cargo.toml` (SemVer; alphas as
   `0.2.0-alpha.1`), its section in `CHANGELOG.md`, then build, sign, notarize and publish.
