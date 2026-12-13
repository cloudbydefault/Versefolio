# Versification

## Translations (BSB, LSG1910)

Modern English/French verse boundaries align with **KJV-style English tradition** for OT; NT differences vs KJV are documented in STEPBible TVTMS.

**Edition mapping (0.2.1):** `BSB` / `LSG1910` → tradition `eng_kjv` (verified against TVTMS English column for OT; NT spot-checked — not identical to KJV everywhere).

## Original languages

| Edition | Tradition id | Notes |
|---------|--------------|-------|
| `TAHOT` | `heb_mt` | STEPBible Hebrew MT chapter/verse keys |
| `SBLGNT` | `eng_kjv` (NT) | Running text follows modern English versification in Faithlife XML |
| `STEP-GNT-SBL` | (lexical witness) | OSIS keys; align to SBLGNT via sequence overlay |

## TVTMS import (0.2.1)

- Source: `data/sources/stepbible/TVTMS.txt` (pinned in `ACQUISITION.json`).
- Table: `versification_mappings` (`tradition_a`, `tradition_b`, `osis_id`, chapter/verse a/b, `mapping_kind`).
- **Imported rows (0.2.1 rebuild):** **613** `one_to_one` mappings (`eng_kjv` ↔ `heb_mt`). Bridge-style two-column lines are ingested when parseable; Mal **4:1 ↔ 3:19** present (duplicate TVTMS rows deduped only at display time).
- `editions.versification` column remains `osis` for USFM/XML imports; **runtime tradition** ids (`eng_kjv`, `heb_mt`) come from `edition_tradition()` in `versification.rs`.

## Runtime behaviour

- `read_ol_chapter` accepts optional `translationEditionId`: loads TAHOT tokens mapped per translation verse via `map_verse_between_editions`.
- When no row exists, mapping returns `verified: false` with note *parallel view may be misaligned* — UI must not pretend 1:1 identity.

## Traditions in TVTMS

Documented in source: **English (KJV/NRSV family)**, **Hebrew (MT)**, **Latin (Vulgate)**, **Greek (LXX)**, plus edition-specific columns. Versefolio imports English↔Hebrew bridges needed for BSB/LSG ↔ TAHOT parallel reading.

## Test cases

- **Malachi 4:1** (English) → **Malachi 3:19** (Hebrew MT numbering).
- **Psalms**: superscription / split verses — expect partial mapping; unmapped verses flagged.
- **Joel / Nahum** chapter numbering offsets in TVTMS tail section.