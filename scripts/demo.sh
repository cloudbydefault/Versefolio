#!/usr/bin/env bash
# Launch packaged Versefolio with an isolated, seeded demo workspace (never personal app data).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NESTED_APP="$ROOT/src-tauri/src-tauri/target/release/bundle/macos/Versefolio.app"
TARGET_APP="$ROOT/src-tauri/target/release/bundle/macos/Versefolio.app"
RELEASE_APP="$ROOT/release/$(node -p "require('./package.json').version")/Versefolio.app"
pick_newest_app() {
  local best="" t
  for t in "$@"; do
    [[ -d "$t" ]] || continue
    if [[ -z "$best" || "$t" -nt "$best" ]]; then best="$t"; fi
  done
  printf '%s' "$best"
}
if [[ -n "${VERSEFOLIO_APP:-}" ]]; then
  APP="$VERSEFOLIO_APP"
else
  APP="$(pick_newest_app "$NESTED_APP" "$TARGET_APP" "$RELEASE_APP")"
fi
DEMO_DIR="$ROOT/fixtures/demo-workspace/.app-data"
PERSONAL="$HOME/Library/Application Support/com.cloudbydefault.versefolio"

if [[ ! -d "$APP" ]]; then
  echo "ERROR: Packaged app not found at: $APP" >&2
  echo "Build with: CARGO_TARGET_DIR=src-tauri/target npm run package:app:bundle" >&2
  exit 1
fi

CANONICAL_APP="$(pick_newest_app "$NESTED_APP" "$TARGET_APP")"
DIST_STAMP="$ROOT/dist/index.html"
APP_BIN="$APP/Contents/MacOS/versefolio"
if [[ -f "$DIST_STAMP" && -f "$APP_BIN" && "$DIST_STAMP" -nt "$APP_BIN" ]]; then
  echo "WARNING: dist/ is newer than the selected app binary — rebuild before GUI review:" >&2
  echo "  CARGO_TARGET_DIR=src-tauri/target npm run package:app:bundle" >&2
fi
if [[ -d "$CANONICAL_APP" && "$APP" != "$CANONICAL_APP" ]]; then
  echo "NOTE: Canonical bundle path is: $CANONICAL_APP (currently using $APP)" >&2
fi

if [[ "$(cd "$DEMO_DIR" 2>/dev/null && pwd -P || true)" == "$(cd "$PERSONAL" 2>/dev/null && pwd -P || echo __none__)" ]]; then
  echo "ERROR: Demo directory would equal personal Application Support path." >&2
  exit 1
fi

mkdir -p "$DEMO_DIR"
cd "$ROOT"
cargo run --quiet --release --features dev-tools --bin seed_demo_workspace --manifest-path src-tauri/Cargo.toml -- \
  --data-dir "$DEMO_DIR" \
  --resources-dir "$ROOT/src-tauri/resources"

echo ""
echo "Resolved VERSEFOLIO_APP_DATA_DIR: $DEMO_DIR"
echo "Using app bundle: $APP"
echo "Launching: $APP/Contents/MacOS/versefolio"
echo "(Quit any running Versefolio using personal data before screenshots.)"
echo ""

exec env VERSEFOLIO_APP_DATA_DIR="$DEMO_DIR" "$APP/Contents/MacOS/versefolio"