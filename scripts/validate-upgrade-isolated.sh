#!/usr/bin/env bash
# Isolated workspace upgrade validation (never touches personal Application Support).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "== Upgrade fixtures (schema v5 / populated v6 → v7)"
test -f "$ROOT/fixtures/upgrade-beta2-v5/workspace.sqlite"
test -f "$ROOT/fixtures/upgrade-beta2-v5/workspace-v6-populated.sqlite"

echo "== Rust upgrade / backup tests"
(
  cd "$ROOT/src-tauri"
  cargo test --test workspace_upgrade_beta2_to_v7 --test workspace_upgrade_preservation \
    --test workspace_backup_integrity --test workspace_prayer_v6 --test workspace_prayer_v7
)

echo "OK isolated upgrade validation passed."