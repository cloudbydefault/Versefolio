#!/usr/bin/env bash
# Shared Tauri updater signing environment (source from release / acceptance scripts).
# Do not print key material. Matches package-macos-release.sh behavior.
set -euo pipefail

export TAURI_SIGNING_PRIVATE_KEY_PATH="${TAURI_SIGNING_PRIVATE_KEY_PATH:-$HOME/.versefolio-updater/private.key}"

# Versefolio keys are generated with `CI=1 tauri signer generate` (no encryption password).
# When stdin is not a TTY, Tauri assumes an empty password if this variable is unset.
# Exporting empty explicitly avoids interactive prompts in automation.
if [[ -z "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD+x}" ]]; then
  export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
fi

if [[ ! -f "$TAURI_SIGNING_PRIVATE_KEY_PATH" ]]; then
  echo "ERROR: Missing updater private key at $TAURI_SIGNING_PRIVATE_KEY_PATH" >&2
  echo "  See docs/UPDATER.md (generate with CI=1, no password)." >&2
  return 1 2>/dev/null || exit 1
fi