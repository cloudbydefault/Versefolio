#!/usr/bin/env bash
# Create a Tauri-compatible macOS updater .tar.gz from a sealed .app (no AppleDouble).
set -euo pipefail

OUT_TAR="${1:?output .tar.gz path}"
APP_SRC="${2:?input Versefolio.app path}"

if [[ ! -d "$APP_SRC" ]]; then
  echo "ERROR: Missing app bundle: $APP_SRC" >&2
  exit 1
fi

ARCHIVE_APP_NAME="${ARCHIVE_APP_NAME:-Versefolio.app}"
STAGE="$(mktemp -d)"
cleanup() { rm -rf "$STAGE"; }
trap cleanup EXIT

export COPYFILE_DISABLE=1
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
python3 "$ROOT/scripts/bundled-databases.py" --app "$APP_SRC"
ditto --norsrc --noextattr --noacl "$APP_SRC" "$STAGE/$ARCHIVE_APP_NAME"

find "$STAGE" \( -name '._*' -o -name '.DS_Store' \) -delete

bash "$ROOT/scripts/sign-mac-app-adhoc.sh" "$STAGE/$ARCHIVE_APP_NAME"
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$STAGE/$ARCHIVE_APP_NAME" "pre-pack"

mkdir -p "$(dirname "$OUT_TAR")"
rm -f "$OUT_TAR"

excludes=(--exclude='._*' --exclude='.DS_Store')
if tar --no-mac-metadata -cf /dev/null /dev/null 2>/dev/null; then
  tar --no-mac-metadata -czf "$OUT_TAR" "${excludes[@]}" -C "$STAGE" "$ARCHIVE_APP_NAME"
else
  ( cd "$STAGE" && COPYFILE_DISABLE=1 tar -czf "$OUT_TAR" "${excludes[@]}" "$ARCHIVE_APP_NAME" )
fi

LIST="$(tar -tzf "$OUT_TAR")"
if grep -Eq '(^|/)\._' <<<"$LIST"; then
  echo "ERROR: AppleDouble (._*) entries remain in $OUT_TAR" >&2
  grep -E '(^|/)\._' <<<"$LIST" >&2
  exit 1
fi

if ! grep -Fq "$ARCHIVE_APP_NAME/Contents/MacOS/" <<<"$LIST"; then
  echo "ERROR: Archive missing ${ARCHIVE_APP_NAME}/Contents/MacOS/*" >&2
  exit 1
fi

echo "Packed updater archive: $OUT_TAR ($(wc -l <<<"$LIST" | tr -d ' ') entries)"