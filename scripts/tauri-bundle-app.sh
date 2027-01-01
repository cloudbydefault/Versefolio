#!/usr/bin/env bash
# Canonical Tauri app bundle build (absolute CARGO_TARGET_DIR — never nested src-tauri/src-tauri/target).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# Always use repo-local target (relative CARGO_TARGET_DIR breaks when `tauri build` cds into src-tauri/).
export CARGO_TARGET_DIR="$ROOT/src-tauri/target"
MANIFEST="$ROOT/src-tauri/Cargo.toml"
APP="$CARGO_TARGET_DIR/release/bundle/macos/Versefolio.app"

echo "== Tauri bundle (CARGO_TARGET_DIR=$CARGO_TARGET_DIR)"
cargo clean -p versefolio --manifest-path "$MANIFEST"
(cd "$ROOT" && npm run tauri -- build --bundles app)
bash "$ROOT/scripts/verify-packaged-frontend.sh" "$APP"
echo "== Bundle ready: $APP"