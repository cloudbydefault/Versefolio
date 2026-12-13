# Original languages (Milestone 0.2)

## Editions in `scripture.sqlite`

| ID | Coverage | Source | Base text policy |
| --- | --- | --- | --- |
| `TAHOT` | Hebrew OT (39 books) + Aramaic in Daniel | STEPBible **TAHOT** (Leningrad-based amalgamation) | Surface tokens from `=L` (Leningrad) verse-word rows |
| `TAGNT-NA28` | Greek NT (27 books) | STEPBible **TAGNT** | Tokens whose edition membership includes **NA28** (not a concat of all witnesses) |

Translation editions **BSB** / **LSG1910** remain separate; no fabricated word alignments between French/English and original tokens.

## Licensing

STEPBible-Data is **CC BY 4.0**. Attribute **Tyndale House Cambridge** and **STEP Bible** ([stepbible.org](https://www.stepbible.org)). Acquisition metadata: `data/sources/stepbible/ACQUISITION.json` (committed); raw `.txt` files are gitignored.

LSG pipe-Strong markers remain **unbundled** (see `docs/STRONGS_SOURCE_AUDIT.md`).

## Data model

- `ol_tokens` — ordered word-level tokens with surface text, transliteration, English gloss, morphology code, classical/extended Strong identifiers.
- `lexicon_senses` — normalized TBESH/TBESG entries (definitions stored once per extended Strong ID).
- `lexicon_occurrences` — per-edition word and verse counts per Strong ID.

## Reading

Use the Scripture workspace with future reading-mode controls (translation / original / parallel / interlinear). Original tokens load via `read_ol_chapter`.

Hebrew/Aramaic render **RTL** (`dir="rtl"`). Greek LTR. Bundled UI fonts may fall back to system Hebrew/Greek coverage on macOS.

## Known gaps (0.2.0)

- Versification mapping table (TVTMS) acquired but not fully applied to parallel view.
- Morphology expansion tables (TEHMC/TEGMC) acquired; human-readable expansions not yet joined in UI.
- Ketiv/Qere variant rows (`=K`, `=Q`) are not shown in the default `=L` base text (documented in TAHOT intro).