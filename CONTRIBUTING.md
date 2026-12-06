# Contributing

## Every change: commit, changelog, push

Each change is its own commit, pushed right away (straight to `main` while pico is in alpha: no
branches or PRs), with a line under `## [Unreleased]` in
[CHANGELOG.md](CHANGELOG.md) (Added, Changed, Fixed, Removed, Security), written for the person
using pico, not about the code.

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

Signing uses certificates made for pico alone (never another app's), whose keys were made on
the maintainer's Mac and kept in `~/Library/Application Support/pico-signing/`. The workflow
reads them from these repository secrets; without them, the same builds run unsigned and iOS is
built and tested only:

| Secret | What it is |
| --- | --- |
| `APPLE_TEAM_ID` | The Apple developer team (`YT4AC6762J`) |
| `MAC_CERT_P12`, `MAC_CERT_PASSWORD` | The Developer ID Application certificate and its key, as a base64 `.p12` |
| `MAC_SIGNING_IDENTITY` | Its name: `Developer ID Application: … (YT4AC6762J)` |
| `IOS_DIST_P12`, `IOS_DIST_PASSWORD` | The Apple Distribution certificate and its key, as a base64 `.p12` |
| `IOS_PROFILE` | The App Store Connect provisioning profile for `com.picolayer.Pico`, base64 |
| `IOS_ALERTS_PROFILE` | The same for its notification extension, `com.picolayer.Pico.alerts`, base64 |
| `ASC_KEY_ID`, `ASC_ISSUER_ID`, `ASC_KEY_P8` | The App Store Connect API key "pico CI" (App Manager): notarizing and TestFlight |
| `KEYCHAIN_PASSWORD` | Any random string, for the run's own keychain |

The iPhone app has notifications (push, and time-sensitive), so its App ID (`com.picolayer.Pico`)
has the Push Notifications and Time Sensitive Notifications capabilities, and the App Store
profile is made (or made again) after they're on. Notifications themselves need no secret in CI:
each Mac signs its own with a push key (Keys → Apple Push Notifications service, topic-specific
for `com.picolayer.Pico`; Production for TestFlight builds, Sandbox for builds from Xcode), kept
with `pico push key AuthKey_<key id>.p8 --team <team id> [--sandbox]`.

Urgent ones ring with AlarmKit, from a notification extension (`com.picolayer.Pico.alerts`): Xcode
makes its App ID when it first signs it for your iPhone; for TestFlight, make it an App ID and an
App Store profile of its own (`IOS_ALERTS_PROFILE`). AlarmKit needs no capability.

Critical alerts (sound on silent and in Do Not Disturb) need Apple's approval:

1. Ask for the entitlement for `com.picolayer.Pico` at
   <https://developer.apple.com/contact/request/notifications-critical-alerts-entitlement/>: an
   on-call app for engineers, which alerts its user when production or customers are hurting
   (incidents from monitoring, the team's on-call channel), only for what the user chose, with
   their consent, as PagerDuty and Opsgenie do. Answers take weeks; ask again if none comes.
2. Once granted, turn it on in the App ID (Certificates, Identifiers & Profiles → Identifiers →
   `com.picolayer.Pico` → Additional Capabilities → Critical Alerts) and make the App Store profile
   again (`IOS_PROFILE`).
3. Set `PICO_CRITICAL_ALERTS: "YES"` in `phone/project.yml` and run `xcodegen`: the app is signed
   with `PicoCritical.entitlements` and asks for critical alerts (once, even where notifications
   were allowed before). Before then, a build with it on can't be signed.

