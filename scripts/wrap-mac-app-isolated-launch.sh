#!/usr/bin/env bash
# Test-only: replace Contents/MacOS/versefolio with a launcher that always sets
# VERSEFOLIO_APP_DATA_DIR and refuses to start without the acceptance marker.
# Usage: wrap-mac-app-isolated-launch.sh /abs/path/Versefolio.app /abs/path/app-data
set -euo pipefail

APP="${1:?app bundle}"
DATA_DIR="${2:?isolated app-data directory}"

if [[ ! -d "$APP" ]]; then
  echo "ERROR: Missing app bundle: $APP" >&2
  exit 1
fi

DATA_DIR="$(cd "$DATA_DIR" && pwd)"
APP="$(cd "$(dirname "$APP")" && pwd)/$(basename "$APP")"
MACOS="$APP/Contents/MacOS"
BIN="$MACOS/versefolio"
REAL="$MACOS/versefolio-real"
MARKER_NAME=".versefolio-acceptance-isolated"

if [[ ! -x "$BIN" && ! -x "$REAL" ]]; then
  echo "ERROR: Missing executable in $MACOS" >&2
  exit 1
fi

if [[ -x "$BIN" && ! -f "$REAL" ]]; then
  mv "$BIN" "$REAL"
elif [[ -x "$REAL" ]]; then
  rm -f "$BIN"
else
  echo "ERROR: Unexpected MacOS layout in $MACOS" >&2
  exit 1
fi

cat > "$BIN" <<EOF
#!/bin/bash
set -euo pipefail
DATA_DIR='$DATA_DIR'
MARKER="\$DATA_DIR/$MARKER_NAME"
export VERSEFOLIO_APP_DATA_DIR="\$DATA_DIR"
if [[ ! -f "\$MARKER" ]]; then
  echo "ERROR: Refusing to start — isolated acceptance data is not prepared." >&2
  echo "  Expected marker: \$MARKER" >&2
  echo "  VERSEFOLIO_APP_DATA_DIR would have been: \$DATA_DIR" >&2
  echo "  Falling back to personal Application Support is not allowed for this test bundle." >&2
  exit 1
fi
exec "\$(dirname "\$0")/versefolio-real" "\$@"
EOF
chmod +x "$BIN"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
bash "$ROOT/scripts/sign-mac-app-adhoc.sh" "$APP"

echo "Wrapped isolated launcher: $APP"
echo "  VERSEFOLIO_APP_DATA_DIR=$DATA_DIR"
echo "  Required marker: $DATA_DIR/$MARKER_NAME"