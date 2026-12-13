# Greek lexical alignment audit (SBLGNT ↔ STEP-GNT-SBL)

## Method (0.2.1)

1. **Display text:** Faithlife SBLGNT XML (`edition_id = SBLGNT`).
2. **Lexical witness:** STEP TAGNT rows with `+SBL+` in edition columns (`edition_id = STEP-GNT-SBL`).
3. **Overlay:** Per-verse **sequence alignment** (`import/greek_align.rs`), not numeric position equality.
4. **Propagation:** Strong/morphology/gloss copied only for `exact` or `normalized` pairs.
5. **Provenance:** `alignment_status` (`exact` | `normalized`) and `alignment_source_key` (STEP token key) on `SBLGNT` rows.
6. **Conservative halt:** After an `ambiguous` pair, further assignments in that verse are skipped (unmatched tokens remain unannotated).

## Normalization rules

- NFC Unicode normalization.
- Compare letters only (strip punctuation from comparison key).
- Greek case-fold for matching; **display surface unchanged** on `SBLGNT`.

## Automated tests

- `import::greek_align` unit tests: deletion, repeated words, punctuation-normalized match.
- Rebuild corpus then inspect:

```bash
sqlite3 src-tauri/resources/scripture.sqlite "
SELECT alignment_status, COUNT(*) FROM ol_tokens
WHERE edition_id='SBLGNT' GROUP BY alignment_status;"
```

## Representative passages (verify after rebuild)

| Reference | Check |
|-----------|--------|
| John 1:1 | `θεὸς` / article alignment; no shifted Strong after `Ἐν ἀρχῇ` |
| John 3:16 | Full verse token count vs STEP; `ἠγάπησεν` Strong |
| Rom 8:1 | Long clause; no drift after particles |
| Rev 22 | Apparatus/prefix tokens may stay `alignment_status` empty |

## Pre-0.2.1 baseline (positional overlay)

| Metric | Value |
|--------|------:|
| SBLGNT tokens | 137,741 |
| STEP-GNT-SBL tokens | 137,117 |
| Without Strong (positional) | 3,797 (~2.8%) |

Post-0.2.1 sequence overlay expects **fewer false positives** and similar or slightly higher unmatched (honest gaps vs wrong Strong).

## Mismatch statistics

Run after `npm run build:corpus`:

```bash
# Per-book unmatched rate (requires audit binary or SQL by book)
sqlite3 src-tauri/resources/scripture.sqlite "
SELECT osis_id,
  SUM(CASE WHEN strong_extended='' THEN 1 ELSE 0 END) AS no_strong,
  COUNT(*) AS tokens
FROM ol_tokens WHERE edition_id='SBLGNT'
GROUP BY osis_id ORDER BY osis_id;"
```