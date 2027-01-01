#!/usr/bin/env bash
# Pre-publish audit: no personal DBs, private keys, or local-only updater config in release artifacts.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
FAIL=0

warn() { echo "WARN: $*" >&2; }
die() { echo "ERROR: $*" >&2; FAIL=1; }

echo "== Scan release tree for workspace databases"
if [[ -d "$ROOT/release" ]]; then
  while IFS= read -r -d '' f; do
    die "workspace sqlite in release artifact: $f"
  done < <(find "$ROOT/release" -name 'workspace.sqlite*' -print0 2>/dev/null || true)
else
  warn "No release/ directory yet"
fi

echo "== Private updater keys must not be in repo"
while IFS= read -r -d '' f; do
  die "private key-like file tracked or present: $f"
done < <(find "$ROOT" \( -name 'private.key' -o -name '*.pem' \) ! -path '*/node_modules/*' -print0 2>/dev/null || true)

echo "== Production Tauri config must not use localhost updater"
if rg -q '127\.0\.0\.1' "$ROOT/src-tauri/tauri.conf.json" 2>/dev/null; then
  die "tauri.conf.json contains localhost updater endpoint"
fi
if ! rg -q 'updater-channel-beta' "$ROOT/src-tauri/tauri.conf.json"; then
  die "tauri.conf.json missing production updater-channel-beta endpoint"
fi

echo "== Local test updater config stays separate"
test -f "$ROOT/src-tauri/tauri.updater-local-test.conf.json"

if [[ "$FAIL" -ne 0 ]]; then
  echo "Audit failed." >&2
  exit 1
fi
echo "OK release safety audit passed."