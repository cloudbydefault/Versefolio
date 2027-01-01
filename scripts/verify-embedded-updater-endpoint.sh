#!/usr/bin/env bash
# Assert updater endpoint baked into a Versefolio macOS binary (strings scan).
set -euo pipefail
BIN="${1:?path to versefolio or versefolio-real}"
MODE="${2:?localhost|production}"
LABEL="${3:-}"

[[ -f "$BIN" ]] || { echo "ERROR: Missing binary: $BIN" >&2; exit 1; }

LOCAL_URL="http://127.0.0.1:18765/updater-manifest.json"
PROD_URL="https://github.com/cloudbydefault/Versefolio/releases/download/updater-channel-beta/updater-manifest.json"

STR_DUMP="$(mktemp)"
trap 'rm -f "$STR_DUMP"' EXIT
strings "$BIN" >"$STR_DUMP"

has_local=0
has_prod=0
if grep -Fq "$LOCAL_URL" "$STR_DUMP"; then has_local=1; fi
if grep -Fq "$PROD_URL" "$STR_DUMP"; then has_prod=1; fi

prefix="== updater endpoint"
[[ -n "$LABEL" ]] && prefix="$prefix ($LABEL)"
echo "$prefix: $(basename "$BIN")"

case "$MODE" in
  localhost)
    if [[ "$has_local" -ne 1 ]]; then
      echo "ERROR: Binary missing embedded localhost updater endpoint:" >&2
      echo "  expected: $LOCAL_URL" >&2
      exit 1
    fi
    if [[ "$has_prod" -eq 1 ]]; then
      echo "ERROR: Binary also embeds production GitHub updater endpoint (wrong build/cache)." >&2
      echo "  found: $PROD_URL" >&2
      exit 1
    fi
    echo "OK localhost updater endpoint embedded"
    ;;
  production)
    if [[ "$has_prod" -ne 1 ]]; then
      echo "ERROR: Production binary missing GitHub updater endpoint." >&2
      exit 1
    fi
    if [[ "$has_local" -eq 1 ]]; then
      echo "ERROR: Production binary must not embed localhost updater endpoint." >&2
      exit 1
    fi
    echo "OK production updater endpoint embedded"
    ;;
  *)
    echo "ERROR: Unknown mode $MODE" >&2
    exit 1
    ;;
esac