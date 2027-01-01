#!/usr/bin/env bash
# Emit JSON workspace study snapshot for acceptance preservation checks.
set -euo pipefail
WS="${1:?workspace.sqlite}"
if [[ ! -f "$WS" ]]; then
  echo "ERROR: Missing $WS" >&2
  exit 1
fi
count_table() {
  local table="$1"
  if sqlite3 "$WS" "SELECT 1 FROM sqlite_master WHERE type='table' AND name='$table';" | grep -q 1; then
    sqlite3 "$WS" "SELECT COUNT(*) FROM \"$table\";"
  else
    echo 0
  fi
}
schema="$(sqlite3 "$WS" "SELECT CAST(value AS INTEGER) FROM schema_meta WHERE key='workspace_schema_version';")"
spaces="$(count_table spaces)"
items="$(count_table space_items)"
hi="$(count_table verse_highlights)"
tags="$(count_table tags)"
cards="$(count_table prayer_cards)"
journal="$(count_table prayer_journal_entries)"
themes="$(count_table prayer_custom_themes)"
refs="$(count_table prayer_journal_scripture_refs)"
node -e "console.log(JSON.stringify({
  workspace_schema_version: Number(process.argv[1]),
  spaces: Number(process.argv[2]),
  space_items: Number(process.argv[3]),
  highlights: Number(process.argv[4]),
  tags: Number(process.argv[5]),
  prayer_cards: Number(process.argv[6]),
  prayer_journal_entries: Number(process.argv[7]),
  prayer_custom_themes: Number(process.argv[8]),
  prayer_scripture_refs: Number(process.argv[9]),
}))" "$schema" "$spaces" "$items" "$hi" "$tags" "$cards" "$journal" "$themes" "$refs"