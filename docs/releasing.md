# Releasing

What it takes for a release of Pico to reach the apps already installed. Nothing here has been
done yet: the first release does the "Once" part.

## How updates work

The app looks at a **feed**, `latest.json`, when you choose Check for Updates… and every few hours
while `[updates] automatic` is on (the default). It says:

```json
{
  "version": "0.2.0",
  "notes": "What's new, in Markdown",
  "platforms": {
    "macos-aarch64": {
      "url": "https://…/Pico-Next-0.2.0-macos-aarch64.zip",
      "signature": "untrusted comment: …"
    }
  }
}
```

When the version is newer than the app's, the app downloads this Mac's zip and installs it only
if all of these hold:

- the zip is signed with the release key whose public half is built into the app (`KEY` in
  `crates/update/src/lib.rs`, minisign format);
- the app inside has the same bundle id (`com.picolayer.pico-next`);
- the app inside is the version the feed announced (so an old signed build can't be passed off as
  a new one).

Restart to Update then puts it in place of the running app, keeping the old one until the new one
is in, and starts it. A new app finding the hub of another version still running asks it to stop
and starts its own.

## Once, with the first release

1. Make the release key, with a password you keep:

   ```sh
   PICO_RELEASE_PASSWORD=… cargo run -p pico-release -- keygen ~/.config/pico-next/release.key
   ```

   It prints the public key. The secret key and its password go into the password manager and,
   for CI, into secrets. **Keep them for good**: installed apps trust only this key, so a lost key
   means no more updates for them.
2. In `crates/update/src/lib.rs`, set `KEY` to the public key and `FEED` to where `latest.json`
   will always be, e.g. `https://github.com/<owner>/<repo>/releases/latest/download/latest.json`.
   GitHub's `latest` skips releases marked as pre-releases, so alphas are published as ordinary
   releases.
3. A Developer ID Application certificate for signing, and an App Store Connect API key for
   notarizing, both made for Pico itself.

## Each release

1. The version in `Cargo.toml` (SemVer; alphas as `0.2.0-alpha.1`), and its section in
   `CHANGELOG.md`.
2. Build and sign the app with Pico's own Developer ID, then notarize it and staple the ticket:

   ```sh
   APPLE_SIGNING_IDENTITY="Developer ID Application: …" script/bundle
   ditto -c -k --keepParent "target/Pico Next.app" target/notarize.zip
   xcrun notarytool submit target/notarize.zip --key … --key-id … --issuer … --wait
   xcrun stapler staple "target/Pico Next.app"
   ```

3. Package it as an update: the zip, its signature, and `latest.json` pointing at where the
   release's files will be:

   ```sh
   PICO_RELEASE_PASSWORD=… cargo run -p pico-release -- package "target/Pico Next.app" \
     --base-url https://github.com/<owner>/<repo>/releases/download/v0.2.0 \
     --key ~/.config/pico-next/release.key --notes notes.md
   ```

4. Publish the release with the zip and its `.minisig` attached, `latest.json` last: once it's
   there, apps start updating.

## Before there are releases

`script/try-update` goes through the whole update on this Mac: it builds this version as the
installed app and the next patch version as a release, signs it with a throwaway key, serves it on
`127.0.0.1:7699`, and starts the app pointed there (`PICO_UPDATE_FEED`, `PICO_UPDATE_KEY`). Choose
Check for Updates… (or wait half a minute), then Restart to Update. Run `script/bundle` afterwards
to go back.
