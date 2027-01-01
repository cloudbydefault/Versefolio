# Validation report — Versefolio 0.5.0 (local)

Date: 2026-12-31 (Prayer Journal GUI + packaging provenance pass). **No GitHub publication.** Version **0.5.0** retained. Public `updater-channel-beta` manifest **unchanged**.

## Stale GUI incident (root cause, fixed)

Maintainer acceptance matched **old embedded frontend**, not missing source edits. Causes:

1. **`CARGO_TARGET_DIR=src-tauri/target` was relative** — `tauri build` runs with `cwd=src-tauri`, so Cargo wrote bundles under **`src-tauri/src-tauri/target/...`** while `package-macos-release.sh` copied from **`src-tauri/target/...`** (stale binary).
2. **`release/0.5.0/Versefolio.app` on disk could diverge** from the ZIP (older `cp` artifact); maintainer could also launch **`/Applications/Versefolio.app`** (older install).

**Fixes:** `scripts/tauri-bundle-app.sh` forces absolute `CARGO_TARGET_DIR=$ROOT/src-tauri/target`, `cargo clean -p versefolio` before bundle, `scripts/verify-packaged-frontend.sh` (marker `prayer-journal-v2` + `frontend_main_sha256`), release copy SHA check, build provenance in About + `demo.sh` preflight.

**Post-fix packaging (executed):** ZIP SHA-256 `362d07920d32ec84a18739d9092cd5ad9cb72387cf5eff993a5b788eb3041bc1`; build commit **`d012048`** embedded in About (UI marker `prayer-journal-v2`, frontend main sha `7c76aefdd8ab…`). Executable SHA matches across `src-tauri/target/...`, `release/0.5.0/...`, and updater `.tar.gz` extract.

## Automated tests (executed)

| Command | Result |
|---------|--------|
| `npm test` | **84** passed |
| `npm run build` + `write-build-provenance.mjs` | Pass |
| `scripts/verify-packaged-frontend.sh` | Pass (after `npm run package:macos:release`) |
| `cargo test --lib` | **56** passed |
| `cargo test --test workspace_prayer_v6` | **5** passed (prayer/journal updates, v5→v6 fixture tolerant of demo already at v6) |
| `cargo test --test workspace_backup_integrity` | **3** passed |
| `cargo test --test workspace_upgrade_preservation` | **1** passed |

## Data preservation (automated)

- **Online Backup API** via `rusqlite::backup::Backup` + WAL checkpoint in `sqlite_file_backup`.
- **`PRAGMA integrity_check`** on every backup destination (`sqlite_file_backup_verified`, `backup_workspace_db`, user backup export).
- **Migration v4/v6** aborts if pre-migration `backup_workspace_db` fails (no silent `let _ =`).
- **Startup migration** ( `state.rs` ) already errors if pre-upgrade backup fails.
- **v5 demo fixture → v6:** spaces, items, notes, highlights, tags counts **unchanged** (`workspace_upgrade_preservation.rs`).
- **Backup restore:** pre-migrate backup file opens at schema **v5** with identical counts.

## macOS packaging (executed)

| Artifact | Path |
|----------|------|
| Sealed `.app` | `release/0.5.0/Versefolio.app` |
| Manual ZIP | `release/0.5.0/Versefolio_0.5.0_macos_aarch64.app.zip` |
| SHA-256 sums | `release/0.5.0/SHA256SUMS.txt` |
| Signed updater tar | `release/0.5.0/Versefolio_0.5.0_aarch64.app.tar.gz` + `.sig` |

**ZIP extract:** `codesign --verify --deep --strict` **pass** before and after simulated quarantine (`com.apple.quarantine`). No “damaged” signature regression.

**Updater signature format:** `.sig` file is full minisign payload; manifest `platforms.darwin-aarch64.signature` must contain that string (see `fixtures/updater-test-local/updater-manifest.json`).

## Demo workspace (executed)

`seed_demo_workspace --force` with `demo_seed_version = 2026.5-demo-prayer-1` seeds four prayer cards (Family, Spiritual growth, Thanksgiving, Health) with multiple prayers, journal kinds, colors, international locations, Scripture links, and one answered prayer.

## Scripture → Prayer card (implemented)

- Reader/Search **Selection toolbar → Add to Prayer card**
- Dialog: pick existing card or create new → `prayer_card_attach_scripture`

## Prayer Journal GUI refinement (0.5.0, this pass)

- **Edit card from detail:** `PrayerCardFormDialog` mounted on shared `PrayerJournalWorkspace` shell (fixes stale dialog after navigating to All cards).
- **Unified card form:** `PrayerCardFormDialog` (~480–560px, theme chips, location fieldset, accent palette).
- **Editable prayers:** pencil → `PrayerItemEditDialog` (`prayer_item_update` with date + answered/reopen).
- **Editable journal:** Edit/Delete with confirm → `JournalEntryEditDialog` (type, date, text, location, scripture refs).
- **Limitation:** journal entries have no separate “linked prayer” field in workspace schema v6; associated prayer is not editable in UI.

---

## Not actually tested in this run (manual / GUI)

| Item | Notes |
|------|--------|
| **Native GUI** full Prayer Journal UX | Edit card on first click, modals in light/dark, short window scroll, pencil flows — **not run by agent**; structure/regression covered by automated tests above |
| **Reader attach flow** in running app | Implemented; not exercised in automated GUI run |
| **Manual app replace** beta.2 → 0.5.0 | Logic covered by migration tests; **drag to Applications** not run here |
| **Live automatic updater install** | Requires GUI app built with `tauri.updater-local-test.conf.json`, local HTTP server (`scripts/validate-updater-local.sh`), **Download and restart** |
| **Invalid signature** | Procedure documented; not executed against running updater UI |
| **Interrupted download** | Not simulated |
| **Offline update check** | Not run against live app |
| **Downgrade rejection** | Not run against live app (manifest edit to lower version documented) |
| **Developer ID / notarization** | Still deferred; Open Anyway path unchanged |
| **Personal workspace** | Not touched |

## Local updater test procedure (isolated)

1. `npm run package:macos:release` (production endpoint embedded).
2. `bash scripts/validate-updater-local.sh` → manifest + `0.5.1-test` payload under `fixtures/updater-test-local/`.
3. `cd fixtures/updater-test-local && python3 -m http.server 18765`
4. Build one client with test config:
   `npm run tauri -- build --config src-tauri/tauri.updater-local-test.conf.json --bundles app`
   then run through `package-macos-release.sh` codesign steps on that bundle (or extend script).
5. Launch with isolated data: `npm run demo` (uses `release/0.5.0/Versefolio.app` when newest).

## Demo launch command

From repository root (seeds demo if needed, isolated app data):

```bash
npm run demo
```

Equivalent:

```bash
bash scripts/demo.sh
```

Uses `VERSEFOLIO_APP_DATA_DIR=fixtures/demo-workspace/.app-data` inside the script (never personal Application Support).

Preferred (validates embedded frontend before launch):

```bash
cd ~/Developer/Versefolio-Public
VERSEFOLIO_APP="$PWD/release/0.5.0/Versefolio.app" npm run demo
```

In **Library → diagnostics**, confirm **Build commit**, **Frontend bundle** SHA, **UI marker** `prayer-journal-v2`, and **Running executable** path match the bundle you launched.

## Checksums (0.5.0 package build)

See `release/0.5.0/SHA256SUMS.txt` on disk after `npm run package:macos:release`.