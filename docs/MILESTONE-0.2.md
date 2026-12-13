# Milestone 0.2 — delivery report

**Branch:** `feature/full-corpus-search` (local, not pushed)  
**After:** `v0.1.0-corpus-stable` (`136a65e`)  
**Manual GUI acceptance:** **pending**

## Phase A recap (`v0.1.0-corpus-stable`)

USFM nesting fix, zero residual markup gate, full→full corpus upgrade, typo-suggestion verification. See `docs/MILESTONE-0.1B.2.md`.

## Phase B — implemented

### Data acquisition (B1)

- `scripts/acquire-stepbible.sh` pins upstream commit `5de0a47f35f0fc13dfe1430d104e5db8a4285f9c` (2025-12-13).
- `data/sources/stepbible/ACQUISITION.json` + gitignored `.txt` copies.

### Schema & import (B2–B5)

- `scripture.sqlite` schema v3: `lexicon_senses`, `ol_tokens`, `lexicon_occurrences`.
- Importers: TBESH, TBESG, TAHOT (`=L` rows), TAGNT (**NA28** membership filter).
- Corpus rebuild counts (observed): **20 114** lexicon senses; **281 082** Hebrew tokens; **137 982** Greek tokens; **~150 MB** DB.

### API & Lexicon UI (B5, B8 partial)

- Tauri commands for lookup, search, occurrences, OL chapter, Strong occurrence search.
- **Lexicon** sidebar workspace enabled.

### Not complete in this milestone

- Full **parallel / interlinear** reader modes in Scripture UI.
- **Word-study captures** in Spaces (workspace schema unchanged).
- **TVTMS** / **TEHMC** / **TEGMC** loaded into queryable tables.
- Dedicated bundled Hebrew font (system fallback for RTL).
- Search workspace lexical mode tabs (Strong/lemma) — use Lexicon + `search_strong_occurrences` API.

## Tests (automated)

```bash
cd src-tauri && cargo test   # includes tagnt_import, corpus_integration, upgrades
npm test && npm run build
npm run build:corpus         # with STEPBible sources present
```

## macOS artifact

```bash
npm run tauri build
# → src-tauri/target/release/bundle/macos/Versefolio.app
```

## Manual checklist (pending)

- [ ] Lexicon lookup H7225, G26, Hebrew lemma search
- [ ] RTL Genesis 1:1 display via OL chapter API / future reader mode
- [ ] No regression on BSB/LSG search and Space capture
- [ ] Corpus upgrade after schema v3 bundle