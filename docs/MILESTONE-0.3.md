# Milestone 0.3 — Personal Scripture Knowledge Workspace

**Resume:** `feature/full-corpus-search` @ `620abd9` / `v0.2.2-beta.1`  
**Corpus:** schema 6, fingerprint `942147dbdce69ac9…` (full hash pinned in `runtime_corpus_acceptance` test)  
**Manual GUI acceptance:** pending (not claimed in engineering reports)

## Scope map

| Phase | Focus | Status |
|-------|--------|--------|
| **A** | Runtime verification + local LSG Strong library management | **Engineering complete** — review before Phase B |
| **B** | Advanced Spaces (nested, captures, DnD, notes, backup) | Not started |
| **C** | Research tabs, knowledge search, links, highlights, Obsidian export | Not started (blocked on Phase B tests) |

---

## Phase A — Runtime acceptance & research UX

### A1. Runtime verification (automated)

Engineering checks (not a substitute for manual GUI sign-off):

| Check | Mechanism |
|-------|-----------|
| Activated corpus fingerprint & schema | `tests/runtime_corpus_acceptance.rs` |
| French search + Strong normalization | Same test (`search_page`, `G25`/`G0025`) |
| Library diagnostics | `get_library_diagnostics`: fingerprint, schema v6, Greek Strong count, **bundle vs installed** match |
| Corpus upgrade path | `corpus_full_upgrade`, `corpus_demo_upgrade_startup` (demo app-data + bundle resolution) |
| Greek / Hebrew / Strong regressions | `strong_identifier_integration`, `greek_overlay_*`, `corpus_repair_integration` |

**Runtime behaviour:** `resolve_bundled_corpus_path` checks Tauri `resource_dir()`, then `VERSEFOLIO_BUNDLED_CORPUS`, then `src-tauri/resources/scripture.sqlite` (dev). `prepare_scripture_database` upgrades demo/stale installed corpora before opening `AppState`; legacy `import_manifest` columns are migrated on open. Diagnostics read live DB paths, fingerprints, and token counts (no hardcoded expected totals).

**DMG packaging:** `npm run tauri build` produces `Versefolio.app`; DMG step fails in restricted environments with `hdiutil: create failed - no mountable file systems`. Treat as packaging/CI environment issue, not app runtime regression.

### A2. Local annotated Bible management

**UI:** Library → **Annotated translation (local)** (`LibraryAnnotationsPanel`)

- Native JSONL file picker (`tauri-plugin-dialog`)
- `validate_translation_annotations_jsonl` — format, edition, coverage, errors (no DB write)
- Permission checkbox before import
- `import_translation_annotations_jsonl` — replaces prior LSG rows only in `translation_word_annotations`
- `remove_translation_annotations` — clears local annotations; **does not** alter `verses.display_text`
- Provenance recorded in workspace `settings` key `translation_import:LSG1910`

**Redistribution:** Default bundle excludes LSG word-Strong markup (see `docs/LSG_STRONGS_ANNOTATIONS.md`). UI states local-use-only expectation.

**After import:** `refreshEditionStrongAvailability` re-enables LSG Strong reading mode and reloads chapter annotations (clickable words) when French reader is active.

### Phase A tests (2025-12-14)

| Suite | Result |
|-------|--------|
| `cargo test` | pass (incl. `runtime_corpus_acceptance`, `translation_annotations_validate`, `strong_identifier_integration`) |
| `npm test` | 7/7 |
| `npm run build` | pass |

### Phase A checkpoint

Local commit: *Milestone 0.3 Phase A — runtime diagnostics and local LSG annotation library UI* (on `feature/full-corpus-search`).

### Phase A limitations

- Manual reader/DnD/Spaces restart persistence not exercised in this engineering pass.
- LSG JSONL validation tests skip when `data/generated/lsg_strong_markup.jsonl` is absent.
- Clickable French Strong UX after import requires local JSONL + manual LSG reader check.

---

## Phase B — Preview (not implemented)

Nested Spaces, advanced captures, standalone notes, workspace backup/restore — see user milestone spec. **Do not start until Phase A is reviewed.**

## Phase C — Preview (not implemented)

Research tabs, workspace FTS knowledge search, backlinks, highlights, Obsidian export — blocked on Phase B.

## Git / delivery

- **Not pushed** to GitHub.
- **No** `0.3` release tag until Phase B/C acceptance.
- Do not rebuild `scripture.sqlite` without cause; bundle at `src-tauri/resources/scripture.sqlite` remains the validated 0.2.2 corpus.