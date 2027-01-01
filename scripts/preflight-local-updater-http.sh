#!/usr/bin/env bash
# Verify localhost updater manifest and payload URLs (server must already be listening).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORT="${PORT:-18765}"
TEST_ROOT="$ROOT/fixtures/updater-test-local"
BASE="http://127.0.0.1:${PORT}"

manifest_url="$BASE/updater-manifest.json"
echo "== Preflight GET $manifest_url"
body="$(curl --noproxy '*' -fsS --max-time 5 "$manifest_url")"
echo "$body" | python3 -c "import json,sys; json.load(sys.stdin); print('OK manifest JSON')"

payload_rel="$(echo "$body" | python3 -c "import json,sys; d=json.load(sys.stdin); print(d['platforms']['darwin-aarch64']['url'].split('/',3)[-1])")"
payload_url="$BASE/$payload_rel"
echo "== Preflight HEAD $payload_url"
code="$(curl --noproxy '*' -sS --max-time 5 -o /dev/null -w '%{http_code}' -I "$payload_url")"
if [[ "$code" != "200" ]]; then
  echo "ERROR: Payload URL returned HTTP $code (expected 200): $payload_url" >&2
  exit 1
fi
echo "OK payload reachable (HTTP $code)"

if [[ -f "$TEST_ROOT/updater-manifest.json" ]]; then
  diff -q <(echo "$body") "$TEST_ROOT/updater-manifest.json" >/dev/null || {
    echo "ERROR: Served manifest differs from $TEST_ROOT/updater-manifest.json" >&2
    echo "  Start server from: cd $TEST_ROOT && python3 -m http.server $PORT --bind 127.0.0.1" >&2
    exit 1
  }
fi