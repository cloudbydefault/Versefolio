#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TAR="${1:?updater tar.gz}"
APP_NAME="${2:-Versefolio.app}"
LABEL="${3:-}"

LIST="$(tar -tzf "$TAR")"
if grep -Eq '(^|/)\._' <<<"$LIST"; then
  echo "ERROR: AppleDouble entries in $TAR" >&2
  grep -E '(^|/)\._' <<<"$LIST" >&2
  exit 1
fi

EXTRACT="$(mktemp -d)"
trap 'rm -rf "$EXTRACT"' EXIT
tar -xzf "$TAR" -C "$EXTRACT"

APP_PATH="$EXTRACT/$APP_NAME"
if [[ ! -d "$APP_PATH/Contents/MacOS" ]]; then
  echo "ERROR: Expected bundle layout ${APP_NAME}/Contents/MacOS" >&2
  exit 1
fi

VERIFY_LABEL="${LABEL:-updater extract}"
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$APP_PATH" "$VERIFY_LABEL"

echo "OK updater tar layout + codesign: $TAR"