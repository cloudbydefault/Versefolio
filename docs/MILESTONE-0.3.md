# Milestone 0.3 — Personal Scripture Knowledge Workspace

**Branch:** `feature/full-corpus-search`  
**Phase A:** accepted (manual GUI)  
**Phase B:** completion checkpoint — hierarchical Spaces, safe delete/reorder, notes, backup + UI refresh  
**Phase C:** not started (requires explicit approval)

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

### Manual acceptance (user)

See checklist in Phase B delivery — not claimed by engineering.

## Phase C — Preview

Research tabs, global knowledge search, backlinks, Obsidian export — blocked on Phase B review.