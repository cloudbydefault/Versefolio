#!/usr/bin/env bash
# Launch Versefolio with isolated app data (does not touch your default workspace).
set -euo pipefail
DEMO_DATA="${1:-$(mktemp -d -t versefolio-demo-data)}"
mkdir -p "$DEMO_DATA"
export VERSEFOLIO_APP_DATA_DIR="$DEMO_DATA"
echo "Using isolated app data: $DEMO_DATA"
echo "Populate demo Spaces per README.md in this folder before screenshots."
APP="${VERSEFOLIO_APP:-../../release/0.4.0-beta.1/Versefolio.app}"
if [[ -d "$APP" ]]; then
  env VERSEFOLIO_APP_DATA_DIR="$DEMO_DATA" open -a "$APP" --args
else
  echo "Build or set VERSEFOLIO_APP to the .app path; or run: npm run tauri dev" >&2
  exit 1
fi