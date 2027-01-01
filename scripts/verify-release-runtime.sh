#!/usr/bin/env bash
# Verify a downloaded-style production ZIP before, during and after isolated use.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="$(node -p "require('./package.json').version")"
ZIP="${1:-$ROOT/release/$VERSION/Versefolio_${VERSION}_macos_aarch64.app.zip}"
TEST="$(mktemp -d)"
# Tauri on macOS rejects executable paths containing symlinks (/var → /private/var).
TEST="$(cd "$TEST" && pwd -P)"
PID=""
cleanup() {
  if [[ -n "$PID" ]] && kill -0 "$PID" 2>/dev/null; then
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
  fi
  rm -rf "$TEST"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

ditto -x -k "$ZIP" "$TEST"
APP="$TEST/Versefolio.app"
DATA="$TEST/app-data"
mkdir "$DATA"
cp "$ROOT/fixtures/upgrade-beta2-v5/workspace-v6-populated.sqlite" "$DATA/workspace.sqlite"
verify() { bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$APP" "$1"; }
verify "production ZIP before launch"
VERSEFOLIO_APP_DATA_DIR="$DATA" "$APP/Contents/MacOS/versefolio" &
PID=$!
DEADLINE=$((SECONDS + 45))
READY="pid=$PID setup_ok version=$VERSION"
LOG="$DATA/versefolio-lifecycle.log"
until [[ -f "$LOG" ]] && grep -Fq "$READY" "$LOG"; do
  if ! kill -0 "$PID" 2>/dev/null || (( SECONDS >= DEADLINE )); then
    echo "ERROR: Isolated production app did not complete startup" >&2
    exit 1
  fi
  sleep 1
done
verify "production ZIP during use"
echo "Use Reader, Search and Library/Diagnostics in the isolated $VERSION window (pid $PID), then quit (⌘Q)."
wait "$PID"
grep -Fq "pid=$PID exit version=$VERSION" "$LOG"
PID=""
verify "production ZIP after normal quit"
