#!/usr/bin/env bash
# Verify a minisign/Tauri updater signature. Exit 0 = valid, 1 = invalid, 2 = verify CLI unavailable.
set -euo pipefail
FILE="${1:?payload}"
SIG="${2:?signature file}"
if ! npx tauri signer --help 2>&1 | grep -qE '(^|[[:space:]])verify([[:space:]]|$)'; then
  exit 2
fi
npx tauri signer verify "$FILE" "$SIG"