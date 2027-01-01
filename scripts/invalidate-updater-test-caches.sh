#!/usr/bin/env bash
# Remove broken localhost updater fixtures (production GitHub endpoint in test client, etc.).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TEST_ROOT="$ROOT/fixtures/updater-test-local"

echo "Invalidating updater test caches under $TEST_ROOT"
rm -rf \
  "$TEST_ROOT/Versefolio-updater-test-client.app" \
  "$TEST_ROOT/Versefolio-updater-test-client-0.5.0-baseline.app" \
  "$TEST_ROOT/Versefolio-0.5.1-test-payload.app" \
  "$TEST_ROOT/Versefolio_0.5.1-test_aarch64.app.tar.gz" \
  "$TEST_ROOT/Versefolio_0.5.1-test_aarch64.app.tar.gz.sig" \
  "$TEST_ROOT/updater-manifest.json"

echo "OK caches removed. Rebuild with:"
echo "  bash scripts/rebuild-updater-test-client-only.sh"
echo "  FORCE_PAYLOAD_REBUILD=1 bash scripts/validate-updater-local.sh"