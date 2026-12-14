# Technical publication delivery report (0.4.0-beta.1)

Date: 2026-12-14. Branch: `feature/full-corpus-search`. **No push, no remote repo, no release tag.**

## 1. Original repository preservation

| Item | Status |
|------|--------|
| Path | `~/Developer/Versefolio` |
| History rewrite | **Not performed** |
| `scripture.sqlite.pre-repair` blob | Still present (`5b3596d0693d26e06d9c9cc3e85d15c0148b40b9`, ~195 MiB) |
| Live user workspace (`workspace.sqlite`) | **Not modified** |
| Local datasets / `release/` gitignored artifacts | Preserved |

## 2. Sanitized publication repository

| Item | Value |
|------|--------|
| Path | `~/Developer/Versefolio-Public` |
| Mechanism | `git clone --local` from original, then `git filter-repo` **only in publication copy** |
| Removed paths (all refs) | `src-tauri/resources/scripture.sqlite.pre-repair`, `scripture.sqlite-journal`, `scripture-repair.sqlite-journal` |
| `git fsck` on publication repo | Clean (no dangling prohibited paths in `git rev-list`) |
| Source history | Commit graph **rewritten** in publication copy; file-level source history preserved where not filtered |

Proposed public name (not created): `cloudbydefault/Versefolio`.

## 3. Git history audit

| Check | Original | Publication |
|-------|----------|-------------|
| `.git` size (approx.) | **55M** | **1.0M** |
| Blobs > 100 MiB | `scripture.sqlite.pre-repair` | **None** (largest ~138 KiB GeoJSON) |
| `workspace.sqlite`, LSG JSONL data, credentials | Not found | Not found |
| Private `/Users/…` in committed sources | Not found | Not found |

Details: `docs/GIT_HISTORY_AUDIT.md` (original findings); publication repo post-filter re-check performed 2026-12-14.

## 4. Application licensing

- **MIT approved** for application source (cloudbydefault, 2026).
- Root `LICENSE`, `package.json` / `Cargo.toml` metadata, README badge updated.
- `THIRD_PARTY_NOTICES.md`, `docs/DATA_LICENSING.md`, `docs/LICENSING_MATRIX.md` state dataset boundaries.
- **Not legal clearance** — maintainer remains responsible for CC BY / CC BY-SA compliance (Theographic adaptations in `reference.sqlite`).

## 5. Packaging corrections

- Dev CLIs gated behind `required-features = ["dev-tools"]` — release `tauri build` ships **`versefolio` only** in `MacOS/` (verified clean-clone build).
- Tauri `resources` bundle: `LICENSE`, `THIRD_PARTY_NOTICES.md`, `docs/DATA_LICENSING.md`, `public/map/ATTRIBUTION.md`.
- Signing: **adhoc linker-signed** only; **not** notarized; no Apple Developer enrollment.

## 6. Embedded development paths

- `development_bundled_*_path()` corpus/reference fallbacks: **`#[cfg(debug_assertions)]` only**.
- Release binary (clean-clone build): **no** `Developer/Versefolio`, `build_corpus`, or `build_reference` strings.
- **Remaining:** rustc/crate **source path** strings under `~/.cargo/registry/…` in the binary (normal for unstripped release builds on this toolchain).

## 7. USFM acquisition manifests

- `data/sources/USFM_ACQUISITION.json` — extracted-tree `tar_sha256` for `bsb_usfm` and `fraLSG_usfm` (matches maintainer tree on original repo when verified via `scripts/acquire-usfm.sh`).
- `scripts/acquire-usfm.sh` — layout checks + checksum gate; documents manual upstream download URLs (BSB, ebible fraLSG).
- **Note:** Directory `tar` hashes can differ when trees are copied across volumes without byte identity; reproducible builds should acquire from upstream and run `acquire-usfm.sh` on the build host. Archive-level SHA-256 not claimed where only extracted trees exist.

## 8. Clean-clone build verification

Checkout: `git clone --local ~/Developer/Versefolio-Public /tmp/versefolio-clean-verify-*`

| Step | Result |
|------|--------|
| `npm install` | Pass |
| USFM trees | Staged with `rsync` from maintainer tree; `acquire-usfm.sh` **tar** hash mismatch on `/tmp` copy (content `diff` clean); build used same files |
| STEPBible / SBLGNT / reference sources | Staged from maintainer `data/sources/` (not a substitute for full public acquire scripts; `scripts/acquire-reference.sh` available) |
| `npm run build:corpus` | Pass (62256 verses) after `prebuild:resources` |
| `npm run build:reference` | Pass (schema 2) |
| `verify:corpus` / `verify:reference` | Pass |
| `cargo test --lib` | 46 passed |
| `npm test` | 45 passed |
| `npm run build` + `tauri build` | Pass — `.app` ~246 MiB, DMG ~73 MiB |

**Artifact SHA-256 vs maintainer build:** `scripture.sqlite` and `reference.sqlite` **differ** from the original developer tree (likely import timestamps / nondeterministic metadata rows). Compare manifests with `build_reference --verify` and row counts, not only file hashes.

## 9. Release artifact audit (clean-clone `Versefolio.app`)

| Check | Result |
|-------|--------|
| `MacOS/` | `versefolio` only |
| Bundled DBs | `scripture.sqlite`, `reference.sqlite` |
| Legal files in bundle | `LICENSE`, `THIRD_PARTY_NOTICES.md`, `DATA_LICENSING.md`, map `ATTRIBUTION.md` |
| Workspace / JSONL / secrets | Absent |
| Code signing | Adhoc; Team ID unset |

Refreshed artifacts copied to `release/0.4.0-beta.1/` on maintainer machine when build completes locally (gitignored).

## 10. Demo workspace and screenshots

- Isolated launch: `fixtures/demo-workspace/launch-demo.sh` with `VERSEFOLIO_APP_DATA_DIR`.
- Fictional content guide: `fixtures/demo-workspace/README.md`.
- Capture checklist: `docs/screenshots/CAPTURE.md`.
- **Screenshots not captured** in agent environment (no GUI automation run).

## 11. Documentation

Public-ready: `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, `THIRD_PARTY_NOTICES.md`, `docs/REPRODUCIBLE_BUILDS.md`, licensing docs, macOS adhoc distribution disclaimer in README/About.

## 12. Remaining publication blockers

| Item | Notes |
|------|--------|
| Publish **publication** history only | Use `~/Developer/Versefolio-Public`, not original 55M history |
| User authorization | Explicit approval before `git push` / GitHub |
| Apple notarization | Deferred |
| Screenshots | User capture with demo workspace |
| Full clean-room **network** acquire | Re-run with `acquire-reference.sh` + upstream USFM only (no rsync from dev tree) |
| USFM archive pins | Add upstream archive SHA-256 when a verified zip is obtained |
| Theographic CC BY-SA | Attribution in notices; ShareAlike obligations on adapted DB |
| CI guard for `*.sqlite` commits | Recommended |

## 13. Checkpoints (original repo)

```
4794dd1 Seed empty resource SQLite files for clean-clone corpus builds.
21b0c7c Fix demo launcher to pass isolated app data env to macOS open.
73d6caa Technical publication prep: MIT license, packaging, and demos.
9bc9703 Prepare public release documentation and publication audits.
```

Publication repo HEAD (rewritten hashes): `ba19e81` (equivalent content after filter + sync commits).