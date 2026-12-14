#!/usr/bin/env bash
# Deprecated wrapper — use from repo root: npm run demo
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
exec bash "$ROOT/scripts/demo.sh"