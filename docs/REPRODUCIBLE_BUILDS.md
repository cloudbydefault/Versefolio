# Reproducible builds

Target platform for tested release packaging: **macOS Apple Silicon (aarch64)**. Other platforms are not validated for 1.0.

## Prerequisites

- Node.js 20+, npm
- Python 3 (SQLite resource preparation and audit)
- Rust stable, Cargo
- Xcode CLT (macOS linker)
- Network for **one-time** source acquisition (not required at app runtime)

## Fresh checkout workflow

```bash
git clone <repo> versefolio && cd versefolio
npm install
```

### 1. Scripture corpus sources

1. Download BSB and LSG1910 USFM per `docs/SOURCES.md` into `data/sources/usfm/` (gitignored). Verify checksums: `scripts/acquire-usfm.sh` against `data/sources/USFM_ACQUISITION.json`.
2. Run STEPBible acquisition: `scripts/acquire-stepbible.sh` (writes `data/sources/stepbible/ACQUISITION.json` with commit + SHA-256).
3. Run SBLGNT acquisition: `scripts/acquire-sblgnt.sh`.
4. Build: `npm run build:corpus` → `src-tauri/resources/scripture.sqlite`. (`prebuild:resources` seeds empty SQLite placeholders so Tauri’s build script can compile before the real databases exist.)
5. Verify presence: `npm run verify:corpus`.

### 2. Reference database sources

1. Acquire files per `data/sources/reference/SOURCE_MANIFEST.json` and `docs/REFERENCE_SOURCES.md`.
2. Optional helper (records commit pins): `scripts/acquire-reference.sh` when available.
3. Build: `npm run build:reference` → `src-tauri/resources/reference.sqlite`.
4. Verify: `npm run verify:reference`.

### 3. Application

```bash
npm run test
cd src-tauri && cargo test
npm run build          # frontend only
npm run package:app    # verify:* + tauri build (does not rebuild corpus/reference if already present)
```

`package:app` runs `verify:corpus` and `verify:reference` but **does not** invoke `build:corpus` / `build:reference` — pre-build databases once unless sources change.

The corpus/reference npm builders and Tauri’s pre-build hook checkpoint generated
SQLite resources, persist DELETE journal mode, and run integrity checks. If you
ran a Rust importer directly, run `python3 scripts/bundled-databases.py --prepare`
before launching it as a bundled resource in development. Never run this step on
an app bundle or on the user’s installed databases.

## What is not required for a clean public build

- Personal `workspace.sqlite`
- `data/generated/lsg_strong_markup.jsonl`
- Downloaded USFM if you only run **tests** (fixture/demo paths exist) — **release packaging requires full corpus**

## Clean-room verification (recommended before 1.0)

In an empty directory, run the full workflow above and compare:

- `import_manifest` / `source_datasets` row counts to documented expectations
- SHA-256 of built artifacts against maintainer-recorded checksums (optional release manifest)

This session did **not** re-run a full clean-room corpus rebuild (time/size); blockers noted in `docs/PUBLICATION_BLOCKERS.md`.