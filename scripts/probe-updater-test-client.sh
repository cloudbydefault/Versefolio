#!/usr/bin/env bash
# Non-GUI preflight: embedded endpoint, restored client, optional HTTP server.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TEST_ROOT="$ROOT/fixtures/updater-test-local"
CLIENT="$TEST_ROOT/Versefolio-updater-test-client.app"
BASELINE="$TEST_ROOT/Versefolio-updater-test-client-0.5.0-baseline.app"
PAYLOAD="$TEST_ROOT/Versefolio-0.5.1-test-payload.app"
PORT="${PORT:-18765}"

echo "== Probe updater test fixtures"

if [[ -d "$BASELINE" ]]; then
  bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" \
    "$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$BASELINE")" localhost "baseline"
else
  echo "MISSING baseline: $BASELINE"
fi

if [[ -d "$CLIENT" ]]; then
  bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" \
    "$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$CLIENT")" localhost "client"
else
  echo "MISSING client: $CLIENT"
fi

if [[ -d "$PAYLOAD" ]]; then
  bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" \
    "$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$PAYLOAD")" localhost "payload"
else
  echo "MISSING payload app: $PAYLOAD"
fi

VERSION="$(node -p "require('$ROOT/package.json').version")"
PROD="$ROOT/release/$VERSION/Versefolio.app"
if [[ -f "$PROD/Contents/MacOS/versefolio" ]]; then
  bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" \
    "$PROD/Contents/MacOS/versefolio" production "release $VERSION"
fi

if curl -sf "http://127.0.0.1:${PORT}/updater-manifest.json" >/dev/null 2>&1; then
  PORT="$PORT" bash "$ROOT/scripts/preflight-local-updater-http.sh"
else
  echo "SKIP HTTP preflight (no server on 127.0.0.1:${PORT})"
fi

echo "OK probe finished"