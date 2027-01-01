#!/usr/bin/env bash
# Rebuild only the localhost-updater test client (not release/0.5.0 production).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export CARGO_TARGET_DIR="$ROOT/src-tauri/target"
# shellcheck source=scripts/tauri-updater-signing-env.sh
source "$ROOT/scripts/tauri-updater-signing-env.sh"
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
PROD_APP="$ROOT/release/$(node -p "require('./package.json').version")/Versefolio.app"
if [[ -f "$PROD_APP/Contents/MacOS/versefolio" ]]; then
  prod_sha="$(shasum -a 256 "$PROD_APP/Contents/MacOS/versefolio" | awk '{print $1}')"
  built_sha="$(shasum -a 256 "$BUILT_BIN" | awk '{print $1}')"
  if [[ "$prod_sha" == "$built_sha" ]]; then
    echo "ERROR: Test client binary matches sealed production executable (wrong build config)." >&2
    exit 1
  fi
fi
bash "$ROOT/scripts/wrap-mac-app-isolated-launch.sh" "$OUT" "$UPDATER_DATA"
BASELINE="$ROOT/fixtures/updater-test-local/Versefolio-updater-test-client-0.5.0-baseline.app"
rm -rf "$BASELINE"
ditto --norsrc --noextattr --noacl "$OUT" "$BASELINE"
CLI_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$BASELINE")"
bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$CLI_BIN" localhost "saved baseline"
echo "Rebuilt test client: $OUT"
echo "Saved baseline: $BASELINE"