# Milestone 0.1B — Full corpus, search, and UI corrections

## Checkpoint (§1)

| Item | Status |
|------|--------|
| `v0.1.0-ui-foundation` tag on `ae9976a` | Done |
| Branch `feature/full-corpus-search` | Checked out |
| USFM sources gitignored | `data/sources/usfm/` |
| `*.sqlite` gitignored | Yes |
| Remote push | Not performed |

## Corpus build (§3)

**Command (repeatable):**

```bash
npm run build:corpus
# or
cargo run --release --bin build_corpus --manifest-path src-tauri/Cargo.toml \
  -- --bsb data/sources/usfm/bsb_usfm \
      --lsg data/sources/usfm/fraLSG_usfm \
      --out src-tauri/resources/scripture.sqlite
```

**Output:** `src-tauri/resources/scripture.sqlite` (~99 MB), bundled in `tauri.conf.json` resources for release builds.

### Imported counts

| Edition | Books | Chapters | Verses |
|---------|------:|---------:|-------:|
| BSB | 66 | 1,189 | 31,086 |
| LSG1910 | 66 | 1,189 | 31,170 |
| **Total** | | | **62,256** |

### Provenance

- **Parser:** `0.1.0-usfm-1` (`CORPUS_PARSER_VERSION`)
- **Source files:** 132 canonical `.usfm` manifests in `source_files` (SHA-256 per file)
- **Supplementary LSG folder files:** non-`.usfm` entries skipped (HTML/keys/CSS not imported)
- **ZIP note:** stored in `schema_meta` — checksums cover extracted USFM only; original ZIP archives are not hashed in-repo

### Validation

- 66 distinct `osis_id` per edition
- John 3:16 BSB sanity (English “God”)
- FTS5 + `search_vocabulary` rebuilt on import

## Safe corpus upgrade (§4)

On launch (`corpus/activate.rs`):

1. If app data has **demo** `scripture.sqlite` and bundled full corpus exists → backup workspace (SQLite backup API), backup prior scripture as `.pre-upgrade`, stage + validate bundle, swap atomically, verify `space_item_verses` against new corpus.
2. If no scripture DB → copy bundle or seed demo (dev without bundle).
3. **Does not** delete `workspace.sqlite`; Spaces/captures persist.
4. Unresolved captures show explicit `[Reference unresolved: …]` and `text_unresolved: true` in API.

## Search (§6)

- Reference parsing: English/French aliases (`Jean`, `2 Rois`, `John`, `2 Kings`, ranges)
- Modes: prefix (FTS5), substring (LIKE on normalized `search_text`), quoted phrase, **AND** (SQL conjunctive), OR/NOT (set algebra with bounded limits)
- Accent-insensitive Latin via `normalize_latin` + `unicode61` FTS
- Pagination: `search_verses_page` + UI “Load more”
- Suggestions: `search_suggest` — book aliases + `search_vocabulary` frequency (debounced in UI)

**Integration tests** (`src-tauri/tests/corpus_integration.rs`): `2 Rois 6:15`, `Jean 3:16`, `foi AND amour`, `"ne crains point"` on built corpus.

## Reader (§5)

- Full BSB / LSG via imported `chapter_index`
- `navigate_chapter` prev/next across books
- `BookChapterPopover`: OT/NT tabs, searchable book list, chapter grid
- Last reading position per edition in workspace `settings`
- Localized book names from `books.name_en` / `name_fr`

## UI corrections (§8)

- Full-height sidebar / workspace / inspector; footer anchored
- Fixed overlay alerts (avoid traffic-light overlap)
- Default reading width 72ch (slider 52–88ch)
- Capture cards: reference + edition label + scripture typography
- Inspector: tag chip editor with suggestions; explicit unsaved state

## Tests & builds (§10)

| Check | Result |
|-------|--------|
| `cargo test` | 9 passed (8 unit + 1 integration) |
| `npm run test` | 7 passed |
| `npm run build` | OK |
| `npm run tauri build` | OK — `.app` + `.dmg` (aarch64) |

**Performance (informal, M-series, warm DB):** FTS prefix `elisee*` count ≈ instant (&lt;10 ms); integration search bundle ≈30 ms debug build. Not a formal p95 benchmark.

## macOS artifacts

Production bundle (this environment):

- App: `src-tauri/target/release/bundle/macos/Versefolio.app` (when built locally; sandbox cache may differ)
- DMG: `src-tauri/target/release/bundle/dmg/Versefolio_0.1.0_aarch64.dmg`

## Remaining limitations (stop before 0.2)

- No Hebrew/Greek/Strong’s (0.2)
- Verse grid in navigation popover not implemented
- Typo-tolerant suggestions: vocabulary prefix only (no full Damerau-Levenshtein yet)
- Dedicated trigram virtual table not added; substring via `LIKE` on normalized text
- OR/NOT queries less exhaustively tested than AND/phrase/reference
- LSG pipe markers stripped; occasional spacing around punctuation may remain
- Automated UI interaction tests for drag/selection pagination not added

## Git

Milestone work is on `feature/full-corpus-search`, largely **uncommitted** (see `git status`). Tag `v0.1.0-ui-foundation` remains on 0.1A.1 baseline.