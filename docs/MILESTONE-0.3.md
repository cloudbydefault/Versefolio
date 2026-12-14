# Milestone 0.3 — Personal Scripture Knowledge Workspace

**Branch:** `feature/full-corpus-search`  
**Phase A:** accepted (manual GUI)  
**Phase B:** accepted (manual GUI)  
**Phase C:** engineering complete — `0.3.0-beta.1` target; manual acceptance pending

## Phase B — Advanced Spaces (engineering)

### Workspace schema v3

- Hierarchy: `parent_id`, `sort_order`, `description`, `icon`, `color`, `is_expanded`
- Standalone notes on `space_items` (`item_kind = note`) + `space_note_refs`
- Pre-migration **SQLite backup** when upgrading live workspace
- Tests: `src-tauri/tests/workspace_phase_b.rs`

### UI

- Sidebar **Spaces tree** (expand/collapse, drag Space nodes, safe delete dialog)
- **Space workspace**: breadcrumbs, filters, in-space search, notes editor, item reorder + DnD (Alt = copy), bulk tag/remove + undo
- Library → **Personal workspace backup** (exclude corpus / LSG JSONL) with automatic post-restore refresh

### Docs

- `docs/SPACES.md`, `docs/NOTES.md`, `docs/WORKSPACE_BACKUP.md`

## Phase C — Personal knowledge library

### Workspace schema v4

- `verse_highlights`, `workspace_knowledge_docs` + FTS5 knowledge index
- Migration v3 → v4 with pre-upgrade workspace backup
- Tests: `src-tauri/tests/workspace_phase_c.rs`

### UI

- **Research tab bar** (persisted `research_session_v1`): Scripture, Search, Lexicon, Space, Knowledge, Highlights
- **My Knowledge** sidebar search across notes, Spaces, captures, tags, highlights
- **Highlights** palette + Scripture reader styling; selection toolbar Highlight menu
- **Related studies** in inspector (verse, Strong, note backlinks)
- **Library** → Markdown/Obsidian export dialog

### Docs (stubs)

- `docs/RESEARCH_TABS.md`, `docs/KNOWLEDGE_SEARCH.md`, `docs/LINKS_AND_BACKLINKS.md`, `docs/HIGHLIGHTS.md`, `docs/OBSIDIAN_EXPORT.md`, `docs/MANUAL-ACCEPTANCE-0.3C.md`

### Packaging (C8)

- `npm run package:app` verifies bundled corpus exists, builds frontend, runs `tauri build` without corpus rebuild
- `tauri.conf.json` `beforeBuildCommand` is `npm run build` only