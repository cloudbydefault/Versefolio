# Milestone 0.2 — delivery report

**Branch:** `feature/full-corpus-search` (local, **not pushed**)  
**Baseline tag:** `v0.1.0-corpus-stable` (`136a65e`)  
**Manual GUI acceptance:** **pending** (automated gates below are green)

## Commit lineage (0.2 scope)

| Commit | Summary |
|--------|---------|
| `633af07` | STEPBible import, lexicon API, initial Lexicon UI |
| `c28f749` | Inspector copy |
| *pending local commit* | SBLGNT default Greek, reader modes, Strong search, lexical Spaces, audits |

## Scripture integrity

- **Corpus-wide residual markup:** 0 verses (`audit_corpus`, `validate::scan_residual_markup`).
- **LSG John 3:16:** verified against USFM source — see `docs/CORPUS_AUDIT-0.2.md`.
- **Unexpected translation diffs:** none reported.
- **Full→full upgrade:** `cargo test corpus_full_upgrade` pass.

## Greek edition integrity and licensing

See `docs/GREEK_EDITIONS.md`.

- **Redistributable Greek display:** **SBLGNT** (Faithlife XML, CC BY 4.0).
- **STEP TAGNT NA28:** opt-in research import only (`VERSEFOLIO_IMPORT_TAGNT_NA28=1`); **not** in default bundle.
- **Lexical overlay:** `STEP-GNT-SBL` (CC BY STEP annotations) → Strong/morph on `SBLGNT` by position.
- **Upstream pins:** `data/sources/stepbible/ACQUISITION.json`, `data/sources/sblgnt/ACQUISITION.json`.

## Verification counts (measured 2026-12-13 rebuild)

| Metric | Count |
|--------|------:|
| Translation verses (BSB / LSG1910) | 31 086 / 31 170 |
| **TAHOT** tokens / distinct verses | 281 082 / 21 089 |
| Hebrew tokens (`language` heb) | 276 742 |
| Aramaic tokens (`language` arc) | 4 340 |
| **SBLGNT** tokens / NT verses | 137 741 / 7 939 |
| **STEP-GNT-SBL** witness tokens | 137 117 |
| Lexicon senses (heb / grc) | 9 424 / 10 690 |
| Classical Strong ids (heb / grc) | 8 077 / 10 603 |
| Extended Strong ids (heb / grc) | 9 424 / 10 690 |
| Morphology expansions (heb / grc) | 997 / 1 722 |
| SBLGNT tokens **without** Strong after overlay | 3 797 |
| **Versification mappings (TVTMS)** | **not imported** (0 rows; see limitations) |

## End-to-end functionality (implementation status)

| Feature | Status |
|---------|--------|
| Original-language reader modes (translation / original / parallel / interlinear) | **Implemented** (Reading settings) |
| Clickable Hebrew/Greek tokens → inspector | **Implemented** |
| Strong search (`G26`, `H7225`) in Search workspace | **Implemented** |
| Lexicon definitions | **Implemented** (Lexicon workspace) |
| Morphology expansion in inspector | **Implemented** (TEHMC/TEGMC table) |
| Find occurrences | **Implemented** (Lexicon + Strong search) |
| Parallel / interlinear reading | **Implemented** |
| Lexical captures in Spaces | **Implemented** (workspace schema v2) |
| Notes, tags, persistence | **Existing** (unchanged paths) |
| BSB / LSG search regressions | **cargo test corpus_integration** pass |

## Automated tests and builds

```bash
cd src-tauri && cargo test          # 17 tests — pass
npm test && npm run build           # 7 vitest — pass
scripts/acquire-stepbible.sh        # if needed
scripts/acquire-sblgnt.sh           # pin v1.2
npm run build:corpus
cargo run --release --bin audit_corpus -- src-tauri/resources/scripture.sqlite
npm run tauri build
```

**Artifacts:** `src-tauri/target/release/bundle/macos/Versefolio.app` (also `.dmg` when bundling succeeds).

## Benchmarks (`bench_search`, Apple Silicon, full corpus)

| Query type | p50 | p95 |
|------------|-----|-----|
| exact | 61.8 ms | 70.4 ms |
| prefix | 60.0 ms | 61.7 ms |
| substring | 85.7 ms | 88.7 ms |
| phrase | 1.1 ms | 1.4 ms |
| boolean | 11.3 ms | 12.0 ms |
| reference | 0.1 ms | 0.1 ms |
| suggest | 35.7 ms | 39.1 ms |
| chapter read | 0.1 ms | 0.1 ms |

## Licensing documentation

- Translations: existing `docs/SOURCES.md`
- STEP annotations: CC BY 4.0 (`ACQUISITION.json`)
- **SBLGNT text:** CC BY 4.0 — [sblgnt.com/license](https://sblgnt.com/license/)
- **NA28 reconstruction:** not licensed for redistribution in this milestone

## Remaining limitations

- TVTMS versification mappings not loaded into SQLite.
- Bundled Hebrew/Greek fonts not shipped (system serif fallback).
- SBLGNT ↔ STEP Strong overlay is positional; mismatches leave some tokens without Strong.
- `TAGNT-NA28` research edition requires explicit env flag at build time.
- Manual GUI checklist not executed in CI.

## Manual acceptance checklist

- [ ] Reading modes on Genesis 1 (HB RTL) and John 3 (Greek).
- [ ] Click token → inspector → morphology + lexicon.
- [ ] Search `G26` and `H7225`; open hit in reader.
- [ ] Capture passage and lexical entry to a Space; notes/tags persist after relaunch.
- [ ] BSB and LSG searches: Melchisedek / Nebucadnetzar suggest + spot verses.
- [ ] Corpus upgrade after replacing `scripture.sqlite` with a new full build.