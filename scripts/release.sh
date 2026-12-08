#!/usr/bin/env bash
# A release, from main: what's under "## [Unreleased]" in CHANGELOG.md becomes the version's
# section, the version goes into Cargo.toml, and the commit and its tag (vX) are pushed. The tag
# starts .github/workflows/release.yml: the GitHub release (that section as its notes), the Mac
# app as a signed and notarized .dmg, the daemon on its own (macOS, Linux), the Linux app, and the
# iPhone app on TestFlight.
#
#   scripts/release.sh                 the next alpha (0.1.0-alpha.11 → 0.1.0-alpha.12)
#   scripts/release.sh 0.1.0-alpha.13  that version
#   scripts/release.sh --dry-run       says what it would do, and the notes, and changes nothing
set -euo pipefail
cd "$(dirname "$0")/.."

dry=false
version=""
for arg in "$@"; do
  case "$arg" in
    --dry-run) dry=true ;;
    -h | --help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) version="${arg#v}" ;;
  esac
done

die() { echo "release: $*" >&2; exit 1; }

current=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
[[ -n "$current" ]] || die "no version in Cargo.toml"
if [[ -z "$version" ]]; then
  [[ "$current" =~ ^(.*-alpha\.)([0-9]+)$ ]] || die "$current isn't an alpha: name the version"
  version="${BASH_REMATCH[1]}$((BASH_REMATCH[2] + 1))"
fi
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || die "$version isn't a SemVer version"
tag="v$version"
date=$(date +%Y-%m-%d)

# The notes: what's under Unreleased, up to the next section or the links.
notes=$(awk '
  /^## \[Unreleased\]/ { on = 1; next }
  on && /^## \[/ { exit }
  on && /^\[[^]]+\]: / { exit }
  on { print }
' CHANGELOG.md | sed -e '/./,$!d')
[[ -n "${notes//[[:space:]]/}" ]] || die "nothing under ## [Unreleased] in CHANGELOG.md"

echo "release: $current → $version ($tag, $date)"
if $dry; then
  echo "--- notes ---"
  echo "$notes"
  exit 0
fi

[[ "$(git branch --show-current)" == main ]] || die "not on main"
[[ -z "$(git status --porcelain)" ]] || die "uncommitted changes: commit or stash them first"
git fetch -q origin main --tags
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] || die "main isn't origin/main: pull or push first"
! git rev-parse -q --verify "refs/tags/$tag" >/dev/null || die "$tag already exists"

# The changelog: a section for the version under an empty Unreleased, and its compare links.
prev=$(sed -n 's|^\[Unreleased\]: .*/compare/\(.*\)\.\.\.HEAD$|\1|p' CHANGELOG.md)
[[ -n "$prev" ]] || die "no [Unreleased] compare link at the bottom of CHANGELOG.md"
repo=$(sed -n 's|^\[Unreleased\]: \(.*\)/compare/.*$|\1|p' CHANGELOG.md)
awk -v v="$version" -v d="$date" -v tag="$tag" -v prev="$prev" -v repo="$repo" '
  /^## \[Unreleased\]$/ { print; print ""; print "## [" v "] - " d; next }
  /^\[Unreleased\]: / {
    print "[Unreleased]: " repo "/compare/" tag "...HEAD"
    print "[" v "]: " repo "/compare/" prev "..." tag
    next
  }
  { print }
' CHANGELOG.md > CHANGELOG.md.new && mv CHANGELOG.md.new CHANGELOG.md

# The version, for every crate and the desktop app; Cargo.lock follows.
sed -i.bak "s/^version = \"$current\"$/version = \"$version\"/" Cargo.toml && rm Cargo.toml.bak
cargo check -q --workspace

git add CHANGELOG.md Cargo.toml Cargo.lock
git commit -q -m "chore(release): $version"
git tag -a "$tag" -m "$tag"
git push -q origin main "$tag"

echo "release: pushed $tag; the release workflow is building it:"
echo "  gh run watch \$(gh run list --workflow release.yml -L 1 --json databaseId -q '.[0].databaseId')"
echo "  gh release view $tag"
