#!/usr/bin/env bash
# Reject empty sqlite3 VACUUM placeholders masquerading as production corpora.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RES="$ROOT/src-tauri/resources"
MIN_SCRIPTURE=1000000
MIN_REFERENCE=1000000

size() { stat -f%z "$1" 2>/dev/null || stat -c%s "$1"; }

for pair in "scripture.sqlite:$MIN_SCRIPTURE" "reference.sqlite:$MIN_REFERENCE"; do
  file="${pair%%:*}"
  min="${pair##*:}"
  path="$RES/$file"
  if [[ ! -f "$path" ]]; then
    echo "ERROR: missing $path" >&2
    exit 1
  fi
  bytes=$(size "$path")
  if [[ "$bytes" -lt "$min" ]]; then
    echo "ERROR: $path is only ${bytes} bytes (< ${min}); run npm run build:corpus / build:reference" >&2
    exit 1
  fi
  echo "OK $file (${bytes} bytes)"
done