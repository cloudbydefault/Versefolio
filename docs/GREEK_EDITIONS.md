# Greek edition integrity and licensing

## Bundled default: SBLGNT (Faithlife)

- **Source:** [Faithlife/SBLGNT](https://github.com/Faithlife/SBLGNT) XML per-book files (`data/sources/sblgnt/_upstream/data/sblgnt/xml/`).
- **License:** [CC BY 4.0](https://sblgnt.com/license/) (SBL + Logos). This is the **only** Greek running text Versefolio treats as cleared for redistribution in application bundles.
- **Edition id:** `SBLGNT`
- **Provenance:** Surface tokens and punctuation come from `<w>` + `<suffix>` nodes; critical apparatus markers may appear in `witness_note` via `<prefix>`.
- **Strong / morphology:** Not present in SBLGNT XML. Versefolio overlays lexical fields from STEP TAGNT rows that include an **SBL alignment** witness (`STEP-GNT-SBL`), matched by `osis_id`, chapter, verse, and token position. Overlay is best-effort; ~2.8% of SBLGNT tokens may lack Strong after overlay (punctuation-only tokens, apparatus, or position skew).

## Research-only: STEP TAGNT NA28 witness

- **Edition id:** `TAGNT-NA28` (imported only when `VERSEFOLIO_IMPORT_TAGNT_NA28=1` at corpus build time).
- **Not bundled** in default production builds.
- **Rights:** NA28 text is **not** licensed for redistribution via STEP CC BY annotations alone. Do not ship or publish a reconstructed NA28 edition without separate permission from the rights holder.

## Lexical witness: STEP TAGNT SBL alignment

- **Edition id:** `STEP-GNT-SBL`
- **License:** STEP Bible annotations (CC BY 4.0). These rows are **lexical alignment data**, not a substitute for SBLGNT display text or NA28 rights.

## Importer extensibility

Greek importers are split (`import/sblgnt.rs`, `import/stepbible/tokens.rs` with `EditionWitness`). Additional editions should register distinct `editions.id` values, keep display text licensing explicit, and avoid silently conflating witnesses.