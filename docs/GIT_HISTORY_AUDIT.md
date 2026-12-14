# Git history privacy audit (pre-publication)

Audit date: 2026-12-14 (updated). Branch: `feature/full-corpus-search`. **Original `~/Developer/Versefolio`:** no history rewrite. **Publication `~/Developer/Versefolio-Public`:** filter-repo applied 2026-12-14 (see `docs/PUBLICATION_TECHNICAL_DELIVERY.md`).

## Method

- Enumerated all blobs: `git rev-list --objects --all`
- Sorted largest objects; searched paths for `.sqlite`, `workspace`, `jsonl`, `/Users/`, credentials
- Compared current `git ls-files` to historical paths
- Reviewed `.gitignore` and `src-tauri/.taurignore`

## Findings

### High priority (history still contains)

| Object | Size (approx.) | Introduced | Removed from tree | Risk |
|--------|----------------|------------|-------------------|------|
| `src-tauri/resources/scripture.sqlite.pre-repair` | ~195 MiB | `5e29e28` (0.2.2) | `2cad8ab` | **Corpus repair backup**, not a user workspace, but **must not ship in a public clone history** (size + unnecessary duplication of Scripture DB) |
| `src-tauri/resources/scripture.sqlite-journal` | ~281 KiB | `cc322da` era | `cc322da` | SQLite **journal sidecar** (build artifact) |
| `src-tauri/resources/scripture-repair.sqlite-journal` | ~281 KiB | same | same | SQLite journal sidecar |

**Not found in history:** `workspace.sqlite`, personal notes, `.env`, API keys, `data/generated/lsg_strong_markup.jsonl` blobs, or full `reference.sqlite` / production `scripture.sqlite` committed as tracked release artifacts.

### Low priority / informational

- Tooling source for LSG JSONL extraction (`extract_lsg_strong_jsonl.rs`) is in history — **source only**, not annotation data.
- No matches for `jonathanduthil` or `/Users/…` in committed **source/docs** history (grep on patches).
- **Release binary note:** a local `Versefolio.app` built on a developer machine may embed `CARGO_MANIFEST_DIR` strings (dev corpus path fallback) and `~/.cargo/…` paths in the Mach-O binary — see `docs/PUBLICATION_BLOCKERS.md`. That is a **build artifact** issue, not a Git blob leak.

## Current tree (HEAD)

Tracked files are appropriate for publication (code, docs, GeoJSON map assets, lockfiles, icons). Large databases and downloaded sources remain **gitignored**.

## Publication copy (completed)

`git filter-repo` in `~/Developer/Versefolio-Public` removed:

- `src-tauri/resources/scripture.sqlite.pre-repair`
- `src-tauri/resources/scripture.sqlite-journal`
- `src-tauri/resources/scripture-repair.sqlite-journal`

Post-filter: no blobs > 100 MiB; `.git` ~1.0M vs ~55M on original.

## Recommended follow-ups

1. Publish from **Versefolio-Public** only; keep original dev repo private/local if history size matters.
2. Add CI check: reject commits adding `*.sqlite`, `*.sqlite-journal`, `*.pre-repair`, `data/generated/`.

## `.gitignore` / `.taurignore`

`.gitignore` already excludes `*.sqlite`, sidecars, `release/`, `data/sources/**` downloads, and `data/generated/`. **Suggested addition:** explicit `*-repair.sqlite-journal` (partially covered by `*.sqlite-journal`). `.taurignore` correctly skips `resources/**/*.sqlite` from dev watch rebuilds.