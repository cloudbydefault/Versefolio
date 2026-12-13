# Milestone 0.2.2 — Translated Strong's Bible & research accuracy

**Branch:** `feature/full-corpus-search`  
**Base:** `v0.2.1-beta.1` (`d0b3d09`)  
**Version:** `0.2.2-beta.1`  
**Manual GUI acceptance:** not performed

## 1. Hebrew reconciliation (complete)

**Root cause (120 verse / 476 token gap):** Psalm superscription labels like `0(3.1)` use verse number **0**. Importer treated `verse_sort_key == 0` as invalid.

**Fix:** `verse_sort_key` → `Option<u32>`; **0 is valid**; only reject labels with no leading digits.

| | Source L-family | Imported TAHOT |
|--|----------------:|---------------:|
| Verse labels | **23,270** | **23,270** |
| Tokens | **304,142** | **304,142** |
| Missing eligible rows | **0** | |

Artifacts: `docs/TAHOT_RECONCILIATION.json`, regenerated `docs/HEBREW_CORPUS_AUDIT.md`.

## 2. Greek alignment (algorithm upgrade)

- Replaced halt-on-ambiguous greedy aligner with **banded Needleman–Wunsch**.
- **Ambiguous ties** → `AlignKind::Ambiguous` (no Strong propagation).
- Regression: `tests/greek_overlay_integration.rs`, expanded `greek_align` unit tests.

**Coverage note:** If `build:corpus` is interrupted during TVTMS import, Greek overlay may not run. Post-build repair:

```bash
cargo run --release --bin repair_corpus_post -- src-tauri/resources/scripture.sqlite
# or overlay only:
cargo run --release --bin run_greek_overlay -- src-tauri/resources/scripture.sqlite
```

**0.2.1 baseline:** ~85.6% annotated (117,932 / 137,741). Re-measure after overlay on your machine via `audit_greek_align`.

## 3. Versification

- Parser handles `Book.Ch:Vs`, `Book.Ch.Vs`, ranges, `!a` suffixes, `=` bridge lines.
- Range rows **zip** 1:1 when equal length; avoid Cartesian explosion (0.2.2 fix).
- Mapping kinds: `one_to_one`, `one_to_many`, `many_to_one`, `bridge`, `range_endpoints_only`.
- Lookup prefers `one_to_one` over derived range rows.

Re-import with `repair_corpus_post` after fixing versification (close app if DB locked).

## 4. LSG Strong's licensing & import

**Findings:** LSG USFM under `data/sources/usfm/fraLSG_usfm/` contains `\w …|strong="H####"\w*` markup (see Joel 1). **Redistribution of French word-level Strong mappings remains unverified** — not bundled in release `scripture.sqlite`.

**Implemented:**
- Schema v6 `translation_word_annotations` (separate from `verses.display_text`).
- JSONL import via Tauri `import_translation_annotations_jsonl` (user-initiated).
- Corpus build still writes `data/generated/lsg_strong_markup.jsonl` for local use only.

Updated: `docs/LSG_STRONGS_ANNOTATIONS.md`.

## 5. Translated Strong's reading mode

- Reading mode **Strong's** (LSG1910 only after local annotation import).
- Clickable annotated words → lexicon inspector (`alignment_status=translation_annotation`).
- Toggle Strong number visibility; partial-coverage disclaimer in UI.
- BSB: mode disabled (no fabricated English alignments).

## 6. Lexical UX

- Strong occurrence search: classical **and** extended matching without `G25` → `G250…` prefix false positives.
- Leading-zero normalization via `classify_strong_id`.

## 7. Tests & benchmarks

| Suite | Result |
|-------|--------|
| `cargo test` | pass (incl. `greek_overlay_integration`, `translation_annotations_import`) |
| `npm test` | 7/7 pass |
| `npm run build` | pass |

`bench_search` extended: strong_occurrence, lexicon_lookup/search, ol_chapter_tahot, parallel_ol_mapped.

Sample aarch64 timings (full corpus): exact ~53ms p50, strong_occurrence ~28ms p50, parallel_ol_mapped ~1.3ms p50.

## 8. Remaining limitations

- LSG Strong mode requires **optional JSONL import**; not a verified public release artifact.
- Full NT Greek overlay is CPU-heavy (~minutes); ensure corpus post-steps complete.
- TVTMS: not a full jsword expression engine; unmapped refs return `verified: false`.
- Strongs verse UI lists annotated tokens only in Strong's mode (not full verse prose reconstruction).

## Post-delivery commands

```bash
npm run build:corpus
cargo run --release --bin repair_corpus_post -- src-tauri/resources/scripture.sqlite
cargo run --release --bin audit_corpus -- src-tauri/resources/scripture.sqlite
cargo run --release --bin audit_greek_align -- src-tauri/resources/scripture.sqlite
# Optional LSG annotations (local):
cargo run --release --bin import … # via app command import_translation_annotations_jsonl
npm run tauri build
```