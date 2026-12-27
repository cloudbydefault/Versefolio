#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DB="${1:-$ROOT/src-tauri/resources/reference.sqlite}"
OUT="$ROOT/public/testdata/atlas-map-points.json"
mkdir -p "$(dirname "$OUT")"
if [[ ! -f "$DB" ]]; then
  echo "Missing reference DB: $DB (run npm run build:reference)" >&2
  exit 1
fi
sqlite3 -json "$DB" "
SELECT
  p.id,
  p.display_name,
  p.latitude,
  p.longitude,
  p.source_dataset,
  p.confidence AS confidence,
  (SELECT COUNT(*) FROM scripture_entity_refs r WHERE r.entity_kind='place' AND r.entity_id = p.id) AS scripture_ref_count,
  1 AS label_priority,
  printf('%.3f,%.3f', p.latitude, p.longitude) AS location_group_key
FROM biblical_places p
WHERE p.latitude IS NOT NULL AND p.longitude IS NOT NULL;
" > "$OUT"
COUNT="$(python3 -c "import json; print(len(json.load(open('$OUT'))))")"
echo "Wrote $COUNT map points to public/testdata/atlas-map-points.json"