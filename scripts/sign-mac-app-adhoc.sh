#!/usr/bin/env bash
# Adhoc-seal a .app for updater archives (supports isolated launcher wrapper layout).
set -euo pipefail
APP="${1:?Versefolio.app}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
python3 "$ROOT/scripts/bundled-databases.py" --app "$APP"
MACOS="$APP/Contents/MacOS"
if [[ -f "$MACOS/versefolio-real" && -x "$MACOS/versefolio" ]]; then
  codesign --force --sign - --timestamp=none "$MACOS/versefolio-real"
  codesign --force --sign - --timestamp=none "$MACOS/versefolio"
elif [[ -x "$MACOS/versefolio" ]]; then
  codesign --force --sign - --timestamp=none "$MACOS/versefolio"
else
  echo "ERROR: Missing MacOS executable in $APP" >&2
  exit 1
fi
codesign --force --sign - --timestamp=none "$APP"