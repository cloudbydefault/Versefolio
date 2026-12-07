# Strong’s annotation source audit (LSG USFM)

Milestone **0.1B.1** documents how lexical markers appear in the ebible.org **Louis Segond 1910** USFM drop (`data/sources/usfm/fraLSG_usfm/`). Original USFM on disk is never modified. Display text in `scripture.sqlite` strips markers for reading; optional build output `data/generated/lsg_strong_markup.jsonl` preserves span records for a future Milestone **0.2** lexicon (not shipped in the app bundle).

## Release decision

**Do not redistribute Strong’s markup inside the release corpus bundle** until annotation provenance and licensing are documented separately from the LSG 1910 Bible text. `copr.htm` in the USFM folder asserts **public domain** status for the **1910 Segond translation** only. It does **not** grant or describe rights for embedded `strong="H…"` / `strong="G…"` tags or any lexicon data.

## LSG folder inventory (70 entries → 66 canonical books)

| Entry | Treatment |
| --- | --- |
| `NN-BOOKfraLSG.usfm` (66 files) | Imported (Protestant canon, OSIS book IDs) |
| `copr.htm` | Skipped — copyright/HTML metadata (`classification=supplementary`) |
| `latin.css` | Skipped — stylesheet |
| `keys.asc`, `signature.txt.asc` | Skipped — signing artifacts |

The “70 files” count is **66 USFM books + 4 non-scripture assets**, not missing canonical books.

## Annotation syntax (observed)

Markers follow **USFX-style** word markup embedded in verse lines:

```text
\w surface|strong="H7225"\w*
```

- **Surface form** is French (or transliterated) text before the pipe.
- **Strong ID** is quoted after `strong="`, namespace **`H`** (Hebrew) or **`G`** (Greek).
- Optional trailing characters after the closing quote before `\w*` (e.g. `G1473\w*`).
- **Cross-references** use `\x … \x*` and are stripped from display text separately.
- **Words of Christ** in John 3:16 use `\wj … \wj*` with nested `\+w … \|strong="G…"` markers — same lexical encoding, different wrapper.

### Example: Genesis 1:1 (`02-GENfraLSG.usfm`)

```text
\v 1 Au … \w commencement|strong="H7225"\w*, Dieu \w créa|strong="H1254"\w* …
```

Imported display (clean): *Au commencement, Dieu créa les cieux et la terre.*

### Example: Psalm 23:1 (`20-PSAfraLSG.usfm`)

```text
\v 1 \w Cantique|strong="H4210"\w* \w de|strong="H4210"\w* \w David|strong="H1732"\w*.
```

### Example: John 3:16 (`73-JHNfraLSG.usfm`, excerpt)

Red-letter segment contains many repeated `G2532` (καί) on unrelated French function words — illustrative of **non–word-aligned** tagging.

## What annotations attach to

- Markers appear **per typeset token** (often French words or particles), not per verse.
- **Multiple surfaces share one Strong ID** in a single verse (e.g. Gen 1:1: several tokens tagged `H8064`).
- **One surface can be associated with multiple markers** across the verse via repeated `\w` segments.
- Count of verse lines with at least one marker: **29 575 / 31 170 (94.9%)** in USFM source scan.
- **558 854** marker instances; **9 935** unique IDs (**H**: ~424 819 instances, **G**: ~134 035).
- **~18 007** verse lines repeat the same surface text more than once with markers (ambiguous alignment).

Malformed `\w` without `|strong="…"` was **not observed** in the automated scan; `\w` without strong is treated as absent markup.

## Berean Standard Bible (BSB)

Sampled `bsb_usfm/*.usfm`: **no** `strong=` attributes. BSB is suitable for display and search only; **no lexical layer** in this milestone.

## Importer preservation (0.1B.1)

| Layer | Storage |
| --- | --- |
| Reading text | `verses.display_text` — markers/footnotes/cross-refs stripped |
| Search | `verses.search_text` — accent-normalized Latin keys |
| Lexical (dev/build) | `data/generated/lsg_strong_markup.jsonl` — `{ edition_id, osis_id, chapter, verse_label, spans[] }` via `import/lexical_extract.rs` |

Post-import check: **0** verses with `\w` or `|strong=` left in `display_text` (full corpus).

## Limitations

- Tags are **editorial alignment hints**, not verified word-level interlinear data.
- Do not infer one-to-one French↔Hebrew/Greek alignment without a dedicated lexicon milestone.
- Some display lines still carry **residual cross-ref fragments** when `\x` boundaries nest inside `\wj` (see John 3:16 LSG display audit in corpus validation) — unrelated to Strong IDs but affects presentation quality.

## Provenance follow-up (0.2)

Before shipping lexicon UI or bundling `lsg_strong_markup.jsonl`:

1. Identify who embedded Strong’s tags in this USFX export (ebible.org / Haiola pipeline).
2. Confirm whether tags are PD, licensed from Strong’s concordance publishers, or user-supplied.
3. Record attribution in `docs/SOURCES.md` and edition `license_note` if redistribution is allowed.