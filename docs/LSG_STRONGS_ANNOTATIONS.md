# LSG pipe-Strong USFM — preparation (not bundled)

## Current state

- Louis Segond 1910 USFM under `data/sources/usfm/fraLSG_usfm/` contains `\w …|strong="G####"\w*` markup.
- Corpus build may emit `lexical.jsonl` via `import/lexical_extract.rs` for **local validation only**.
- **Not included** in release `scripture.sqlite` or redistribution artifacts.

## Licensing status

Independent **redistribution rights for French word-level Strong annotations** are **unverified**. STEPBible CC BY covers TBESH/TBESG/TAGNT annotations, not the LSG translation text or its embedded Strong mapping.

Before any optional annotated-translation feature:

1. Confirm rights with the LSG text rightsholder / current publisher chain.
2. Document provenance separately from STEP datasets (`docs/SOURCES.md`).
3. Ship only as an **explicit user-imported** local module (similar to optional corpus files).

## Future importer requirements (draft)

- Separate `edition_id` (e.g. `LSG1910-STRONG`) distinct from plain `LSG1910`.
- Preserve USFM `strong=` attributes without inventing alignments to Hebrew/Greek tokens.
- Do **not** claim OL interlinear modes constitute a word-aligned LSG Strong Bible.
- BSB: no bundled Strong markup; do not fabricate English word alignments.

## What Versefolio provides today

- Original-language Strong via TAGNT/TAHOT + TBESH/TBESG.
- Translation reading via BSB/LSG without per-word French/English Strong overlay.