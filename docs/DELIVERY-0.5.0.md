# Delivery report — Versefolio 0.5.0

**Baseline:** published `v0.4.0-beta.2`. See the [release gate](RELEASE_GATE-0.5.0.md).

## Feature status

| Area | Status |
|------|--------|
| Prayer Journal + themes (schema **v7**) | Shipped |
| Edition-aware Scripture navigation | Shipped (`prayer-journal-v4`) |
| Build provenance + canonical packaging | Shipped |
| Tauri updater (production endpoint in `tauri.conf.json`) | Shipped |
| Native GUI acceptance | **Maintainer PASS** |
| Automated upgrade tests (isolated fixtures) | **PASS** |
| Updater E2E (local `0.5.1-test`) | **PASS** — seal intact during use after automatic restart and after normal quit |
| Installation on a personal Mac | **Maintainer PASS** via macOS **Open Anyway**; existing workspace and locally imported LSG annotations preserved |

## Automated validation (2026-12-31)

| Command | Result |
|---------|--------|
| `npm run validate:upgrade` | **PASS** (v5/v6 fixtures → v7, backup integrity) |
| `npm run validate:release-gate` | **PASS** (94 vitest, 57 rust lib, provenance, codesign, ZIP==updater binary) |
| `bash scripts/audit-release-safety.sh` | **PASS** |
| `npm run validate:updater-local` | **PASS** (signed `0.5.1-test` payload + manifest; GUI install **not** automated) |

```bash
npm run validate:release-gate      # after package:macos:release
npm run validate:upgrade
bash scripts/audit-release-safety.sh
```

Upgrade fixtures: `fixtures/upgrade-beta2-v5/` (never personal app data).

## Production artifacts

The original candidate is superseded: startup could create SQLite sidecars inside its signed bundle. The corrected [v0.5.0 release](https://github.com/cloudbydefault/Versefolio/releases/tag/v0.5.0) is built from the tagged source. See the release assets `build-provenance.json` and `SHA256SUMS.txt` for the exact commit, build timestamp, and artifact digests.

UI marker: **`prayer-journal-v4`**. Workspace schema: **v7** (embedded migrations).

ZIP and updater archive share the same `versefolio` binary (enforced by `validate-release-gate.sh`).

Publish the generated `release/0.5.0/updater-manifest.json` on `updater-channel-beta` only after verifying the downloadable versioned release assets.

## macOS Gatekeeper

Adhoc-signed, **not notarized**. Users follow **Open Anyway** — documented in release notes. `package-macos-release.sh` runs `codesign --verify` on extracted ZIP and `spctl` (expect reject for adhoc).