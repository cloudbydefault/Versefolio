#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/data/sources/sblgnt/_upstream"
REPO="https://github.com/Faithlife/SBLGNT.git"
PIN="${SBLGNT_PIN:-v1.2}"

mkdir -p "$(dirname "$DEST")"
if [[ ! -d "$DEST/.git" ]]; then
  git clone --depth 1 --branch "$PIN" "$REPO" "$DEST"
else
  git -C "$DEST" fetch --depth 1 origin tag "$PIN" 2>/dev/null || git -C "$DEST" pull --depth 1
  git -C "$DEST" checkout "$PIN" 2>/dev/null || true
fi
echo "SBLGNT acquired at $DEST (pin $PIN)"