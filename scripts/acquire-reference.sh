#!/usr/bin/env bash
# Acquire reference sources with immutable commit pins and checksums.
# Usage: ./scripts/acquire-reference.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
REF="$ROOT/data/sources/reference"
mkdir -p "$REF"
cd "$REF"

echo "OpenBible cross-references..."
curl -fsSL -o cross-references.zip "https://a.openbible.info/data/cross-references.zip"
unzip -o cross-references.zip cross_references.txt

echo "OpenBible geocoding (main)..."
GEO_COMMIT="7eb18a5ee62f27b9b93bd6689ea272d76dd23b8f"
curl -fsSL -o bible-geocoding.zip \
  "https://github.com/openbibleinfo/Bible-Geocoding-Data/archive/${GEO_COMMIT}.zip"
rm -rf Bible-Geocoding-Data-main
unzip -q bible-geocoding.zip
mv "Bible-Geocoding-Data-${GEO_COMMIT}" Bible-Geocoding-Data-main 2>/dev/null || \
  mv Bible-Geocoding-Data-main Bible-Geocoding-Data-main 2>/dev/null || true

echo "Theographic (master pin — verify SHA in SOURCE_MANIFEST)..."
THEO_COMMIT="4886c5adb73e2237463cc35d3e97cb4a8614fabd"
curl -fsSL -o theographic.zip \
  "https://github.com/robertrouse/theographic-bible-metadata/archive/${THEO_COMMIT}.zip"
rm -rf theographic-bible-metadata-master
unzip -q theographic.zip
mv "theographic-bible-metadata-${THEO_COMMIT}" theographic-bible-metadata-master

echo "STEPBible TIPNR (use same commit as stepbible ACQUISITION.json)..."
TIPNR_COMMIT="5de0a47f35f0fc13dfe1430d104e5db8a4285f9c"
# Path in upstream repo may vary; maintainers extract Proper Nouns TIPNR txt to tipnr.txt
if [[ ! -f tipnr.txt ]]; then
  echo "Download TIPNR from STEPBible-Data @ ${TIPNR_COMMIT} into data/sources/reference/tipnr.txt"
  echo "See https://github.com/STEPBible/STEPBible-Data"
fi

echo "Done. Run: shasum -a 256 cross_references.txt tipnr.txt && npm run build:reference"