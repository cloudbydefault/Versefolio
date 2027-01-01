#!/usr/bin/env bash
# Build the localhost updater payload app at version 0.5.1-test (not production 0.5.0).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export CARGO_TARGET_DIR="$ROOT/src-tauri/target"
TEST_ROOT="$ROOT/fixtures/updater-test-local"
OUT="$TEST_ROOT/Versefolio-0.5.1-test-payload.app"
CONFIG="$ROOT/src-tauri/tauri.updater-local-payload-0.5.1-test.conf.json"

# shellcheck source=scripts/tauri-updater-signing-env.sh
source "$ROOT/scripts/tauri-updater-signing-env.sh"

if [[ -d "$OUT" && "${FORCE_PAYLOAD_REBUILD:-}" != "1" ]]; then
  ver="$(plutil -extract CFBundleShortVersionString raw -o - "$OUT/Contents/Info.plist" 2>/dev/null || echo "")"
  if [[ "$ver" == "0.5.1-test" ]] &&
      PAY_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$OUT")" &&
      bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$PAY_BIN" localhost "payload cache" &&
      bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$OUT" "payload cache"; then
    echo "Using existing payload app: $OUT ($ver)"
    exit 0
  fi
  echo "== Rebuilding invalid 0.5.1-test payload cache"
fi

npm run verify:corpus
npm run verify:reference
npm run verify:map
npm run verify:resource-sizes
npm run build
cargo clean -p versefolio --manifest-path "$ROOT/src-tauri/Cargo.toml"
npm run tauri -- build --config "$CONFIG" --bundles app
APP="$CARGO_TARGET_DIR/release/bundle/macos/Versefolio.app"
bash "$ROOT/scripts/verify-packaged-frontend.sh" "$APP"
ver="$(plutil -extract CFBundleShortVersionString raw -o - "$APP/Contents/Info.plist")"
if [[ "$ver" != "0.5.1-test" ]]; then
  echo "ERROR: Payload app version is $ver, expected 0.5.1-test" >&2
  exit 1
fi
rm -rf "$OUT"
cp -R "$APP" "$OUT"
PAY_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$OUT")"
bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$PAY_BIN" localhost "0.5.1-test payload build"
bash "$ROOT/scripts/sign-mac-app-adhoc.sh" "$OUT"
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$OUT" "0.5.1-test payload"
echo "Built payload app: $OUT (CFBundleShortVersionString=$ver)"