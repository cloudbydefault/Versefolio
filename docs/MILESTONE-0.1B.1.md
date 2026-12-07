# Milestone 0.1B.1 — delivery report

**Branch:** `feature/full-corpus-search` (local only, not pushed)  
**Prior checkpoint:** `928cfaa` — Milestone 0.1B corpus import  
**This milestone commit:** created after validation (see git log)

**Manual visual / GUI acceptance:** **pending** (not performed in this engineering pass; no substitute screenshots).

## 1. Git / hygiene

- Personal workspace DBs, USFM trees (`data/sources/usfm/`), `*.sqlite`, and `data/generated/` remain gitignored.
- Bundled corpus: `src-tauri/resources/scripture.sqlite` (~45 MB) built locally, not committed.

## 2. Strong’s source audit

See **`docs/STRONGS_SOURCE_AUDIT.md`**.

- LSG USFM uses `\w text|strong="H…|G…"\w*`; ~94.9% of verse lines carry markers; **9 935** unique IDs.
- BSB USFM has **no** Strong markers.
- **Strong’s tags are not redistributed** in the release bundle until licensing is confirmed separately from LSG text.
- Build-time JSONL export: `data/generated/lsg_strong_markup.jsonl` (optional, gitignored).

## 3. Search engine

See **`docs/SEARCH.md`**.

Implemented/verified: exact, prefix, substring (incl. short), phrases, AND/OR/NOT, accent-insensitive Latin, edition + testament + book filters, relevance/canonical sort, paginated `search_verses_page`, safe parameterized SQL/FTS.

**Trigram:** not added; warm substring p95 **~59 ms** with FTS + `LIKE` (below 150 ms target).

## 4. Spelling suggestions

- `search_suggest` — exact → prefix → substring → fuzzy (Damerau–Levenshtein ≤ 2), book-name fuzzy (e.g. Habakuk → Habacuc), tail-substring fallback (e.g. lisedek → melchisedek).
- Debounced UI; stale-request guard; keyboard navigation in search input.
- Empty result sets include alternative suggestions; query is never auto-replaced.

## 5. Search UX

- Testament + sort controls, suggestion dropdown with kind badges, local search history + clear, pagination, match highlighting from last query.
- Changing query/edition/filters does **not** silently add captures; explicit selection/drag-and-drop unchanged.

## 6. Passage navigation

- `BookChapterPopover`: book → chapter → **verse grid** using `get_verse_labels` (edition-specific labels).
- Search hit opens reader with scroll/highlight to target verse (`data-verse-key`).

## 7. Corpus integrity

| Edition | Books | Chapters | Verses (rows) |
| --- | ---: | ---: | ---: |
| BSB | 66 | 1 189 | 31 086 |
| LSG1910 | 66 | 1 189 | 31 170 |

- LSG **70** folder entries = **66** USFM + 4 supplementary (see Strong’s audit).
- `import/validate.rs`: duplicate verse keys, residual markers in display text, spot-check chapters.
- **Known gap:** LSG John 3:16 display text retains nested cross-ref fragments from USFM (`\wj`/`\x` interaction) — needs importer refinement in a future patch; not a Strong’s leak.

## 8. Migration / upgrade

- `sqlite_file_backup` tested (`tests/corpus_upgrade.rs`).
- Activation path: scripture backup, capture verification, workspace never reset (see `corpus/activate.rs`, `docs/MIGRATIONS.md`).
- Full staging-failure integration matrix: **partially** automated; manual staging recommended before release.

## 9. Benchmarks

See **`docs/BENCHMARKS.md`** (Apple M2 Pro, warm corpus). Search/suggest/chapter targets met for recorded queries.

## 10. Automated tests / builds

| Command | Result |
| --- | --- |
| `cd src-tauri && cargo test` | **12** tests pass (incl. integration + upgrade) |
| `npm test` | **7** tests pass |
| `npm run build` | **OK** |
| `npm run tauri build` | **OK** — `Versefolio.app` ~56 MiB, DMG ~20 MiB (see paths below) |

## 11. Artifacts

- Frontend bundle: `dist/` (~1.4 MB)
- Tauri output: `src-tauri/target/release/bundle/macos/Versefolio.app` and `…/bundle/dmg/Versefolio_0.1.0_aarch64.dmg` (or under Cargo `CARGO_TARGET_DIR` if redirected)

## Manual acceptance checklist (pending)

- [ ] Visual search filters and highlighting
- [ ] Verse grid bridges/gaps per edition
- [ ] Upgrade demo → full corpus on clean install
- [ ] Keyboard-only search workflow

## Out of scope (0.2)

Original-language text, Strong’s UI, lexicon tables in `scripture.sqlite`, redistribution of LSG lexical JSONL.