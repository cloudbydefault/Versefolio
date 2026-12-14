#!/usr/bin/env bash
# Stage Natural Earth 10m sources for scripts/build-map-assets.py (not run at app startup).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/data/sources/map/natural-earth-10m"
BASE="https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson"
mkdir -p "$DEST"

fetch() {
  local name="$1"
  local out="$DEST/$name"
  if [[ -f "$out" && -s "$out" ]]; then
    echo "present: $name"
    return 0
  fi
  echo "fetch: $name"
  curl -fsSL -o "$out" "$BASE/$name"
}

for f in \
  ne_10m_land.geojson \
  ne_10m_ocean.geojson \
  ne_10m_rivers_lake_centerlines.geojson \
  ne_10m_lakes.geojson \
  ne_10m_coastline.geojson; do
  fetch "$f"
done

RELIEF="$DEST/NE1_50M_SR_W_CB.png"
if [[ ! -f "$RELIEF" || ! -s "$RELIEF" ]]; then
  echo "fetch: shaded relief (optional)"
  if ! curl -fsSL -o "$RELIEF.zip" \
    "https://www.naturalearthdata.com/http//www.naturalearthdata.com/download/50m/raster/NE1_50M_SR_W_CB.zip"; then
    echo "warn: could not download relief zip; terrain layer will be omitted"
  else
  unzip -q -j "$RELIEF.zip" "NE1_50M_SR_W_CB.png" -d "$DEST" 2>/dev/null || unzip -q -j "$RELIEF.zip" "*.png" -d "$DEST"
  rm -f "$RELIEF.zip"
  fi
fi

echo "Staged map sources under data/sources/map/ (gitignored)."