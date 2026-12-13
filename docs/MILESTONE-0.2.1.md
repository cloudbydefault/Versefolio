# Milestone 0.2.1 — Original-language integrity & release candidate

**Branch:** `feature/full-corpus-search` (local, not pushed)  
**Checkpoint:** resume after disk recovery — schema **v5** (`verse_label`), Nah OSIS fix  
**Version:** `0.2.1-beta.1`  
**Manual GUI acceptance:** **pending** (not performed in this session)

## Engineering gates (2025-12-13)

| Gate | Result |
|------|--------|
| `cargo test` | pass |
| `npm test` | 7/7 pass |
| `npm run build` | pass |
| `npm run build:corpus` | pass |
| `audit_corpus` | 0 residual USFM markers |
| `bench_search` | see `docs/BENCHMARKS.md` / below |
| `tauri build` | see consolidated report paths |

## Corpus metrics (measured)

| Edition | Verses | OL tokens | Books |
|---------|-------:|----------:|------:|
| BSB | 31,086 | — | 66 |
| LSG1910 | 31,170 | — | 66 |
| TAHOT | 23,150 labels | 303,666 | 39 |
| SBLGNT | 7,939 | 137,741 | 27 |
| STEP-GNT-SBL | 7,916 | 137,117 | 27 |

- **Schema:** `scripture_schema_version = 5`
- **TVTMS rows:** 613 (`one_to_one`, `eng_kjv` ↔ `heb_mt`)
- **Lexicon senses:** 20,114 | **Morph expansions:** 2,719

## Importer fixes (this resume)

1. **`verse_label`** on `ol_tokens` — fixes ~2k dropped TAHOT keys (composite labels).
2. **`Nam` → `Nah`** OSIS (was `Nahum`, FK failure on import).
3. Independent inventory scripts mirror `tahot_ref.rs` (not Rust import filters).

## Docs updated

- `docs/HEBREW_CORPUS_AUDIT.md` — source **23,270** keys vs DB **23,150** (Δ −120 documented per-book)
- `docs/GREEK_ALIGNMENT_AUDIT.md` — measured alignment counts
- `docs/VERSIFICATION.md` — tradition vs `editions.versification`, TVTMS count
- `docs/STRONG_IDENTIFIERS.md` (unchanged policy)

## Benchmarks (`bench_search`, full corpus, aarch64)

| Mode | p50 | p95 |
|------|----:|----:|
| exact | 51.2 ms | 55.2 ms |
| prefix | 51.3 ms | 55.2 ms |
| substring | 77.0 ms | 90.1 ms |
| phrase | 0.9 ms | 1.2 ms |
| boolean | 9.5 ms | 9.7 ms |
| reference | 0.1 ms | 0.1 ms |
| suggest | 32.3 ms | 33.4 ms |
| chapter load | 0.0 ms | 0.1 ms |

Strong / lexical / parallel-read timings: not in `bench_search` binary (manual GUI).

## Remaining limitations

- **−120** TAHOT verse keys vs independent L-family inventory (investigate: `verse_sort_key == 0` skips, flag edge cases).
- John **3:16** SBLGNT trailing tokens unmatched after ἀπόληται (verse span mismatch) — by design (no wrong Strong).
- `editions.versification` column still `osis`; runtime mapping uses `edition_tradition()`.
- LSG Strong JSONL not bundled; NA28 TAGNT research-only.

## Manual acceptance (user)

- [ ] Hebrew/Greek fonts, RTL, `olFontSize`, interlinear wrap
- [ ] Mal 4:1 (BSB) ↔ Mal 3:19 / `4:1(3.19)` (TAHOT) parallel
- [ ] Psalm 51 superscription + v1–3 LSG
- [ ] Lexicon inspector alignment labels; G3056 / H7225 search
- [ ] Drag-and-drop Spaces unchanged