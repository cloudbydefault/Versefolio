#!/usr/bin/env bash
# Verify isolated acceptance app-data after update (schema, study + prayer data, updater backup).
set -euo pipefail

DATA_DIR="${1:?app-data directory}"
SNAPSHOT_JSON="${2:-}"
MIN_SCHEMA="${3:-7}"

DATA_DIR="$(cd "$DATA_DIR" && pwd)"
WS="$DATA_DIR/workspace.sqlite"
[[ -f "$WS" ]] || { echo "ERROR: Missing $WS" >&2; exit 1; }

CURRENT="$(bash "$(dirname "$0")/workspace-snapshot.sh" "$WS")"
schema="$(node -p "JSON.parse(process.argv[1]).workspace_schema_version" "$CURRENT")"
if [[ "$schema" != "$MIN_SCHEMA" ]]; then
  echo "ERROR: Expected workspace schema $MIN_SCHEMA, got $schema" >&2
  exit 1
fi

if [[ -n "$SNAPSHOT_JSON" ]]; then
  if [[ ! -f "$SNAPSHOT_JSON" ]]; then
    echo "ERROR: Missing snapshot $SNAPSHOT_JSON" >&2
    exit 1
  fi
  node - "$SNAPSHOT_JSON" "$CURRENT" <<'NODE'
const fs = require("fs");
const before = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const after = JSON.parse(process.argv[3]);
const keys = [
  "spaces","space_items","highlights","tags",
  "prayer_cards","prayer_journal_entries","prayer_custom_themes","prayer_scripture_refs",
];
for (const k of keys) {
  if (before[k] !== after[k]) {
    console.error(`ERROR: Count mismatch ${k}: before=${before[k]} after=${after[k]}`);
    process.exit(1);
  }
}
if (before.workspace_schema_version !== after.workspace_schema_version) {
  console.error(
    `ERROR: Schema changed ${before.workspace_schema_version} -> ${after.workspace_schema_version}`
  );
  process.exit(1);
}
console.log("OK workspace counts match pre-update snapshot");
NODE
else
  echo "WARN: No snapshot file; skipping count preservation check." >&2
fi

backup="$(find "$DATA_DIR" -maxdepth 1 -name 'workspace.sqlite.backup-*' -type f -print0 2>/dev/null \
  | xargs -0 ls -t 2>/dev/null | head -1 || true)"
if [[ -z "$backup" ]]; then
  echo "ERROR: No workspace.sqlite.backup-* sidecar in $DATA_DIR" >&2
  exit 1
fi
sqlite3 "$backup" "PRAGMA integrity_check;" | grep -qx 'ok' || {
  echo "ERROR: Backup integrity_check failed: $backup" >&2
  exit 1
}

BACKUP_SNAP="$(bash "$(dirname "$0")/workspace-snapshot.sh" "$backup")"
if [[ -n "$SNAPSHOT_JSON" ]]; then
  node - "$SNAPSHOT_JSON" "$BACKUP_SNAP" <<'NODE'
const fs = require("fs");
const expected = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const backup = JSON.parse(process.argv[3]);
const keys = [
  "workspace_schema_version","spaces","space_items","highlights","tags",
  "prayer_cards","prayer_journal_entries","prayer_custom_themes","prayer_scripture_refs",
];
for (const k of keys) {
  if (expected[k] !== backup[k]) {
    console.error(`ERROR: Backup mismatch ${k}: expected=${expected[k]} backup=${backup[k]}`);
    process.exit(1);
  }
}
console.log("OK pre-install backup matches pre-update workspace snapshot");
NODE
fi

echo "OK workspace schema=$schema; backup integrity ($backup)"