#!/usr/bin/env bash
# Launch packaged Versefolio with an isolated, seeded demo workspace (never personal app data).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="$(node -p "require('$ROOT/package.json').version")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/src-tauri/target}"
TARGET_APP="$ROOT/src-tauri/target/release/bundle/macos/Versefolio.app"
RELEASE_APP="$ROOT/release/$VERSION/Versefolio.app"
NESTED_APP="$ROOT/src-tauri/src-tauri/target/release/bundle/macos/Versefolio.app"
PROV="$ROOT/src-tauri/gen/build_provenance.json"
SYSTEM_APP="/Applications/Versefolio.app"

pick_newest_app() {
  local best="" t
  for t in "$@"; do
    [[ -d "$t" ]] || continue
    if [[ -z "$best" || "$t" -nt "$best" ]]; then best="$t"; fi
  done
  printf '%s' "$best"
}

app_bin_sha() {
  local app="$1"
  local bin="$app/Contents/MacOS/versefolio"
  [[ -x "$bin" ]] || return 1
  shasum -a 256 "$bin" | awk '{print $1}'
}

if [[ -n "${VERSEFOLIO_APP:-}" ]]; then
  APP="$VERSEFOLIO_APP"
else
  # Prefer sealed release copy when it matches the canonical target bundle (same binary).
  if [[ -d "$RELEASE_APP" && -d "$TARGET_APP" ]]; then
    REL_SHA="$(app_bin_sha "$RELEASE_APP" || true)"
    TGT_SHA="$(app_bin_sha "$TARGET_APP" || true)"
    if [[ -n "$REL_SHA" && "$REL_SHA" == "$TGT_SHA" ]]; then
      APP="$RELEASE_APP"
    else
      APP="$TARGET_APP"
      echo "NOTE: release/$VERSION/Versefolio.app differs from src-tauri/target bundle; using target build." >&2
      echo "  release sha: ${REL_SHA:-missing}" >&2
      echo "  target sha:  ${TGT_SHA:-missing}" >&2
    fi
  else
    APP="$(pick_newest_app "$TARGET_APP" "$RELEASE_APP" "$NESTED_APP")"
  fi
fi

DEMO_DIR="$ROOT/fixtures/demo-workspace/.app-data"
PERSONAL="$HOME/Library/Application Support/com.cloudbydefault.versefolio"
USE_CUSTOM_DATA=0
if [[ -n "${VERSEFOLIO_APP_DATA_DIR:-}" ]]; then
  USE_CUSTOM_DATA=1
  DATA_DIR="$VERSEFOLIO_APP_DATA_DIR"
fi

if [[ ! -d "$APP" ]]; then
  echo "ERROR: Packaged app not found at: $APP" >&2
  echo "Build with: cd $ROOT && npm run package:app:bundle" >&2
  exit 1
fi

APP_BIN="$APP/Contents/MacOS/versefolio"
if [[ -f "$PROV" && -f "$APP_BIN" ]]; then
  MAIN_SHA="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).frontend_main_sha256")"
  MARKER="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).frontend_ui_marker")"
  GIT="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).git_commit")"
  if ! rg -aq --fixed-strings "$MAIN_SHA" "$APP_BIN" 2>/dev/null && ! strings -a "$APP_BIN" 2>/dev/null | grep -F "$MAIN_SHA" >/dev/null; then
    echo "ERROR: Selected app does not embed the current frontend bundle hash from build provenance." >&2
    echo "  Expected main sha256: $MAIN_SHA" >&2
    echo "  App: $APP" >&2
    echo "  Rebuild: npm run package:macos:release" >&2
    exit 1
  fi
  if ! rg -aq --fixed-strings "$MARKER" "$APP_BIN" 2>/dev/null && ! strings -a "$APP_BIN" 2>/dev/null | grep -F "$MARKER" >/dev/null; then
    echo "ERROR: Selected app missing UI marker '$MARKER' (stale embedded frontend)." >&2
    exit 1
  fi
fi

if [[ -d "$SYSTEM_APP" && "$APP" != "$SYSTEM_APP" ]]; then
  SYS_BIN="$SYSTEM_APP/Contents/MacOS/versefolio"
  if [[ -x "$SYS_BIN" && -x "$APP_BIN" && "$SYS_BIN" -ot "$APP_BIN" ]]; then
    echo "NOTE: /Applications/Versefolio.app is older than the selected bundle. Do not launch from Applications unless you intend that copy." >&2
  fi
fi

if [[ "$USE_CUSTOM_DATA" -eq 0 ]]; then
  if [[ "$(cd "$DEMO_DIR" 2>/dev/null && pwd -P || true)" == "$(cd "$PERSONAL" 2>/dev/null && pwd -P || echo __none__)" ]]; then
    echo "ERROR: Demo directory would equal personal Application Support path." >&2
    exit 1
  fi
  DATA_DIR="$DEMO_DIR"
fi

if [[ "$(cd "$DATA_DIR" 2>/dev/null && pwd -P || true)" == "$(cd "$PERSONAL" 2>/dev/null && pwd -P || echo __none__)" ]]; then
  echo "ERROR: Refusing to use personal Application Support as VERSEFOLIO_APP_DATA_DIR." >&2
  exit 1
fi

mkdir -p "$DATA_DIR"
cd "$ROOT"
if [[ "$USE_CUSTOM_DATA" -eq 0 ]]; then
  cargo run --quiet --release --features dev-tools --bin seed_demo_workspace --manifest-path src-tauri/Cargo.toml -- \
    --data-dir "$DATA_DIR" \
    --resources-dir "$ROOT/src-tauri/resources"
elif [[ "${VERSEFOLIO_DEMO_RESEED:-}" == "1" ]]; then
  echo "ERROR: VERSEFOLIO_DEMO_RESEED=1 is not allowed when VERSEFOLIO_APP_DATA_DIR is set (would destroy acceptance fixtures)." >&2
  exit 1
fi

echo ""
echo "=== Versefolio demo launch ==="
if [[ -f "$PROV" ]]; then
  node -e "const p=require('$PROV'); console.log('Build provenance: git='+p.git_commit+' built='+p.build_timestamp_utc); console.log('Frontend: '+p.frontend_main_file+' sha256='+p.frontend_main_sha256); console.log('UI marker: '+p.frontend_ui_marker);"
fi
echo "Resolved VERSEFOLIO_APP_DATA_DIR: $DATA_DIR"
echo "Using app bundle: $(cd "$(dirname "$APP")" && pwd)/$(basename "$APP")"
echo "Executable: $APP_BIN"
echo "Executable sha256: $(app_bin_sha "$APP" || echo unknown)"
if [[ "$USE_CUSTOM_DATA" -eq 0 ]]; then
  echo "(Quit any running Versefolio using personal data before screenshots.)"
fi
echo ""

exec env VERSEFOLIO_APP_DATA_DIR="$DATA_DIR" "$APP_BIN"