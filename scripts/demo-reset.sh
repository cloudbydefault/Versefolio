#!/usr/bin/env bash
# Delete only the verified fictional demo app-data directory.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEMO_DIR="$ROOT/fixtures/demo-workspace/.app-data"
MARKER="$DEMO_DIR/.versefolio-demo-root"
PERSONAL="$HOME/Library/Application Support/com.cloudbydefault.versefolio"

if [[ ! -f "$MARKER" ]]; then
  echo "ERROR: Refusing reset — missing demo marker at $MARKER" >&2
  echo "This command only removes the fictional demo directory created by npm run demo." >&2
  exit 1
fi

if [[ "$(cd "$DEMO_DIR" && pwd -P)" == "$(cd "$PERSONAL" && pwd -P 2>/dev/null || echo __none__)" ]]; then
  echo "ERROR: Refusing reset — path matches personal Application Support." >&2
  exit 1
fi

rm -rf "$DEMO_DIR"
echo "Removed demo app data: $DEMO_DIR"