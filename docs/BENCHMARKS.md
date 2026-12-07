# Performance benchmarks (0.1B.1)

Measurements taken on **Apple M2 Pro**, **32 GB RAM**, macOS, **aarch64**. Corpus: bundled `src-tauri/resources/scripture.sqlite` (**~45 MB** on disk, **62 256** verse rows).

## Method

```bash
cd src-tauri
cargo run --release --bin bench_search -- resources/scripture.sqlite
```

- **Warm-up:** 5 iterations per query.
- **Sample:** 40 iterations; report **p50** and **p95** latency in milliseconds.
- **Edition:** LSG1910 for search/suggest unless noted.
- **Cold vs warm:** numbers below are **warm** (process already running, SQLite cache hot). First query after cold app launch may be higher; not separately recorded in this run.

## Results (2025-12-07)

| Operation | Query / action | p50 (ms) | p95 (ms) | Target p95 |
| --- | --- | ---: | ---: | ---: |
| Exact word | `foi` | 41.8 | 44.0 | 150 |
| Prefix | `amou` | 44.6 | 53.1 | 150 |
| Substring | `lised` | 55.8 | 58.7 | 150 |
| Phrase | `"ne crains point"` | 0.7 | 0.8 | 150 |
| Boolean | `foi AND amour` | 8.5 | 9.4 | 150 |
| Reference | `Jean 3:16` | 0.1 | 0.1 | — |
| Suggestions | `melchised` | 19.4 | 20.6 | **100** |
| Chapter load | BSB John 3 | 0.0 | 0.1 | **100** |

### Targets

| Area | Target | Result |
| --- | --- | --- |
| Warm indexed search (first page) | p95 &lt; 150 ms | **Met** for sampled queries (max 58.7 ms substring) |
| Suggestions | p95 &lt; 100 ms | **Met** (20.6 ms) |
| Chapter load | p95 &lt; 100 ms | **Met** (0.1 ms) |

### Not measured in this binary

- First application launch (UI + Tauri shell).
- Corpus upgrade / `activate` swap (run manually in staging; see `docs/MIGRATIONS.md`).
- Production DMG install cold start.

## Index notes

- FTS5 virtual table `verses_fts` on normalized text.
- Vocabulary table `search_vocabulary` for suggestions (edition-scoped).
- No separate trigram FTS index (see `docs/SEARCH.md`).

## Reproduce

Ensure full corpus is built (`npm run build:corpus`) so `resources/scripture.sqlite` matches production. Re-run the bench command after hardware or schema changes and update this table.