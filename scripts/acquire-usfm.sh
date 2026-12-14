#!/usr/bin/env bash
# Acquire BSB and LSG1910 USFM from permitted upstream pages.
# Verifies extracted layout and records tarball SHA-256 in ACQUISITION.json fields via stdout.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/data/sources/usfm"
mkdir -p "$DEST"
cd "$DEST"

echo "BSB: download from https://berean.bible/downloads.htm (USFM bundle)."
echo "  Extract into: $DEST/bsb_usfm/"
echo "LSG1910: download fraLSG from https://ebible.org/Scriptures/details.php?id=fraLSG"
echo "  Extract into: $DEST/fraLSG_usfm/"

if [[ ! -d bsb_usfm ]] || [[ $(find bsb_usfm -name '*.usfm' 2>/dev/null | wc -l) -lt 66 ]]; then
  echo "ERROR: missing bsb_usfm with 66 USFM files. Acquire manually, then re-run." >&2
  exit 1
fi
if [[ ! -d fraLSG_usfm ]] || [[ $(find fraLSG_usfm -name '*.usfm' 2>/dev/null | wc -l) -lt 66 ]]; then
  echo "ERROR: missing fraLSG_usfm with 66 USFM files. Acquire manually, then re-run." >&2
  exit 1
fi

BSB_HASH=$(tar -cf - bsb_usfm | shasum -a 256 | awk '{print $1}')
LSG_HASH=$(tar -cf - fraLSG_usfm | shasum -a 256 | awk '{print $1}')
echo "Extracted tree tar SHA-256 (for ACQUISITION.json):"
echo "  bsb_usfm: $BSB_HASH"
echo "  fraLSG_usfm: $LSG_HASH"

MANIFEST="$ROOT/data/sources/USFM_ACQUISITION.json"
if ! grep -q "$BSB_HASH" "$MANIFEST" 2>/dev/null; then
  echo "WARNING: bsb_usfm hash does not match $MANIFEST — update manifest or fix sources." >&2
  exit 1
fi
if ! grep -q "$LSG_HASH" "$MANIFEST" 2>/dev/null; then
  echo "WARNING: fraLSG_usfm hash does not match $MANIFEST — update manifest or fix sources." >&2
  exit 1
fi
echo "USFM trees match recorded ACQUISITION.json checksums."