# Architecture (milestone 0.1A)

## Stack

- **Shell:** Tauri 2 (Rust) + React 19 + TypeScript + Vite
- **Persistence:** Two SQLite files under the macOS application data directory:
  - `scripture.sqlite` — rebuildable corpus (demo fixture in 0.1A)
  - `workspace.sqlite` — user-owned Spaces, notes, tags, settings

## Boundaries

- Frontend calls Rust only through typed `invoke` wrappers in `src/api/client.ts`.
- SQL runs in Rust with parameterized queries; no arbitrary SQL from the UI.
- Corpus text is immutable at runtime; workspace mutations use transactions.

## Major modules

| Layer | Location | Responsibility |
|-------|----------|----------------|
| UI shell | `src/components/shell/` | Three-pane layout (sidebar / workspace / inspector), design tokens, Spaces in sidebar |
| Design system | `src/styles/`, `src/components/ui/` | CSS variables, shared controls, bundled Inter + Source Serif 4 |
| API | `src/api/client.ts` | Tauri command bridge |
| Commands | `src-tauri/src/commands/` | Narrow IPC surface |
| Corpus DB | `src-tauri/src/db/scripture.rs` | Editions, verses, FTS5, reference-aware search |
| Workspace DB | `src-tauri/src/db/workspace.rs` | Spaces, ordered captures, tags, settings |
| Reference | `src-tauri/src/reference/parser.rs` | OSIS-oriented reference parsing for fixture books |

## Future milestones

Importer pipelines, full LSG/BSB corpus, trigram/substring indexes, STEPBible original languages, and export/backup are intentionally **not** implemented in 0.1A; UI surfaces them as disabled or documentation-only where needed.