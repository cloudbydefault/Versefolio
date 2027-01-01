#!/usr/bin/env bash
set -euo pipefail
APP="${1:?Versefolio.app}"
LABEL="${2:-}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
python3 "$ROOT/scripts/bundled-databases.py" --app "$APP"
echo "== codesign verify ${LABEL:+$LABEL }$APP"
codesign --verify --deep --strict --verbose=2 "$APP"
codesign -dv --verbose=2 "$APP" 2>&1 | grep -E 'Identifier=|Signature=|Sealed Resources' || true