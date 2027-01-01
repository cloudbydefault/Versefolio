#!/usr/bin/env bash
# Automated pre-publish gate (native GUI / full updater E2E still required separately).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="$(node -p "require('./package.json').version")"
RELEASE="$ROOT/release/$VERSION"

echo "== Unit tests"
npm test
(
  cd src-tauri
  cargo test --lib
  cargo test --test bundled_sqlite
)

echo "== Isolated upgrade validation"
bash "$ROOT/scripts/validate-upgrade-isolated.sh"

echo "== Release safety audit"
bash "$ROOT/scripts/audit-release-safety.sh"

if [[ ! -d "$RELEASE/Versefolio.app" ]]; then
  echo "ERROR: Missing $RELEASE/Versefolio.app — run npm run package:macos:release" >&2
  exit 1
fi

PROV="$RELEASE/build-provenance.json"
MARKER="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).frontend_ui_marker")"
GIT_EMBED="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).git_commit")"
SOURCE_DIRTY="$(node -p "JSON.parse(require('fs').readFileSync('$PROV','utf8')).source_dirty")"
HEAD="$(git rev-parse HEAD)"
if [[ "$MARKER" != "prayer-journal-v4" ]]; then
  echo "ERROR: Expected UI marker prayer-journal-v4, got $MARKER" >&2
  exit 1
fi
if [[ "$GIT_EMBED" != "$HEAD" || "$SOURCE_DIRTY" != "false" ]]; then
  echo "ERROR: release must be built from clean HEAD ($HEAD); provenance git=$GIT_EMBED, source_dirty=$SOURCE_DIRTY" >&2
  exit 1
fi

bash "$ROOT/scripts/verify-packaged-frontend.sh" "$RELEASE/Versefolio.app" "$PROV"

ZIP="$RELEASE/Versefolio_${VERSION}_macos_aarch64.app.zip"
UPDATER="$RELEASE/Versefolio_${VERSION}_aarch64.app.tar.gz"
test -f "$ZIP"
test -f "$UPDATER"
(cd "$RELEASE" && shasum -a 256 -c SHA256SUMS.txt)
node --input-type=module - "$VERSION" "$RELEASE" "$UPDATER.sig" <<'JS'
import { readFileSync } from "node:fs";
const [, , version, release, signaturePath] = process.argv;
const manifest = JSON.parse(readFileSync(`${release}/updater-manifest.json`, "utf8"));
const platform = manifest.platforms["darwin-aarch64"];
const expected = `https://github.com/cloudbydefault/Versefolio/releases/download/v${version}/Versefolio_${version}_aarch64.app.tar.gz`;
if (manifest.version !== version || platform.url !== expected ||
    platform.signature !== readFileSync(signaturePath, "utf8").trim()) {
  throw new Error("Production updater manifest does not match the packaged release");
}
JS

ZIP_DIR="$(mktemp -d)"
TAR_DIR="$(mktemp -d)"
trap 'rm -rf "$ZIP_DIR" "$TAR_DIR"' EXIT
ditto -x -k "$ZIP" "$ZIP_DIR"
tar -xzf "$UPDATER" -C "$TAR_DIR"
ZIP_BIN="$ZIP_DIR/Versefolio.app/Contents/MacOS/versefolio"
TAR_BIN="$TAR_DIR/Versefolio.app/Contents/MacOS/versefolio"
ZIP_SHA="$(shasum -a 256 "$ZIP_BIN" | awk '{print $1}')"
TAR_SHA="$(shasum -a 256 "$TAR_BIN" | awk '{print $1}')"
if [[ "$ZIP_SHA" != "$TAR_SHA" ]]; then
  echo "ERROR: ZIP and updater archives differ (zip=$ZIP_SHA tar=$TAR_SHA)" >&2
  exit 1
fi
REL_SHA="$(shasum -a 256 "$RELEASE/Versefolio.app/Contents/MacOS/versefolio" | awk '{print $1}')"
if [[ "$ZIP_SHA" != "$REL_SHA" ]]; then
  echo "ERROR: Release .app copy differs from ZIP binary" >&2
  exit 1
fi

for app in "$ZIP_DIR/Versefolio.app" "$TAR_DIR/Versefolio.app" "$RELEASE/Versefolio.app"; do
  bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$app"
done
bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$ZIP_BIN" production "production ZIP"
for db in scripture.sqlite reference.sqlite; do
  cmp "$ZIP_DIR/Versefolio.app/Contents/Resources/resources/$db" \
      "$TAR_DIR/Versefolio.app/Contents/Resources/resources/$db"
done

echo "OK release gate automation passed for $VERSION"
echo "  Executable SHA-256: $ZIP_SHA"
echo "  UI marker: $MARKER"
echo "  Provenance commit: $GIT_EMBED"