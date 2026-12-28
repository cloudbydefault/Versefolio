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

sign_app() {
  local app="$1"
  local main_bin="$app/Contents/MacOS/versefolio"
  if [[ ! -x "$main_bin" ]]; then
    echo "Missing main executable: $main_bin" >&2
    exit 1
  fi
  # Inner then outer so resource rules seal correctly (avoid --deep).
  codesign --force --sign - --timestamp=none "$main_bin"
  codesign --force --sign - --timestamp=none "$app"
}

verify_app() {
  local app="$1"
  local label="${2:-}"
  echo "== codesign verify ${label:+$label }$app"
  codesign --verify --deep --strict --verbose=2 "$app"
  codesign -dv --verbose=2 "$app" 2>&1 | grep -E 'Identifier=|Signature=|Sealed Resources' || true
}

echo "== Versefolio macOS release packager ($VERSION)"
npm run package:app:bundle

APP_SRC="$ROOT/src-tauri/target/release/bundle/macos/${APP_NAME}.app"
if [[ ! -d "$APP_SRC" ]]; then
  echo "Built app not found: $APP_SRC" >&2
  exit 1
fi

echo "== Adhoc-sign finished bundle"
sign_app "$APP_SRC"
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

cp -R "$APP_SRC" "$RELEASE_DIR/${APP_NAME}.app"

# Quarantined-download smoke check (signature must stay valid).
xattr -w com.apple.quarantine "0081;00000000;Chrome;|com.apple.Safari" "$APP_ZIP" 2>/dev/null || true
codesign --verify --deep --strict "$APP_ZIP"
echo ""
echo "spctl (adhoc, not notarized — expect reject; must NOT be 'damaged'):"
spctl --assess --type execute --verbose=4 "$APP_ZIP" 2>&1 || true

echo ""
echo "Release artifacts:"
echo "  $ZIP_PATH"
echo "  $CHECKSUMS"
echo "SHA-256: $SHA"