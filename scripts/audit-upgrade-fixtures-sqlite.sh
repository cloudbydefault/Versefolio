#!/usr/bin/env bash
# Confirm tracked upgrade fixture databases contain only fictional test data.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
FIX="$ROOT/fixtures/upgrade-beta2-v5"
PERSONAL="$HOME/Library/Application Support/com.cloudbydefault.versefolio"

echo "== Upgrade fixture SQLite audit (fiction-only)"

for db in "$FIX/workspace.sqlite" "$FIX/workspace-v6-populated.sqlite"; do
  [[ -f "$db" ]] || { echo "ERROR: Missing $db" >&2; exit 1; }
  echo "-- $(basename "$db")"
  schema="$(sqlite3 "$db" "SELECT value FROM schema_meta WHERE key='workspace_schema_version';")"
  echo "   schema version: $schema"
  case "$schema" in
    5|6) ;;
    *) echo "ERROR: Unexpected schema $schema in $db" >&2; exit 1 ;;
  esac
done

# Expected populated fixture shape (matches workspace_upgrade_beta2_to_v7 test).
POP="$FIX/workspace-v6-populated.sqlite"
spaces="$(sqlite3 "$POP" "SELECT COUNT(*) FROM spaces;")"
items="$(sqlite3 "$POP" "SELECT COUNT(*) FROM space_items;")"
hi="$(sqlite3 "$POP" "SELECT COUNT(*) FROM verse_highlights;")"
if [[ "$spaces" != "5" || "$items" != "14" || "$hi" != "5" ]]; then
  echo "ERROR: Populated fixture counts changed (spaces=$spaces items=$items highlights=$hi)." >&2
  exit 1
fi
echo "   populated fixture counts: spaces=5 items=14 highlights=5"

# Must not reference maintainer paths or email-like PII in user text tables.
BLOB="$(sqlite3 "$POP" <<'SQL'
SELECT body_markdown FROM space_items WHERE body_markdown IS NOT NULL
UNION ALL SELECT title FROM space_items WHERE title IS NOT NULL
UNION ALL SELECT name FROM spaces
UNION ALL SELECT note FROM spaces WHERE note IS NOT NULL
UNION ALL SELECT value FROM settings;
SQL
)"
if echo "$BLOB" | grep -Eiq 'jonathanduthil|@[a-z0-9.-]+\.(com|org|net)'; then
  echo "ERROR: Suspicious personal-like strings in populated fixture." >&2
  exit 1
fi
if echo "$BLOB" | grep -Fq 'Library/Application Support/com.cloudbydefault.versefolio'; then
  echo "ERROR: Fixture text references personal Application Support." >&2
  exit 1
fi

if strings -a "$POP" 2>/dev/null | grep -Fq "$PERSONAL"; then
  echo "ERROR: Fixture embeds personal Application Support path." >&2
  exit 1
fi

prayer="$(sqlite3 "$POP" "SELECT COUNT(*) FROM sqlite_master WHERE name='prayer_custom_themes';")"
if [[ "$prayer" != "0" ]]; then
  echo "ERROR: v6 fixture must not include v7 prayer_custom_themes yet." >&2
  exit 1
fi

echo "OK upgrade fixtures are fictional test data only."