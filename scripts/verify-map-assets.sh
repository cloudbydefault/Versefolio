#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MAN="$ROOT/public/map/MANIFEST.json"
ATLAS="$ROOT/public/map/atlas"

if [[ ! -f "$MAN" ]]; then
  echo "ERROR: missing $MAN — run: npm run build:map" >&2
  exit 1
fi

required=(
  "$ATLAS/world/ne_110m_land.geojson"
  "$ATLAS/region/ne10m_land.geojson"
  "$ATLAS/hydro-labels.geojson"
  "$ATLAS/biblical-regions.geojson"
  "$ATLAS/static/manifest.json"
  "$ATLAS/static/world.png"
  "$ATLAS/static/israel.png"
  "$ATLAS/static/galilee.png"
  "$ATLAS/static/egypt.png"
  "$ATLAS/static/mesopotamia.png"
  "$ATLAS/static/anatolia.png"
  "$ATLAS/static/jerusalem_judea.png"
  "$ATLAS/static/galilee_sea.png"
  "$ATLAS/static/samaria_central.png"
  "$ATLAS/static/jordan_valley.png"
)

for f in "${required[@]}"; do
  if [[ ! -f "$f" ]]; then
    echo "ERROR: missing atlas asset $f" >&2
    exit 1
  fi
done

total=$(python3 - <<'PY'
import json, pathlib
root = pathlib.Path("public/map/atlas")
print(sum(f.stat().st_size for f in root.rglob("*") if f.is_file()))
PY
)
echo "OK atlas assets ($(du -sh "$ATLAS" | awk '{print $1}'), ${total} bytes)"
max=$((50 * 1024 * 1024))
if [[ "$total" -gt "$max" ]]; then
  echo "WARNING: atlas bundle exceeds 50 MiB target (${total} bytes)" >&2
fi