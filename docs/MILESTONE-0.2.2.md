# Milestone 0.2.2 — Translated Strong's Bible & research accuracy

**Branch:** `feature/full-corpus-search`  
**Base:** `v0.2.1-beta.1` (`d0b3d09`)  
**Version:** `0.2.2-beta.1`  
**Manual GUI acceptance:** not performed

## Corpus recovery & SQLite locking (2025-12-14)

### Root cause

1. **`SQLITE_BUSY` (extended code 5)** — concurrent connections on the same database (Versefolio runtime, overlapping `repair_corpus_post` / `run_greek_overlay` jobs, or `BEGIN IMMEDIATE` held on a peer connection). TVTMS `DELETE` / overlay failed after the 120s busy timeout.
2. **Internal overlay failure** — (a) Needleman–Wunsch **backtrace** could loop without advancing indices; (b) a prepared `UPDATE` stayed active while issuing read statements on the same connection (SQLite single-active-statement rule); long CPU, open transaction, journal on disk, panic exit **134**.

### Resolution

- Staging-only repair pipeline (`corpus/repair.rs`, `repair_corpus_post` with backup + gates + optional `--activate`).
- TVTMS: `BEGIN IMMEDIATE` transaction wrapping delete+insert; zip-based range expansion (~**5,029** rows, not ~140k Cartesian legacy).
- Greek overlay: separate read/compute and write phases; batched commits; aligner backtrace safeguard.
- Integration tests: `corpus_repair_integration`, `greek_overlay_statement`.

**Activated bundle:** `src-tauri/resources/scripture.sqlite`  
**Validated backup:** `src-tauri/resources/scripture.sqlite.pre-repair` (pre-activation snapshot)

| Check | Result |
|-------|--------|
| `PRAGMA integrity_check` | ok |
| `PRAGMA foreign_key_check` | no violations |
| `import_manifest` parser | `0.1.2-usfm-2` |
| `fixture_sha256` prefix | `942147dbdce69ac9` |
| `scripture_schema_version` | 6 |

### Post-recovery corpus counts

| Metric | Value |
|--------|------:|
| SBLGNT tokens | 137,741 |
| With Strong (`strong_extended`) | 134,960 (**97.98%**) |
| Alignment exact | 84,380 |
| Alignment normalized | 50,580 |
| Alignment ambiguous | 0 (none annotated) |
| Unmatched (empty status) | 2,781 |
| `versification_mappings` | 5,029 (5,009 unique relationships; **20** duplicate rows in source/expansion) |
| G0025 / G0026 / G3056 (SBLGNT) | 141 / 116 / 328 |
| TAHOT verse labels | 23,270 |
| TAHOT tokens | 304,142 |

**Runtime upgrade:** `corpus_full_upgrade` test verifies fingerprint-driven full-to-full replacement without touching workspace study data.

## 1. Hebrew reconciliation (complete)

**Root cause (120 verse / 476 token gap):** Psalm superscription labels like `0(3.1)` use verse number **0**. Importer treated `verse_sort_key == 0` as invalid.

**Fix:** `verse_sort_key` → `Option<u32>`; **0 is valid**.

Artifacts: `docs/TAHOT_RECONCILIATION.json`, `docs/HEBREW_CORPUS_AUDIT.md`.

## 2. Greek alignment (sequence-aware)

- **Banded Needleman–Wunsch** (`import/greek_align.rs`); no unsafe positional-only matching.
- Strong applied only for `exact` / `normalized`; **ambiguous** tokens remain without Strong (`alignment_status='ambiguous' AND strong_extended!=''` → **0**).
- Provenance: `alignment_status`, `alignment_source_key` (STEP-GNT-SBL `token_key`).
- Spot checks: John 1:1, 3:16; Romans 8; Revelation 22 — `audit_greek_align` on activated DB.

Regressions: `tests/greek_overlay_integration.rs`, `tests/greek_overlay_statement.rs`.

## 3. Versification (TVTMS)

- Parser: `Book.Ch:Vs`, ranges, `!a`, jsword `"Book…=Book…"` bridges, two-column bridges.
- Range rows **zip** when equal length; no Cartesian explosion.
- Kinds: `one_to_one`, `one_to_many`, `many_to_one`, `bridge`.
- Verified samples: Malachi 4↔3 numbering, Joel, Psalms parallel load via `get_ol_chapter_for_translation`.

**Repair (staging only):**

```bash
cargo run --release --bin repair_corpus_post --manifest-path src-tauri/Cargo.toml -- \
  /path/to/scripture-staging.sqlite
cargo run --release --bin repair_corpus_post --manifest-path src-tauri/Cargo.toml -- \
  --activate /path/to/scripture-staging.sqlite
```

Close other processes holding the DB before repair. Do not run repair on the main bundle while the app has the file open.

## 4. Strong identifier normalization

`classify_strong_id` uppercases `g`/`h`, pads classical forms (`G25` → `G0025`), preserves extended suffixes.

Used consistently in:

- `search_strong_occurrences` (Search / inspector hits)
- `lexicon_lookup` / `lexicon_occurrences` (Lexicon + occurrence rollups)

**Regression:** `tests/strong_identifier_integration.rs` (G25/G0025/g25 equivalence, G26, G3056, H1254, H7225) via the same Rust functions as Tauri commands — not ad-hoc SQL.

Prefix false positives (e.g. `G25` → `G250…`) avoided by exact classical/extended match unless the query carries an explicit extended suffix.

## 5. LSG translated Strong's (implementation vs distribution)

**Implemented in code:**

- Schema v6 `translation_word_annotations`
- Tauri `import_translation_annotations_jsonl` (user-initiated)
- Reading mode **Strong's** for LSG1910 after local JSONL import
- Clickable annotated French words → lexicon inspector

**Distribution blocker:** redistribution of French word-level Strong markup from LSG USFM is **not verified**. Default bundled `scripture.sqlite` **excludes** these annotations. See `docs/LSG_STRONGS_ANNOTATIONS.md`.

**Not fabricated:** BSB has no English Strong reading mode.

## 6. Tests (2025-12-14 final)

| Suite | Result |
|-------|--------|
| `cargo test` | pass (incl. `strong_identifier_integration`, `corpus_repair_integration`, `greek_overlay_*`, `corpus_full_upgrade`, `translation_annotations_import`) |
| `npm test` | 7/7 pass |
| `npm run build` | pass |
| `audit_corpus` | pass on activated DB |
| `audit_greek_align` | pass on activated DB |

## 7. Benchmarks (aarch64, activated `scripture.sqlite`, 2025-12-14)

| Bench | p50 | p95 |
|-------|-----|-----|
| exact search | 56.5 ms | 62.4 ms |
| strong_occurrence G3056 | 3.2 ms | 5.3 ms |
| strong_occurrence G25 | 9.9 ms | 11.7 ms |
| lexicon_lookup H7225H | ~0 ms | ~0 ms |
| lexicon_search | 10.0 ms | 32.1 ms |
| ol_chapter_tahot | 0.7 ms | 0.8 ms |
| ol_chapter_sblgnt | 1.4 ms | 1.5 ms |
| parallel_ol_mapped (Ps 51) | 1.1 ms | 1.7 ms |

Run: `cargo run --release --bin bench_search --manifest-path src-tauri/Cargo.toml -- src-tauri/resources/scripture.sqlite`

## 8. Application build

| Artifact | Path |
|----------|------|
| Frontend bundle | `dist/` |
| Tauri app (release) | `src-tauri/target/release/bundle/macos/Versefolio.app` (when `npm run tauri build` succeeds) |

DMG packaging may fail in some CI/sandbox environments (`hdiutil`); the `.app` target is the engineering gate.

**Installed corpus:** On first launch / upgrade, `prepare_scripture_database` compares `import_manifest.fixture_sha256` and parser version between the app data dir and bundled `resources/scripture.sqlite`; mismatch triggers backup + atomic replace (workspace preserved).

## 9. Remaining limitations

- LSG Strong mode requires optional JSONL import; not a verified public release artifact.
- TVTMS: not a full jsword expression engine; **20** duplicate mapping rows remain; unmapped refs return `verified: false`.
- Strongs reading mode lists annotated tokens, not full verse prose reconstruction.
- Discard obsolete scratch files under `src-tauri/resources/` only when no process holds them (`lsof`); keep `scripture.sqlite` + `.pre-repair`.

## Git status at delivery

Engineering changes on `feature/full-corpus-search`: repair pipeline, locking fixes, Strong normalization, tests, docs. `*.sqlite` gitignored (local bundle not in git). Tag **`v0.2.2-beta.1`** at delivery commit. **Not pushed.**