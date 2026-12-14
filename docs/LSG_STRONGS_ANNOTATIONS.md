# LSG pipe-Strong USFM — preparation (not bundled)

## Current state

- Louis Segond 1910 USFM under `data/sources/usfm/fraLSG_usfm/` contains `\w …|strong="G####"\w*` markup.
- Emit or refresh JSONL **without** rebuilding `scripture.sqlite`: `npm run extract:lsg-strong` (`extract_lsg_strong_jsonl` reads `data/sources/usfm/fraLSG_usfm/` only).
- Extraction uses the same nesting-aware `\w` / `\+w` parser as display stripping (`usfm_strip::extract_lexical_spans`).
- Import aligns spans to canonical `display_text` word indices; only verified rows are stored for the reader.
- **Not included** in release `scripture.sqlite` or redistribution artifacts.

## Licensing status (0.2.2 audit)

Independent **redistribution rights for French word-level Strong annotations** remain **unverified**. Local USFM inspection (`30-JOLfraLSG.usfm`, etc.) shows `\w word|strong="H3068"\w*` markup consistent with eBible-style Strong embeds; no `copr.htm` was found in the pinned `fraLSG_usfm` tree. STEPBible CC BY covers TBESH/TBESG/TAGNT — **not** LSG text or its embedded Strong mapping.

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
- Clean LSG/BSB display text in the default bundle.
- **Optional** user import → `translation_word_annotations` + **Strong's** reading mode (LSG1910 only).
- Library UI: **Validate** then **Replace annotations** (`annotation_operation_validate` / `annotation_operation_replace`) with path to `data/generated/lsg_strong_markup.jsonl` after `npm run extract:lsg-strong`.