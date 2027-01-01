#!/usr/bin/env bash
# Print acceptance context: executable, version, workspace schema, app-data path.
set -euo pipefail

APP="${1:?app bundle}"
DATA_DIR="${2:?app-data directory}"
LABEL="${3:-}"

APP="$(cd "$(dirname "$APP")" && pwd)/$(basename "$APP")"
DATA_DIR="$(cd "$DATA_DIR" 2>/dev/null && pwd || echo "$DATA_DIR")"
PLIST="$APP/Contents/Info.plist"
BIN="$APP/Contents/MacOS/versefolio"
REAL="$APP/Contents/MacOS/versefolio-real"
EXEC="$BIN"
if [[ -f "$REAL" ]]; then
  EXEC="$REAL"
fi

version() {
  if [[ -f "$PLIST" ]]; then
    defaults read "$APP/Contents/Info" CFBundleShortVersionString 2>/dev/null \
      || plutil -extract CFBundleShortVersionString raw -o - "$PLIST" 2>/dev/null \
      || echo "unknown"
  else
    echo "unknown"
  fi
}

schema() {
  local ws="$DATA_DIR/workspace.sqlite"
  if [[ ! -f "$ws" ]]; then
    echo "missing workspace.sqlite"
    return
  fi
  sqlite3 "$ws" "SELECT value FROM schema_meta WHERE key='workspace_schema_version';" 2>/dev/null \
    || echo "unreadable"
}

workspace_counts() {
  local ws="$DATA_DIR/workspace.sqlite"
  [[ -f "$ws" ]] || return 0
  sqlite3 "$ws" <<'SQL'
.mode list
SELECT 'spaces=' || (SELECT COUNT(*) FROM spaces);
SELECT 'space_items=' || (SELECT COUNT(*) FROM space_items);
SELECT 'highlights=' || (SELECT COUNT(*) FROM verse_highlights);
SELECT 'tags=' || (SELECT COUNT(*) FROM tags);
SQL
}

echo ""
if [[ -n "$LABEL" ]]; then
  echo "=== $LABEL ==="
fi
echo "App bundle:        $APP"
echo "App version:       $(version)"
echo "Executable:        $EXEC"
if [[ -x "$EXEC" ]]; then
  echo "Executable sha256: $(shasum -a 256 "$EXEC" | awk '{print $1}')"
fi
echo "App-data directory: $DATA_DIR"
echo "Workspace schema:   $(schema)"
workspace_counts | sed 's/^/  /'
if [[ -f "$DATA_DIR/.versefolio-acceptance-isolated" ]]; then
  echo "Acceptance marker:  present"
elif [[ -f "$DATA_DIR/.versefolio-demo-root" ]]; then
  echo "Demo marker:        present"
fi
echo ""