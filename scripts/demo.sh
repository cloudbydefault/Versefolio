#!/usr/bin/env bash
# Launch packaged Versefolio with an isolated, seeded demo workspace (never personal app data).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_APP="$ROOT/src-tauri/target/release/bundle/macos/Versefolio.app"
RELEASE_APP="$ROOT/release/0.4.0-beta.1/Versefolio.app"
if [[ -n "${VERSEFOLIO_APP:-}" ]]; then
  APP="$VERSEFOLIO_APP"
elif [[ -d "$TARGET_APP" && -d "$RELEASE_APP" ]]; then
  if [[ "$TARGET_APP" -nt "$RELEASE_APP" ]]; then APP="$TARGET_APP"; else APP="$RELEASE_APP"; fi
elif [[ -d "$TARGET_APP" ]]; then
  APP="$TARGET_APP"
else
  APP="$RELEASE_APP"
fi
DEMO_DIR="$ROOT/fixtures/demo-workspace/.app-data"
PERSONAL="$HOME/Library/Application Support/com.cloudbydefault.versefolio"

if [[ ! -d "$APP" ]]; then
  echo "ERROR: Packaged app not found at: $APP" >&2
  echo "Build with: npm run package:app" >&2
  exit 1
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