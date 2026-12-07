# Search engine (Milestone 0.1B.1)

Offline search runs in Rust against `scripture.sqlite`. User query strings are **parsed in Rust**; SQL uses **bound parameters** only. FTS5 `MATCH` queries are built from normalized tokens produced by the parser, never from raw user substrings.

## Modes

| Mode | Behavior |
| --- | --- |
| Exact word | Equality / token boundary match on `search_text` |
| Prefix | FTS5 phrase with trailing `*` when token length ≥ 3 |
| Substring | `LIKE '%token%'` on normalized `search_text` (deduped with FTS hits) |
| Short substring | Same `LIKE` path for tokens with length &lt; 3 (bounded `LIMIT`) |
| Phrase | Quoted string → FTS phrase query |
| Reference | Parsed via `reference` module (aliases, French/English names) |

## Boolean syntax

- Operators: **`AND`**, **`OR`**, **`NOT`** (case-insensitive).
- **Default** between adjacent terms: **`AND`**.
- **Precedence**: sequential left-to-right. `NOT` applies to the **next** term only. There is no parenthesis grouping.
- Pure **`AND`** chains of three or more terms use a **conjunctive SQL** path for stable counts and performance.
- **`OR`**: unions hit sets when no `MUST` clauses; otherwise OR hits are **added** to MUST intersection.
- **`NOT`**: removes verses matching the negated term from the result set.

### Filters

- UI / API: `testament` (`OT` / `NT`), `book_osis`, `edition_id`, `sort` (`relevance` | `canonical`).
- Inline: `testament:OT`, `book:John` (normalized to parser fields).

## Normalization

- Case-insensitive.
- Latin accent folding for search keys (French editions).
- Display text and verse labels remain unnormalized in the reader.

## Malformed queries

- Empty query → no results.
- Unclosed `"` quote → phrase not recognized; remainder tokenized as words.
- Unknown operators treated as literal words after normalization.
- FTS syntax errors fall back to `LIKE`/exact paths where possible.

## Suggestions (`search_suggest`)

Rank order (deterministic): **exact** → **reference** → **prefix** → **substring** → **fuzzy** (Damerau–Levenshtein distance ≤ 2 on bounded vocabulary slice). Edition-aware via `search_vocabulary`. Does **not** auto-replace the query. Empty search pages may include `suggestions` from `no_results_alternatives`.

Frontend debounces input (~250 ms) and ignores stale responses via request generation counter.

## Substring vs FTS5 trigram

Evaluated **normalized `LIKE '%…%'`** on `verses.search_text` with existing btree/FTS infrastructure versus adding a dedicated **FTS5 trigram** index.

| Criterion | LIKE + FTS prefix | Trigram index (not added) |
| --- | --- | --- |
| p95 substring (62k verses, warm) | **~59 ms** measured | Not built — estimated larger DB + rebuild cost |
| Engineering target (p95 &lt; 150 ms) | Met | — |
| Complexity | Reuses current schema | Extra index maintenance on corpus upgrade |

**Decision:** keep **FTS5 + bounded LIKE** for 0.1B.1. Revisit trigram if substring p95 regresses or corpus grows substantially.

## Known limitations

- Relevance ranking is BM25 for FTS branches; substring/exact branches use simpler ordering.
- `total_estimate` may exceed returned page size; pagination is offset/limit stable for a fixed query/filter set.
- Very common terms can be slower (see `docs/BENCHMARKS.md`).