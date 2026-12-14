# Architecture

## Stack

- **Shell:** Tauri 2 (Rust) + React 19 + TypeScript + Vite
- **Persistence:** Two SQLite files under the macOS application data directory:
  - `scripture.sqlite` — rebuildable corpus (bundled full BSB + LSG1910 after 0.1B)
  - `workspace.sqlite` — user-owned Spaces, notes, tags, settings (v5 reference captures)
  - `reference.sqlite` — redistributable cross-refs, people, places, events (read-only at runtime)

## Boundaries

- Frontend calls Rust only through typed `invoke` wrappers in `src/api/client.ts`.
- SQL runs in Rust with parameterized queries; no arbitrary SQL from the UI.
- Corpus text is immutable at runtime; workspace mutations use transactions.
- USFM sources on disk are read-only; importer writes `scripture.sqlite` and optional dev-only lexical JSONL.

## Major modules

| Layer | Location | Responsibility |
|-------|----------|----------------|
| UI shell | `src/components/shell/` | Sidebar / workspace / inspector; Search workspace |
| Reader | `src/components/reader/` | Chapter view, `BookChapterPopover` (book/chapter/verse) |
| Design system | `src/styles/`, `src/components/ui/` | CSS variables, shared controls, bundled fonts |
| API | `src/api/client.ts` | Tauri command bridge |
| Commands | `src-tauri/src/commands/` | Narrow IPC surface |
| Corpus DB | `src-tauri/src/db/scripture.rs` | Editions, verses, FTS5, paginated search |
| Workspace DB | `src-tauri/src/db/workspace.rs` | Spaces, captures, tags, settings (schema v4: highlights) |
| Personal knowledge | `src-tauri/src/db/workspace_knowledge.rs` | FTS5 index over notes/Spaces/captures (not scripture FTS) |
| Phase C IPC | `src-tauri/src/commands/workspace_phase_c.rs` | Highlights, knowledge search, export, related studies |
| Reference | `src-tauri/src/reference/` | OSIS-oriented parsing and aliases |
| Search | `src-tauri/src/search/` | Query parse, engine, fuzzy suggest |
| Import | `src-tauri/src/import/` | USFM parse/strip, build, validate, lexical extract |
| Corpus lifecycle | `src-tauri/src/corpus/` | Bundle activation, demo→full upgrade, backups |

## Search data flow

1. UI debounces input → `search_suggest` (vocabulary + aliases + book names).
2. Submit → `search_verses_page` with edition, testament, book, sort, offset.
3. Rust `parse_search_query` → FTS5 / conjunctive SQL / boolean set ops on normalized keys.
4. Results return `match_terms` for highlighting; empty pages may include suggestions.

## Future milestones

Original-language tables (STEPBible), Strong’s UI (pending license), export/backup enhancements — not in 0.1B.1. See `docs/PROJECT.md`.