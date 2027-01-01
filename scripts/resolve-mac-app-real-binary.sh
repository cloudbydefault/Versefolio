#!/usr/bin/env bash
# Print path to the Rust binary inside a .app (versefolio-real preferred).
set -euo pipefail
APP="${1:?Versefolio.app}"
MACOS="$APP/Contents/MacOS"
if [[ -f "$MACOS/versefolio-real" ]]; then
  echo "$MACOS/versefolio-real"
elif [[ -f "$MACOS/versefolio" ]]; then
  echo "$MACOS/versefolio"
else
  echo "ERROR: No versefolio binary under $MACOS" >&2
  exit 1
fi