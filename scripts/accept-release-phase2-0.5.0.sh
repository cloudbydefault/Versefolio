#!/usr/bin/env bash
# Phase 2 only: localhost updater acceptance (skip Phase 1 production upgrade).
set -euo pipefail
export ACCEPTANCE_PHASE2_ONLY=1
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
exec bash "$ROOT/scripts/accept-release-0.5.0.sh"