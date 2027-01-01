#!/usr/bin/env bash
# Guided local acceptance for Versefolio 0.5.0 release gates (no publish, no production manifest).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/tauri-updater-signing-env.sh
source "$ROOT/scripts/tauri-updater-signing-env.sh"
VERSION="$(node -p "require('./package.json').version")"
PROD_APP="$ROOT/release/$VERSION/Versefolio.app"
UPGRADE_DATA="$ROOT/fixtures/acceptance-0.5.0/upgrade-app-data"
UPDATER_DATA="$ROOT/fixtures/updater-test-local/app-data"
UPDATER_ROOT="$ROOT/fixtures/updater-test-local"
CLIENT_APP="$UPDATER_ROOT/Versefolio-updater-test-client.app"
PORT="${PORT:-18765}"
MARKER_TEXT="Versefolio 0.5.0 local acceptance — fictional data only. Safe to delete."
ACCEPT_MARKER=".versefolio-acceptance-isolated"
SERVER_PID=""

cleanup() {
  if [[ -n "$SERVER_PID" ]] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

write_acceptance_marker() {
  local dir="$1"
  printf '%s\n' "$MARKER_TEXT" >"$dir/$ACCEPT_MARKER"
}

prepare_upgrade_workspace() {
  rm -rf "$UPGRADE_DATA"
  mkdir -p "$UPGRADE_DATA"
  cp "$ROOT/fixtures/upgrade-beta2-v5/workspace-v6-populated.sqlite" "$UPGRADE_DATA/workspace.sqlite"
  write_acceptance_marker "$UPGRADE_DATA"
}

prepare_updater_workspace() {
  rm -rf "$UPDATER_DATA"
  mkdir -p "$UPDATER_DATA"
  cp "$ROOT/fixtures/upgrade-beta2-v5/workspace-v6-populated.sqlite" "$UPDATER_DATA/workspace.sqlite"
  write_acceptance_marker "$UPDATER_DATA"
}

start_local_updater_server() {
  if [[ -n "$SERVER_PID" ]] && kill -0 "$SERVER_PID" 2>/dev/null; then
    bash "$ROOT/scripts/preflight-local-updater-http.sh"
    return 0
  fi
  if lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then
    echo "== Port $PORT already in use — verifying served localhost updater manifest"
    if bash "$ROOT/scripts/preflight-local-updater-http.sh"; then
      echo "OK using existing HTTP server on 127.0.0.1:${PORT}"
      return 0
    fi
    echo "ERROR: Port $PORT is in use but manifest/payload preflight failed." >&2
    echo "  Serve fixtures from: cd $UPDATER_ROOT && python3 -m http.server $PORT --bind 127.0.0.1" >&2
    exit 1
  fi
  ( cd "$UPDATER_ROOT" && exec python3 -m http.server "$PORT" --bind 127.0.0.1 ) &
  SERVER_PID=$!
  sleep 0.5
  bash "$ROOT/scripts/preflight-local-updater-http.sh"
  echo "OK local updater server on http://127.0.0.1:${PORT}/ (pid $SERVER_PID)"
}

verify_updater_test_client_endpoint() {
  local bin
  bin="$(bash "$ROOT/scripts/resolve-mac-app-real-binary.sh" "$CLIENT_APP")"
  bash "$ROOT/scripts/verify-embedded-updater-endpoint.sh" "$bin" localhost "updater test client"
}

negative_updater_signer_check() {
  echo "== Automated negative updater checks (signature)"
  local payload="$UPDATER_ROOT/Versefolio_${PAYLOAD_VERSION:-0.5.1-test}_aarch64.app.tar.gz"
  local sig="${payload}.sig"
  [[ -f "$payload" && -f "$sig" ]] || {
    echo "ERROR: Missing local updater payload $payload" >&2
    exit 1
  }
  set +e
  bash "$ROOT/scripts/tauri-signer-verify.sh" "$payload" "$sig"
  local st=$?
  set -e
  case "$st" in
    0)
      echo "  OK valid signature verifies"
      local corrupt="$UPDATER_ROOT/.corrupt-payload.bin"
      cp "$payload" "$corrupt"
      printf '\xFF' | dd of="$corrupt" bs=1 seek=64 count=1 conv=notrunc 2>/dev/null
      set +e
      bash "$ROOT/scripts/tauri-signer-verify.sh" "$corrupt" "$sig"
      local cst=$?
      set -e
      if [[ "$cst" -eq 0 ]]; then
        echo "ERROR: Corrupted payload should not verify" >&2
        exit 1
      fi
      echo "  OK corrupted payload rejected by signer verify"
      rm -f "$corrupt"
      ;;
    2) echo "  SKIP: npx tauri signer verify not available (no automated corrupt-byte check)" ;;
    *) echo "ERROR: Valid payload signature failed to verify" >&2; exit 1 ;;
  esac
}

app_bundle_short_version() {
  local app="$1"
  plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist"
}

client_processes_running() {
  pgrep -f "$CLIENT_APP/Contents/MacOS" >/dev/null 2>&1
}

wait_for_setup() {
  local version="$1" first_line="$2" seconds="$3"
  local log="$UPDATER_DATA/versefolio-lifecycle.log"
  local deadline=$((SECONDS + seconds)) pid
  while (( SECONDS < deadline )); do
    pid="$(awk -v first="$first_line" -v version="$version" \
      'NR >= first && $3 == "setup_ok" && $4 == "version=" version {
        split($2, fields, "="); pid = fields[2]
      } END { if (pid) print pid }' "$log" 2>/dev/null || true)"
    if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
      READY_PID="$pid"
      echo "OK Versefolio $version initialized in isolated app-data (pid $pid)"
      return 0
    fi
    sleep 1
  done
  echo "ERROR: Did not observe running Versefolio $version completing setup in $UPDATER_DATA" >&2
  return 1
}

wait_for_client_quit() {
  local deadline=$((SECONDS + 1800))
  while (( SECONDS < deadline )); do
    if ! client_processes_running; then
      return 0
    fi
    sleep 1
  done
  echo "ERROR: Timed out waiting for Versefolio test client to quit" >&2
  return 1
}

run_phase2_update_session() {
  local launcher="$CLIENT_APP/Contents/MacOS/versefolio"
  local log="$UPDATER_DATA/versefolio-lifecycle.log"
  local first_line=1
  if [[ -f "$log" ]]; then
    first_line=$(( $(wc -l < "$log") + 1 ))
  fi
  bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$CLIENT_APP" "before launch"
  "$launcher" &
  local child=$!
  wait_for_setup "$VERSION" "$first_line" 30
  bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$CLIENT_APP" "while $VERSION is running"
  echo "Initial seal verified. Install the localhost update now."
  local launch_exit=0
  wait "$child" || launch_exit=$?
  if [[ "$launch_exit" -ne 0 && "$launch_exit" -ne 143 ]]; then
    echo "ERROR: Test client exited abnormally during update (code $launch_exit)" >&2
    latest_versefolio_crash_hint
    exit 1
  fi
  verify_updater_install_applied "$BINARY_SHA_BEFORE"
  wait_for_setup "0.5.1-test" "$first_line" 30
  verify_updater_test_client_endpoint
  bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$CLIENT_APP" "while restarted 0.5.1-test is running"
  echo ""
  echo "Update applied (binary changed). Server still on 127.0.0.1:${PORT}."
  echo "Use Reader, Search and Library/Diagnostics in the restarted app, then quit (⌘Q)."
  wait_for_client_quit
  if ! grep -Fq "pid=$READY_PID exit version=0.5.1-test" "$log"; then
    echo "ERROR: Restarted Versefolio did not exit normally." >&2
    return 1
  fi
}

print_negative_updater_manual_steps() {
  local manifest="$UPDATER_ROOT/updater-manifest.json"
  local good="$UPDATER_ROOT/updater-manifest.json.good-restore"
  cp -f "$manifest" "$good"
  cat <<EOF

MANUAL negative updater scenarios (after happy-path update):
  • **Invalid signature in app:** corrupt one byte in:
      $UPDATER_ROOT/Versefolio_0.5.1-test_aarch64.app.tar.gz
    then Check for updates → must reject. Regenerate with:
      VALIDATE_LOCAL_WRAP=1 bash scripts/validate-updater-local.sh
  • **Downgrade:** run:
      python3 -c 'import json; p="$manifest"; d=json.load(open(p)); d["version"]="0.4.0-beta.2"; json.dump(d,open(p,"w"),indent=2); print("staged downgrade")'
    Check for updates → must reject. Restore:
      cp "$good" "$manifest"
  • **Offline:** disable network → Check for updates → graceful error.
  • **Interrupted download:** cancel install mid-progress → no partial install.
EOF
}

print_zip_acceptance_instructions() {
  local zip="$ROOT/release/$VERSION/Versefolio_${VERSION}_macos_aarch64.app.zip"
  cat <<EOF

================================================================================
PHASE 3 — Production ZIP install (genuine quarantine + Open Anyway)
================================================================================
Codesign on an extracted copy is not full installation acceptance. Use a real
download flow:

  1. Quit Versefolio completely (including menu bar).
  2. Copy the release ZIP to a quarantine location, e.g. Desktop or Downloads:
       cp "$zip" ~/Downloads/
  3. Extract in Finder (double-click the ZIP). macOS applies quarantine.
  4. First open attempt on Versefolio.app should be blocked by Gatekeeper.
  5. System Settings → Privacy & Security → Open Anyway (adhoc build; not notarized).
  6. Confirm About shows version $VERSION, UI marker prayer-journal-v4, and that
     the app uses your normal Application Support (this phase intentionally
     uses personal data — do not point VERSEFOLIO_APP_DATA_DIR here).

Optional verify (expect adhoc pass, spctl reject):
  codesign --verify --deep --strict /path/to/Versefolio.app

Artifact SHA-256 (ZIP):
  $(shasum -a 256 "$zip" 2>/dev/null | awk '{print $1}' || echo "run npm run package:macos:release")
EOF
}

pause_manual() {
  local msg="$1"
  echo ""
  echo "────────────────────────────────────────────────────────────────────────"
  echo "$msg"
  echo "────────────────────────────────────────────────────────────────────────"
  read -r -p "Press Enter when this step is complete (or Ctrl+C to abort)…"
}

latest_versefolio_crash_hint() {
  local latest
  latest="$(ls -t "$HOME/Library/Logs/DiagnosticReports/"*versefolio* 2>/dev/null | head -1 || true)"
  if [[ -n "$latest" ]]; then
    echo "  Latest crash report: $latest" >&2
  fi
}

# Release builds reject http updater endpoints unless dangerousInsecureTransportProtocol is set.
smoke_test_updater_client() {
  local launcher="$CLIENT_APP/Contents/MacOS/versefolio"
  [[ -x "$launcher" ]] || { echo "ERROR: Missing $launcher" >&2; exit 1; }
  write_acceptance_marker "$UPDATER_DATA"
  local err log
  err="$(mktemp)"
  log="$(mktemp)"
  set +e
  "$launcher" 2>"$err" >"$log" &
  local pid=$!
  sleep 2
  if kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null
    local code=0
  else
    wait "$pid"
    local code=$?
  fi
  set -e
  if [[ "$code" -eq 134 || "$code" -eq 101 ]] || grep -Fq "secure protocol" "$err" 2>/dev/null; then
    echo "ERROR: Updater test client failed startup smoke test (release HTTP updater config)." >&2
    cat "$err" >&2
    echo "  Rebuild only the test client: bash scripts/rebuild-updater-test-client-only.sh" >&2
    latest_versefolio_crash_hint
    rm -f "$err" "$log"
    exit 1
  fi
  if [[ "$code" -ne 0 ]]; then
    echo "ERROR: Updater test client exited during smoke test (code $code)." >&2
    cat "$err" >&2
    latest_versefolio_crash_hint
    rm -f "$err" "$log"
    exit 1
  fi
  rm -f "$err" "$log"
  echo "OK updater test client smoke test (localhost HTTP updater enabled)"
}

launch_isolated_app_and_wait() {
  local label="$1"
  local launcher="$2"
  set +e
  "$launcher"
  local code=$?
  set -e
  if [[ "$code" -ne 0 ]]; then
    echo "ERROR: $label exited unexpectedly (exit code $code)." >&2
    echo "  Validation stopped — fix the crash before continuing." >&2
    latest_versefolio_crash_hint
    exit 1
  fi
}

client_installed_binary_sha() {
  local app="$1"
  local real="$app/Contents/MacOS/versefolio-real"
  local bin="$app/Contents/MacOS/versefolio"
  if [[ -f "$real" ]]; then
    shasum -a 256 "$real" | awk '{print $1}'
  elif [[ -x "$bin" ]]; then
    shasum -a 256 "$bin" | awk '{print $1}'
  else
    echo "missing"
  fi
}

verify_updater_install_applied() {
  local before="$1"
  local after
  after="$(client_installed_binary_sha "$CLIENT_APP")"
  if [[ "$after" == "missing" ]]; then
    echo "ERROR: No installed binary found under $CLIENT_APP after update." >&2
    exit 1
  fi
  if [[ "$before" == "$after" ]]; then
    echo "ERROR: Updater install does not appear to have replaced the app binary." >&2
    echo "  SHA-256 before and after: $before" >&2
    echo "  If the UI reported an install error, fix the payload and retry Phase 2." >&2
    exit 1
  fi
  echo "OK updater replaced installed binary (sha256 $before -> $after)"
}

PHASE2_ONLY="${ACCEPTANCE_PHASE2_ONLY:-0}"

echo "================================================================================"
echo "Versefolio $VERSION — guided local release acceptance"
if [[ "$PHASE2_ONLY" == "1" ]]; then
  echo "Mode: Phase 2 only (updater); skipping production upgrade smoke."
fi
echo "Repository: $ROOT"
echo "================================================================================"

echo ""
if [[ "$PHASE2_ONLY" == "1" ]]; then
  echo "== Phase 2 preflight (updater archives)"
else
  echo "== Automated preflight"
  bash "$ROOT/scripts/audit-upgrade-fixtures-sqlite.sh"
  bash "$ROOT/scripts/validate-upgrade-isolated.sh"
fi

if [[ ! -d "$PROD_APP" ]]; then
  echo "ERROR: Missing sealed production app at $PROD_APP" >&2
  echo "Run: npm run package:macos:release" >&2
  exit 1
fi

if client_processes_running; then
  echo "ERROR: Quit the isolated updater test client before restoring its bundle." >&2
  exit 1
fi
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$PROD_APP" "production 0.5.0"
BASELINE="$UPDATER_ROOT/Versefolio-updater-test-client-0.5.0-baseline.app"
if ! bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$BASELINE" "cached baseline"; then
  echo "== Rebuilding isolated updater client (baseline missing or invalid)"
  bash "$ROOT/scripts/rebuild-updater-test-client-only.sh"
fi

if [[ -f "$UPDATER_DATA/workspace.sqlite" && "${ACCEPTANCE_RESET_UPDATER_DATA:-}" != "1" ]]; then
  echo "== Keeping existing updater app-data at $UPDATER_DATA"
  write_acceptance_marker "$UPDATER_DATA"
else
  prepare_updater_workspace
fi
bash "$ROOT/scripts/restore-updater-test-client.sh"
verify_updater_test_client_endpoint
smoke_test_updater_client

echo "== Preparing signed 0.5.1-test payload (compiled localhost config, not production relabel)"
FORCE_PAYLOAD_REBUILD="${FORCE_PAYLOAD_REBUILD:-0}" VALIDATE_LOCAL_WRAP=1 bash "$ROOT/scripts/validate-updater-local.sh"
bash "$ROOT/scripts/verify-updater-tar-layout.sh" "$UPDATER_ROOT/Versefolio_0.5.1-test_aarch64.app.tar.gz" "Versefolio.app" "acceptance payload"
start_local_updater_server
negative_updater_signer_check

if [[ "$PHASE2_ONLY" != "1" ]]; then
echo ""
echo "================================================================================"
echo "PHASE 1 — Production upgrade (sealed $VERSION app, v6 fixture → schema v7)"
echo "================================================================================"
prepare_upgrade_workspace
bash "$ROOT/scripts/acceptance-print-status.sh" "$PROD_APP" "$UPGRADE_DATA" "Before production launch (expected schema 6)"

cat <<EOF

MANUAL CLICKS (Phase 1):
  • Confirm Spaces, notes, highlights, and tags match the fictional fixture.
  • Library → Diagnostics: workspace schema should become **7** after first launch.
  • Quit the app when done (⌘Q).

Launching production app now (isolated app-data; demo seed disabled)…
EOF

# Phase 1 blocks until the user quits the production app.
VERSEFOLIO_APP="$PROD_APP" VERSEFOLIO_APP_DATA_DIR="$UPGRADE_DATA" bash "$ROOT/scripts/demo.sh"
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$PROD_APP" "production after quit"

bash "$ROOT/scripts/acceptance-print-status.sh" "$PROD_APP" "$UPGRADE_DATA" "After production quit (expect schema 7)"
bash "$ROOT/scripts/acceptance-verify-workspace.sh" "$UPGRADE_DATA"

echo ""
fi
echo "================================================================================"
echo "PHASE 2 — Automatic updater (localhost only; payload 0.5.1-test)"
echo "================================================================================"
bash "$ROOT/scripts/acceptance-print-status.sh" "$CLIENT_APP" "$UPDATER_DATA" "Before update (client $VERSION → offer 0.5.1-test)"

cat <<EOF

MANUAL CLICKS (Phase 2 — happy path):
  1. Library → **Check for updates** — expect **0.5.1-test** and release notes.
  2. Install update — expect workspace backup, restart, version **0.5.1-test**.
  3. After restart: Diagnostics → confirm same app-data path and preserved Spaces/prayer data.
  4. Quit the app.

Launching wrapped updater test client (survives automatic restart)…
EOF

SNAPSHOT_FILE="$UPDATER_DATA/.acceptance-pre-update-counts.json"
bash "$ROOT/scripts/workspace-snapshot.sh" "$UPDATER_DATA/workspace.sqlite" >"$SNAPSHOT_FILE"
echo "Pre-update workspace snapshot: $SNAPSHOT_FILE"
cat "$SNAPSHOT_FILE"

BINARY_SHA_BEFORE="$(client_installed_binary_sha "$CLIENT_APP")"
echo "Pre-update client version: $(app_bundle_short_version "$CLIENT_APP")"
echo "Pre-update installed binary SHA-256: $BINARY_SHA_BEFORE"

run_phase2_update_session

verify_updater_install_applied "$BINARY_SHA_BEFORE"
INSTALLED_VER="$(app_bundle_short_version "$CLIENT_APP")"
if [[ "$INSTALLED_VER" != "0.5.1-test" ]]; then
  echo "ERROR: Installed bundle version is $INSTALLED_VER, expected 0.5.1-test" >&2
  exit 1
fi
echo "OK installed bundle CFBundleShortVersionString=$INSTALLED_VER"
bash "$ROOT/scripts/acceptance-print-status.sh" "$CLIENT_APP" "$UPDATER_DATA" "After updater quit (0.5.1-test)"
bash "$ROOT/scripts/acceptance-verify-workspace.sh" "$UPDATER_DATA" "$SNAPSHOT_FILE" 7
if [[ ! -x "$CLIENT_APP/Contents/MacOS/versefolio" ]]; then
  echo "ERROR: Isolated launcher missing after update — payload may have replaced wrapper." >&2
  exit 1
fi
bash "$ROOT/scripts/verify-mac-app-codesign.sh" "$CLIENT_APP" "post-update client"

if [[ "$PHASE2_ONLY" == "1" ]]; then
  echo ""
  echo "================================================================================"
  echo "Phase 2 PASS — localhost updater (0.5.1-test), data preserved, client quit."
  echo "Local server stops on exit. Do not publish 0.5.1-test."
  echo "================================================================================"
else
  print_negative_updater_manual_steps
  pause_manual "Complete manual negative updater scenarios, then press Enter."

  print_zip_acceptance_instructions
  pause_manual "Complete Phase 3 ZIP / Open Anyway installation when ready."

  echo ""
  echo "================================================================================"
  echo "Acceptance workflow finished."
  echo "Record PASS in docs/RELEASE_GATE-0.5.0.md before publishing."
  echo "Do not upload 0.5.1-test or activate production updater-channel-beta."
  echo "================================================================================"
fi