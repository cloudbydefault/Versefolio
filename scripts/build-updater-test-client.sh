#!/usr/bin/env bash
# Build a 0.5.0 client that checks 127.0.0.1:18765 for updates (not for publication).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export CARGO_TARGET_DIR="$ROOT/src-tauri/target"
npm run verify:corpus
npm run verify:reference
npm run verify:map
npm run verify:resource-sizes
npm run build
cargo clean -p versefolio --manifest-path "$ROOT/src-tauri/Cargo.toml"
npm run tauri -- build --config src-tauri/tauri.updater-local-test.conf.json --bundles app
APP="$CARGO_TARGET_DIR/release/bundle/macos/Versefolio.app"
bash "$ROOT/scripts/verify-packaged-frontend.sh" "$APP"
OUT="$ROOT/fixtures/updater-test-local/Versefolio-updater-test-client.app"
UPDATER_DATA="$ROOT/fixtures/updater-test-local/app-data"
mkdir -p "$UPDATER_DATA"
rm -rf "$OUT"
cp -R "$APP" "$OUT"
BUILT_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$OUT")"
bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$BUILT_BIN" localhost "fresh 0.5.0 test build"
bash "$ROOT/scripts/wrap-mac-app-isolated-launch.sh" "$OUT" "$UPDATER_DATA"
BASELINE="$ROOT/fixtures/updater-test-local/Versefolio-updater-test-client-0.5.0-baseline.app"
rm -rf "$BASELINE"
ditto --norsrc --noextattr --noacl "$OUT" "$BASELINE"
echo "Built local updater test client: $OUT"
echo "Saved baseline: $BASELINE"
echo "Prepare app-data + marker, then launch:"
echo "  bash scripts/accept-release-0.5.0.sh"