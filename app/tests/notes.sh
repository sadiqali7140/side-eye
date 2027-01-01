#!/usr/bin/env bash
# Prints what CHANGELOG.md says about one version, and fails if it says nothing.
set -euo pipefail
notes=$(tr -d '\r' <"$(dirname "$0")/../../CHANGELOG.md" | awk -v v="## $1" '$0 == v { on = 1; next } /^## / { on = 0 } on' | sed -e '/./,$!d')
[[ -n $notes ]] || { echo "::error::CHANGELOG.md has nothing under \"## $1\"" >&2; exit 1; }
printf '%s\n' "$notes"
