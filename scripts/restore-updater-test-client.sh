#!/usr/bin/env bash
# Restore the pristine 0.5.0 localhost updater test client from baseline.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TEST_ROOT="$ROOT/fixtures/updater-test-local"
CLIENT="$TEST_ROOT/Versefolio-updater-test-client.app"
BASELINE="$TEST_ROOT/Versefolio-updater-test-client-0.5.0-baseline.app"
UPDATER_DATA="$TEST_ROOT/app-data"

if [[ ! -d "$BASELINE" ]]; then
  echo "ERROR: Missing baseline client at $BASELINE" >&2
  echo "  Run: bash scripts/rebuild-updater-test-client-only.sh" >&2
  exit 1
fi

BASE_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$BASELINE")"
bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$BASE_BIN" localhost "baseline 0.5.0"

rm -rf "$CLIENT"
cp -R "$BASELINE" "$CLIENT"
ver="$(plutil -extract CFBundleShortVersionString raw -o - "$CLIENT/Contents/Info.plist")"
if [[ "$ver" != "0.5.0" ]]; then
  echo "ERROR: Baseline client version is $ver, expected 0.5.0" >&2
  exit 1
fi
bash "$ROOT/scripts/wrap-mac-app-isolated-launch.sh" "$CLIENT" "$(cd "$UPDATER_DATA" && pwd)"
bash "$ROOT/scripts/sign-mac-app-adhoc.sh" "$CLIENT"
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$CLIENT" "restored 0.5.0 client"
CLI_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$CLIENT")"
bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$CLI_BIN" localhost "restored 0.5.0 client"
echo "Restored updater test client from baseline ($ver)"