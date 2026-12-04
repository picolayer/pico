#!/usr/bin/env bash
# The notes for a release: its section of CHANGELOG.md, without its heading.
#   scripts/release-notes.sh 0.1.0-alpha.11
set -euo pipefail
version="${1#v}"
awk -v v="$version" '
  /^## \[/ { if (on) exit; on = index($0, "## [" v "]") == 1; next }
  /^\[[^]]+\]: / { if (on) exit }
  on { print }
' "$(dirname "$0")/../CHANGELOG.md" | sed -e '/./,$!d'
