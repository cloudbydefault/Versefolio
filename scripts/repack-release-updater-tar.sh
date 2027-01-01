#!/usr/bin/env bash
# Repack and re-sign release/0.5.0 updater .tar.gz only (ZIP and .app copy unchanged).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="$(node -p "require('./package.json').version")"
APP="$ROOT/release/$VERSION/Versefolio.app"
UPDATER="$ROOT/release/$VERSION/Versefolio_${VERSION}_aarch64.app.tar.gz"
CHECKSUMS="$ROOT/release/$VERSION/SHA256SUMS.txt"

# shellcheck source=scripts/tauri-updater-signing-env.sh
source "$ROOT/scripts/tauri-updater-signing-env.sh"

[[ -d "$APP" ]] || { echo "Missing $APP" >&2; exit 1; }

bash "$ROOT/scripts/pack-macos-updater-tar.sh" "$UPDATER" "$APP"
bash "$ROOT/scripts/verify-updater-tar-layout.sh" "$UPDATER"
npx tauri signer sign --app-version "$VERSION" "$UPDATER"

(
  cd "$ROOT/release/$VERSION"
  shasum -a 256 "Versefolio_${VERSION}_macos_aarch64.app.zip" \
    "$(basename "$UPDATER")" "$(basename "$UPDATER").sig"
) > "${CHECKSUMS}.new"
mv "${CHECKSUMS}.new" "$CHECKSUMS"
node scripts/record-release-artifacts.mjs
echo "OK repacked updater archive, manifest, and SHA256SUMS."