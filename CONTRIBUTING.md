# Contributing

## Every change: commit, changelog, push

Each change is its own commit, pushed right away (straight to `main` while Pico is in alpha: no
branches or PRs), with a line under `## [Unreleased]` in
[CHANGELOG.md](CHANGELOG.md) (Added, Changed, Fixed, Removed, Security), written for the person
using Pico, not about the code.

## Features, on the Mac and the iPhone

[docs/features.md](docs/features.md) lists every feature and where it's built: the daemon's
route, the Mac app, the iPhone app. A change that adds or changes a feature updates its row in
the same commit; a feature built on one side only says why the other doesn't have it (or that
it's still to come). A new daemon route gets a row in its Routes table: the panel's tests
(`ui/src/lib/features.test.ts`) fail until it has one, and when the Mac or the iPhone calls a
route the table doesn't mark for it.

The iPhone app's tests (`phone/`, in Xcode or `xcodebuild test -scheme Pico`):

- `PicoTests`: the wire (the daemon's JSON), the model's actions on made-up data, and the
  pictures: `SnapshotTests` draws each screen in light and dark and compares it with
  `PicoTests/__Snapshots__` (recorded on the simulator named in `__Snapshots__/DEVICE`; on any
  other they're drawn but not compared). A picture that changed on purpose is recorded again
  with `TEST_RUNNER_PICO_RECORD_SNAPSHOTS=1 xcodebuild test …`; look at each one before you
  commit it.
- `PicoUITests`: the app on a simulated iPhone with made-up data (`-sample-data`), tapping through
  every screen; screenshots of each step stay in the test results.

## Commits

[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```
<type>(<scope>): <what changed, lowercase, no full stop>

<why, and what someone reading it later needs to know>
```

- Types: `feat` (something new for the user), `fix`, `docs`, `refactor`, `perf`, `test`,
  `build`, `ci`, `chore`, `style` (formatting only). `!` after the type, or a
  `BREAKING CHANGE:` footer, for a change that breaks the API, the CLI or saved data.
- Scopes, when one fits: `daemon`, `core`, `lead`, `store`, `slack`, `agents`, `protocol`, `ui`,
  `island`, `desktop`, `phone`, `cards`, `decisions`, `release`.

## Versions

[Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html), started at `0.1.0-alpha.1`.
While in alpha, every release is the next `0.1.0-alpha.N`; after that, `feat` raises the minor
version, `fix` the patch, and a breaking change the minor (the major, from 1.0.0 on).

The version lives in `Cargo.toml` (`[workspace.package] version`, shared by every crate and the
desktop app). The iPhone app keeps `MARKETING_VERSION` to plain numbers (`0.1.0`, as Apple
requires) and counts builds in `CURRENT_PROJECT_VERSION`.

## Releasing

1. Move what's under `## [Unreleased]` into `## [x.y.z] - YYYY-MM-DD`, and add its compare link
   at the bottom.
2. Set the version in `Cargo.toml` (and refresh `Cargo.lock` with `cargo check`).
3. Commit as `chore(release): x.y.z`, tag it `vx.y.z`, push the commit and the tag.
4. Make the GitHub release from the tag with that section as its notes (`--prerelease` for an
   alpha): `gh release create vx.y.z --prerelease --title vx.y.z --notes-file <section>`.

## CI and release builds

- `.github/workflows/ci.yml`, on every push to `main` and every PR, on Linux: Rust format,
  clippy and tests; the panel's generated API types; svelte-check and the panel's tests; the
  desktop app compiling on Linux; end-to-end tests in Chromium and WebKit.
- `.github/workflows/release.yml`, on a `v*` tag (or run by hand for a pushed tag): the GitHub
  release from this changelog, the macOS app (`.dmg`) and daemon, the Linux daemon and app
  (`.deb`, AppImage), and the iPhone app on TestFlight. Mac minutes cost about ten times Linux
  ones, so the Mac and iOS builds run only here.

Signing uses certificates made for Pico alone (never another app's), whose keys were made on
the maintainer's Mac and kept in `~/Library/Application Support/pico-signing/`. The workflow
reads them from these repository secrets; without them, the same builds run unsigned and iOS is
built and tested only:

| Secret | What it is |
| --- | --- |
| `APPLE_TEAM_ID` | The Apple developer team (`YT4AC6762J`) |
| `MAC_CERT_P12`, `MAC_CERT_PASSWORD` | The Developer ID Application certificate and its key, as a base64 `.p12` |
| `MAC_SIGNING_IDENTITY` | Its name: `Developer ID Application: … (YT4AC6762J)` |
| `IOS_DIST_P12`, `IOS_DIST_PASSWORD` | The Apple Distribution certificate and its key, as a base64 `.p12` |
| `IOS_PROFILE` | The App Store profile for `com.picolayer.Pico` ("Pico App Store"), base64 |
| `IOS_ACTIVITY_PROFILE` | The one for its Live Activity and controls, `com.picolayer.Pico.Activity` ("Pico Activity App Store"), base64 |
| `IOS_CAMERA_PROFILE` | The one for its camera on the lock screen, `com.picolayer.Pico.Camera` ("Pico Camera App Store"), base64 |
| `ASC_KEY_ID`, `ASC_ISSUER_ID`, `ASC_KEY_P8` | The App Store Connect API key "Pico CI" (Admin): notarizing and TestFlight |
| `KEYCHAIN_PASSWORD` | Any random string, for the run's own keychain |

The iPhone app has notifications (push, and time-sensitive), so its App ID (`com.picolayer.Pico`)
has the Push Notifications and Time Sensitive Notifications capabilities, and the App Store
profiles are made (or made again) after they're on. `bun phone/scripts/apple-setup.ts --key-id
<id> --issuer <issuer id> [--github]` does all of it with the "Pico CI" key (its `.p8` in
`pico-signing/`): the app ids, the Apple Distribution certificate from `pico-signing`'s own key
(into the login keychain too), both profiles, and with `--github` the secrets above. Run it again
any time; it makes only what's missing. The App Store Connect app itself can only be made on the
website (Apps → + → New App, bundle id `com.picolayer.Pico`, SKU `pico`).

A build goes to TestFlight from the release workflow on a tag, or from a Mac with the same script:
`cd phone && TEAM_ID=YT4AC6762J APP_PROFILE="Pico App Store" ACTIVITY_PROFILE="Pico Activity App
Store" CAMERA_PROFILE="Pico Camera App Store" ASC_KEY_ID=… ASC_ISSUER_ID=… ASC_KEY_PATH=…
VERSION=0.1.0 sh scripts/testflight.sh`. Build
numbers are the time (UTC), so either way the next one is bigger.

Notifications and the Dynamic Island need no secret in CI: each Mac signs its own pushes with a
push key (Keys → Apple Push Notifications service, topic-specific), kept with
`pico push key AuthKey_<key id>.p8 --team <team id> [--sandbox]`: a Production one for
`com.picolayer.Pico` (TestFlight, the App Store), a Sandbox one for `com.picolayer.Pico.dev`.

A developer build (Debug, from Xcode) is its own app, **Pico Dev** (`com.picolayer.Pico.dev`, its
Live Activity `com.picolayer.Pico.dev.Activity`, the blueprint icon), so it sits beside the one
from TestFlight. It links to the Mac as a phone of its own ("iPhone (Pico Dev)") and tells the Mac
its bundle id, which its notifications and island are addressed to. Both answer `pico://` links;
scan the Mac's code from inside the app you mean.

