#!/usr/bin/env bash
# Build, adhoc-seal, zip, and verify a macOS .app for GitHub release.
# Tauri leaves the main binary linker-signed without sealed bundle resources;
# Gatekeeper then reports "damaged" on quarantined downloads. Re-sign the
# finished .app before compression (sign after all resources are in place).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERSION="${1:-$(node -p "require('./package.json').version")}"
APP_NAME="Versefolio"
BUNDLE_ID="com.cloudbydefault.versefolio"
RELEASE_DIR="$ROOT/release/$VERSION"
ZIP_NAME="${APP_NAME}_${VERSION}_macos_aarch64.app.zip"
ZIP_PATH="$RELEASE_DIR/$ZIP_NAME"
CHECKSUMS="$RELEASE_DIR/SHA256SUMS.txt"

verify_app() {
  bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$@"
}

echo "== Versefolio macOS release packager ($VERSION)"
# shellcheck source=scripts/tauri-updater-signing-env.sh
source "$ROOT/scripts/tauri-updater-signing-env.sh"
export CARGO_TARGET_DIR="$ROOT/src-tauri/target"
npm run package:app:bundle

APP_SRC="${CARGO_TARGET_DIR}/release/bundle/macos/${APP_NAME}.app"
bash "$ROOT/scripts/verify-packaged-frontend.sh" "$APP_SRC"
if [[ ! -d "$APP_SRC" ]]; then
  echo "Built app not found: $APP_SRC" >&2
  exit 1
fi

echo "== Adhoc-sign finished bundle"
bash "$ROOT/scripts/sign-mac-app-adhoc.sh" "$APP_SRC"
verify_app "$APP_SRC" "pre-zip"

mkdir -p "$RELEASE_DIR"
rm -f "$ZIP_PATH"
ditto -c -k --sequesterRsrc --keepParent "$APP_SRC" "$ZIP_PATH"

VERIFY_DIR="$(mktemp -d)"
trap 'rm -rf "$VERIFY_DIR"' EXIT
ditto -x -k "$ZIP_PATH" "$VERIFY_DIR"
APP_ZIP="$VERIFY_DIR/${APP_NAME}.app"
verify_app "$APP_ZIP" "post-zip extract"

echo "== Bundled resource byte integrity (pre-zip vs post-zip extract)"
for rel in \
  "Contents/Resources/resources/scripture.sqlite" \
  "Contents/Resources/resources/reference.sqlite"; do
  a="$APP_SRC/$rel"
  b="$APP_ZIP/$rel"
  ha="$(shasum -a 256 "$a" | awk '{print $1}')"
  hb="$(shasum -a 256 "$b" | awk '{print $1}')"
  if [[ "$ha" != "$hb" ]]; then
    echo "Resource mismatch after zip round-trip: $rel" >&2
    exit 1
  fi
  echo "  OK $rel ($ha)"
done

SHA="$(shasum -a 256 "$ZIP_PATH" | awk '{print $1}')"
echo "$SHA  $ZIP_NAME" > "$CHECKSUMS"

rm -rf "$RELEASE_DIR/${APP_NAME}.app"
cp -R "$APP_SRC" "$RELEASE_DIR/${APP_NAME}.app"
RELEASE_BIN="$RELEASE_DIR/${APP_NAME}.app/Contents/MacOS/versefolio"
SRC_BIN="$APP_SRC/Contents/MacOS/versefolio"
SRC_SHA="$(shasum -a 256 "$SRC_BIN" | awk '{print $1}')"
REL_SHA="$(shasum -a 256 "$RELEASE_BIN" | awk '{print $1}')"
if [[ "$SRC_SHA" != "$REL_SHA" ]]; then
  echo "Release .app copy mismatch after cp (src=$SRC_SHA release=$REL_SHA)" >&2
  exit 1
fi
echo "== Release .app matches target bundle (sha256 $SRC_SHA)"

UPDATER_BASE="${APP_NAME}_${VERSION}_aarch64.app.tar.gz"
UPDATER_PATH="$RELEASE_DIR/$UPDATER_BASE"
echo "== Updater archive from sealed .app"
bash "$ROOT/scripts/pack-macos-updater-tar.sh" "$UPDATER_PATH" "$APP_SRC"
bash "$ROOT/scripts/verify-updater-tar-layout.sh" "$UPDATER_PATH"
npx tauri signer sign --app-version "$VERSION" "$UPDATER_PATH"
echo "  Signed $UPDATER_PATH"
UPDATER_SHA="$(shasum -a 256 "$UPDATER_PATH" | awk '{print $1}')"
echo "$UPDATER_SHA  $UPDATER_BASE" >> "$CHECKSUMS"
(
  cd "$RELEASE_DIR"
  shasum -a 256 "$UPDATER_BASE.sig"
) >> "$CHECKSUMS"
# Quarantined-download smoke check (signature must stay valid).
xattr -w com.apple.quarantine "0081;00000000;Chrome;|com.apple.Safari" "$APP_ZIP" 2>/dev/null || true
codesign --verify --deep --strict "$APP_ZIP"
echo ""
echo "spctl (adhoc, not notarized — expect reject; must NOT be 'damaged'):"
spctl --assess --type execute --verbose=4 "$APP_ZIP" 2>&1 || true
node "$ROOT/scripts/record-release-artifacts.mjs"

echo ""
echo "Release artifacts:"
echo "  $ZIP_PATH"
echo "  $CHECKSUMS"
echo "SHA-256: $SHA"