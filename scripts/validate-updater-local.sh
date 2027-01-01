#!/usr/bin/env bash
# Local updater validation (does NOT touch public updater-channel-beta manifest).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/tauri-updater-signing-env.sh
source "$ROOT/scripts/tauri-updater-signing-env.sh"

TEST_ROOT="$ROOT/fixtures/updater-test-local"
PAYLOAD_VERSION="${PAYLOAD_VERSION:-0.5.1-test}"
PORT="${PORT:-18765}"

mkdir -p "$TEST_ROOT/app-data"

echo "== Build localhost updater payload app ($PAYLOAD_VERSION)"
bash "$ROOT/scripts/build-updater-test-payload-app.sh"

PAYLOAD_APP="$TEST_ROOT/Versefolio-0.5.1-test-payload.app"
PACK_SRC="$PAYLOAD_APP"
WRAP_STAGE=""
if [[ "${VALIDATE_LOCAL_WRAP:-}" == "1" ]]; then
  DATA_ABS="$(cd "$TEST_ROOT/app-data" && pwd)"
  WRAP_STAGE="$(mktemp -d)"
  cleanup_wrap() { rm -rf "$WRAP_STAGE"; }
  trap cleanup_wrap EXIT
  ditto --norsrc --noextattr --noacl "$PAYLOAD_APP" "$WRAP_STAGE/payload.app"
  bash "$ROOT/scripts/wrap-mac-app-isolated-launch.sh" "$WRAP_STAGE/payload.app" "$DATA_ABS"
  bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$WRAP_STAGE/payload.app" "wrapped payload (pack staging)"
  PACK_SRC="$WRAP_STAGE/payload.app"
  PACK_BIN="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$PACK_SRC")"
  bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$PACK_BIN" localhost "payload pack input"
  echo "  (tar will include isolated launcher; cached payload app left unwrapped)"
fi

PAYLOAD="$TEST_ROOT/Versefolio_${PAYLOAD_VERSION}_aarch64.app.tar.gz"
bash "$ROOT/scripts/pack-macos-updater-tar.sh" "$PAYLOAD" "$PACK_SRC"
bash "$ROOT/scripts/verify-updater-tar-layout.sh" "$PAYLOAD" "Versefolio.app" "0.5.1-test payload"
npx tauri signer sign --app-version "$PAYLOAD_VERSION" "$PAYLOAD"
SIG_FILE="${PAYLOAD}.sig"
SIGNATURE="$(cat "$SIG_FILE")"

MANIFEST="$TEST_ROOT/updater-manifest.json"
PAYLOAD_URL="http://127.0.0.1:${PORT}/$(basename "$PAYLOAD")"
python3 - "$MANIFEST" "$PAYLOAD_VERSION" "$PAYLOAD_URL" "$SIG_FILE" <<'PY'
import json, sys
from pathlib import Path
manifest, version, url, sig_path = sys.argv[1:5]
signature = Path(sig_path).read_text()
doc = {
    "version": version,
    "notes": "Local updater test payload (not published).",
    "pub_date": "2026-12-31T00:00:00Z",
    "platforms": {
        "darwin-aarch64": {
            "url": url,
            "signature": signature,
        }
    },
}
Path(manifest).write_text(json.dumps(doc, indent=2) + "\n")
print("Wrote", manifest)
PY

echo "== Verify signature on payload"
set +e
bash "$ROOT/scripts/tauri-signer-verify.sh" "$PAYLOAD" "$SIG_FILE"
SIG_ST=$?
set -e
case "$SIG_ST" in
  0)
    echo "  OK valid signature verifies"
    corrupt="$TEST_ROOT/.corrupt-payload.bin"
    cp "$PAYLOAD" "$corrupt"
    printf '\xFF' | dd of="$corrupt" bs=1 seek=64 count=1 conv=notrunc 2>/dev/null
    set +e
    bash "$ROOT/scripts/tauri-signer-verify.sh" "$corrupt" "$SIG_FILE"
    corrupt_st=$?
    set -e
    if [[ "$corrupt_st" -eq 0 ]]; then
      echo "ERROR: Corrupted payload must not verify" >&2
      exit 1
    fi
    echo "  OK corrupted payload rejected by signer verify"
    rm -f "$corrupt"
    ;;
  2)
    echo "  SKIP: npx tauri signer verify not available (no automated corrupt-byte check)"
    ;;
  *)
    echo "ERROR: Valid payload signature failed to verify" >&2
    exit 1
    ;;
esac

echo "== Manifest (Tauri format):"
cat "$MANIFEST"