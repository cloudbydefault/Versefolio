# Strong identifier classification

## Categories

| Category | Storage | Example |
|----------|---------|---------|
| Classical Strong (Greek) | `strong_classical` | `G0026` (numeric ≤ 5624) |
| Classical Strong (Hebrew) | `strong_classical` | `H7225` (numeric ≤ 8674) |
| Extended numeric | `strong_extended` | `G5625`, `H9003` |
| Disambiguation suffix | `strong_extended` | `H7225G`, `G0026b` |
| Lexical sense row | `lexicon_senses` | One row per TBESH/TBESG sense |
| Lemma / morphology | `lemma`, `morphology` columns | Separate from Strong id |

## Implementation (`import/strong_ids.rs`)

- **Classical** populated only when numeric part ≤ `5624` (G) or ≤ `8674` (H).
- **Extended** always retains full STEP token id from source.
- Greek TAGNT fields parsed from `G26=…` / `G0026=…` forms (no longer duplicate extended into classical).

## Counting queries (corrected)

```sql
-- Lexical senses (not classical cardinality)
SELECT COUNT(*) FROM lexicon_senses WHERE language='grc';

-- Classical-range distinct ids
SELECT COUNT(DISTINCT strong_classical) FROM lexicon_senses
WHERE language='grc' AND strong_classical != '';

-- Extended ids (includes senses above G5624)
SELECT COUNT(DISTINCT strong_extended) FROM lexicon_senses WHERE language='grc';
```

Prior milestone report figure **~10,603 classical Greek** mixed extended numerics into `strong_classical`; 0.2.1 separates these.

## Search regression targets

| Query | Expect |
|-------|--------|
| `G26`, `G0026` | ἀγάπη sense |
| `G25`, `G3056` | Distinct lemmas |
| `H7225`, `H1254` | Hebrew senses |