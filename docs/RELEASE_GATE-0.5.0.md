# Release gate — Versefolio 0.5.0

Publish only after automated release validation and native acceptance pass.

## Automated (run locally)

```bash
npm run validate:release-gate
bash scripts/validate-upgrade-isolated.sh
bash scripts/audit-release-safety.sh
```

## Signed bundle runtime gate

The earlier 0.5.0 candidate is superseded: both bundled databases were in
WAL mode, and the application could add SQLite sidecars inside its own seal.
Builds now checkpoint generated resources before bundling, package them in
DELETE journal mode, and open the signed copies as immutable. Writable SQLite
connections use the installed copies under app-data.

```bash
bash scripts/verify-release-runtime.sh   # production ZIP, fresh isolated v6 fixture
npm run accept:release:phase2            # localhost install and automatic restart
```

In each app, use Reader, Search and Library/Diagnostics, then quit normally.
Require strict codesign and no bundled SQLite sidecars before use, while the
app runs, and after normal quit (including after updater restart). Do not
repair a used app by removing sidecars or signing it again. The extracted ZIP
runtime check does not replace the real quarantined download / Open Anyway test.

## Guided local acceptance (reproduction)

Single orchestrator (automated preflight + isolated launches + manual checkpoints):

```bash
npm run accept:release
```

Reuses a baseline only if its bundle passes SQLite and strict seal checks. Updater signing uses the same empty-password config as `package:macos:release` (`scripts/tauri-updater-signing-env.sh`).

**Phase 2 only** (after Phase 1 PASS; keeps existing `fixtures/updater-test-local/app-data` unless `ACCEPTANCE_RESET_UPDATER_DATA=1`):

```bash
npm run accept:release:phase2
```

After tooling changes that affect the payload app version or updater archives, run once with:

```bash
FORCE_PAYLOAD_REBUILD=1 npm run accept:release:phase2
```

Restores the **0.5.0** localhost client from baseline before each run; payload is a compiled **0.5.1-test** app (not a relabeled production build).

Updater archives are built with `scripts/pack-macos-updater-tar.sh` (no AppleDouble / `._*` entries). Repack production updater only: `bash scripts/repack-release-updater-tar.sh`.

| Check | Command / artifact | Result |
|--------|-------------------|--------|
| Vitest | `npm test` | **PASS** (94) — 2026-12-31 |
| Rust lib and bundled SQLite tests | `cargo test --lib`; `cargo test --test bundled_sqlite` | **PASS** (57 + 3) — 2026-12-31 |
| Upgrade v5/v6 → v7 | `validate-upgrade-isolated.sh` | **PASS** — 2026-12-31 |
| Release safety audit | `audit-release-safety.sh` | **PASS** — 2026-12-31 |
| UI marker `prayer-journal-v4` | `build_provenance.json` / verify script | **PASS** — 2026-12-31 |
| Clean tagged source | `validate-release-gate.sh` | Required for publication; see release asset `build-provenance.json` |
| ZIP vs updater same binary | `validate-release-gate.sh` | **PASS** |
| Packaged frontend verify | `verify-packaged-frontend.sh` | **PASS** |

## Manual — upgrade preservation (isolated)

Never use personal Application Support.

| Step | PASS? |
|------|-------|
| Copy `fixtures/upgrade-beta2-v5/workspace-v6-populated.sqlite` to temp app-data | |
| Launch `release/0.5.0/Versefolio.app` with `VERSEFOLIO_APP_DATA_DIR` set | |
| Confirm 5 Spaces, highlights, notes, tags intact; schema **v7** in diagnostics | |
| `workspace.sqlite.backup-*` present; restore preview rejects downgrade | |

## Manual — automatic updater (local only)

**Do not upload `0.5.1-test` to GitHub.**

```bash
# Terminal A
bash scripts/validate-updater-local.sh
cd fixtures/updater-test-local && python3 -m http.server 18765

# Terminal B — one-time test client (localhost manifest)
bash scripts/build-updater-test-client.sh
export VERSEFOLIO_APP_DATA_DIR="$PWD/fixtures/updater-test-local/app-data"
mkdir -p "$VERSEFOLIO_APP_DATA_DIR"
# seed: copy upgrade-beta2-v5 populated DB + run 0.5.0 once to add prayer data, or use demo seed in isolated dir
VERSEFOLIO_APP="$PWD/fixtures/updater-test-local/Versefolio-updater-test-client.app" npm run demo
```

| Scenario | Expected | PASS? |
|----------|----------|-------|
| Check for updates (server up) | Offers **0.5.1-test**, release notes | |
| Install update | Backup sidecar, restart, version **0.5.1-test** | |
| Post-update data | Spaces, prayer cards, custom themes, journal preserved | |
| Invalid signature | Corrupt `.tar.gz` byte → reject | |
| Offline | Airplane mode → graceful error | |
| Interrupted download | Cancel mid-download → no partial install | |
| Downgrade manifest | Version `< 0.5.0` → reject | |

## Production package (after gate)

Artifacts under `release/0.5.0/`:

- `Versefolio_0.5.0_macos_aarch64.app.zip`
- `SHA256SUMS.txt`
- `Versefolio_0.5.0_aarch64.app.tar.gz` + `.sig`
- `build-provenance.json`
- `Versefolio.app` (copy for local smoke)

Publish the [v0.5.0 assets](https://github.com/cloudbydefault/Versefolio/releases/tag/v0.5.0), verify the downloaded archives, and only then publish the generated `release/0.5.0/updater-manifest.json` on `updater-channel-beta`.

## Final native acceptance

- **Pass (maintainer):** installation on a personal Mac via **System Settings → Privacy & Security → Open Anyway**. Existing workspace and annotations for a locally imported LSG edition were preserved.
- **Pass (isolated localhost updater):** automatic `0.5.1-test` restart, same-schema backup and workspace preservation, and strict bundle signature intact through normal use and quit.