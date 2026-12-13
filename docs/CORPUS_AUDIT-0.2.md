# Corpus audit — Milestone 0.2

**Database:** `src-tauri/resources/scripture.sqlite` (~176 MB after rebuild, 2026-12-13)

## Residual USFM / markup (full corpus)

- Tool: `cargo run --release --bin audit_corpus -- src-tauri/resources/scripture.sqlite`
- **`scan_residual_markup` across all `verses.display_text`:** **0** verses (pass)
- Build gate: `import/validate::run_integrity_checks` fails the build if any residual markup returns.

## LSG John 3:16 verification

| Check | Result |
|-------|--------|
| Source USFM | `data/sources/usfm/fraLSG_usfm/73-JHNfraLSG.usfm` — `\v 16` with `\wj` Scripture and `\x` cross-refs (`Ro 5:8`, `Lu 19:10`, etc.) |
| Bundled `display_text` | `Car Dieu a tant aimé le monde qu’il a donné son Fils unique, afin que quiconque croit en lui ne périsse point, mais qu’il ait la vie éternelle.` |
| Cross-ref leakage | **None** (no `Lu 19:10`, `Ro 5:8`, `o 3.16`) |
| Expected Scripture lemmas | Contains **aimé**, **éternelle** |

**Unexpected Scripture differences:** none detected for translations in this audit pass.

## Full → full corpus replacement

- Integration test `tests/corpus_full_upgrade.rs` — **pass**
- Fingerprint derived from canonical `source_files` SHA-256 list (`corpus/manifest.rs`).

## SBLGNT John 3:16 (display Greek)

Sample reconstruction from `ol_tokens` (`SBLGNT`, John 3:16):  
`Οὕτως γὰρ ἠγάπησεν ὁ θεὸς τὸν κόσμον ὥστε τὸν υἱὸν τὸν μονογενῆ ἔδωκεν, ἵνα πᾶς ὁ πιστεύων εἰς αὐτὸν μὴ ἀπόληται ἀλλὰ ἔχῃ ζωὴν αἰώνιον.`

Compared to Faithlife `John.xml` — matches expected SBLGNT wording for the verse.