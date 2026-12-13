# Versification

## Translations

BSB and LSG1910 use modern English/French chapter and verse boundaries (OSIS versification in the importer).

## Original languages

TAHOT and TAGNT-NA28 use STEPBible’s OSIS-style book/chapter/verse keys embedded in source rows (`Gen.1.1#01`, `Mat.1.1#01`).

## Cross-edition navigation

Full **TVTMS** mapping data is acquired (`data/sources/stepbible/TVTMS.txt`, see `ACQUISITION.json`) but **not yet loaded** into `scripture.sqlite` for automated BSB/LSG ↔ TAHOT/TAGNT jumps.

Until mappings are imported:

- Opening a lexicon hit navigates by **shared OSIS book/chapter/verse integers** where they align.
- Known divergences (Psalms, Job headings, NT epistles) may land on the wrong verse — the UI should treat these as **unresolved** when mapping metadata is absent (future work).

Do not assume 1:1 verse equality across Hebrew, Greek, and modern translations.