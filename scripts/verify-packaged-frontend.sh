#!/usr/bin/env bash
# Fail if the sealed .app binary does not embed the current frontend provenance.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-$ROOT/src-tauri/target/release/bundle/macos/Versefolio.app}"
PROV="${2:-$ROOT/src-tauri/gen/build_provenance.json}"
BIN="$APP/Contents/MacOS/versefolio"

if [[ ! -f "$PROV" ]]; then
  echo "ERROR: Missing $PROV — run npm run build" >&2
  exit 1
fi
if [[ ! -x "$BIN" ]]; then
  echo "ERROR: Missing executable: $BIN" >&2
  exit 1
fi

MAIN_SHA="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).frontend_main_sha256")"
MARKER="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).frontend_ui_marker")"
GIT="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).git_commit")"
STAMP="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).build_timestamp_utc")"

if [[ "$MAIN_SHA" == "unknown" || -z "$MAIN_SHA" ]]; then
  echo "ERROR: build provenance was not regenerated (frontend_main_sha256=unknown)" >&2
  exit 1
fi

embedded() {
  local needle="$1"
  if rg -aq --fixed-strings "$needle" "$BIN" >/dev/null 2>&1; then
    return 0
  fi
  strings -a "$BIN" 2>/dev/null | grep -F "$needle" >/dev/null
}

# Provenance JSON is compiled into the binary; main bundle hash must appear there.
if ! embedded "$MAIN_SHA"; then
  echo "ERROR: Packaged binary does not embed frontend_main_sha256 from $PROV" >&2
  echo "  Expected hash: $MAIN_SHA" >&2
  echo "  App: $APP" >&2
  echo "  Rebuild with: npm run package:app:bundle (forces versefolio crate rebuild)" >&2
  exit 1
fi

if ! embedded "$MARKER"; then
  echo "ERROR: Packaged binary missing UI marker '$MARKER' (stale embedded frontend)" >&2
  exit 1
fi
if ! embedded "$GIT" || ! embedded "$STAMP"; then
  echo "ERROR: Packaged binary does not match the recorded commit and build timestamp" >&2
  exit 1
fi

echo "OK packaged frontend: marker=$MARKER git=${GIT:0:12} main_sha=${MAIN_SHA:0:12}…"
echo "  $BIN"