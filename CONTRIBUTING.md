# Contributing

## Every change: commit, changelog, push

Each change is its own commit, pushed right away (straight to `main` while monism is in alpha: no
branches or PRs), with a line under `## [Unreleased]` in
[CHANGELOG.md](CHANGELOG.md) (Added, Changed, Fixed, Removed, Security), written for the person
using monism, not about the code.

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
