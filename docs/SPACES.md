# Spaces — hierarchical research collections

Workspace schema **v3** adds nested Spaces while preserving stable Space IDs from earlier releases.

## Hierarchy

- Each Space has optional `parent_id`, sibling `sort_order`, `description`, optional `icon`/`color`, and persisted `is_expanded` for the sidebar tree.
- Child Spaces are shown in the sidebar tree and as shortcuts in the Space workspace.
- Moves reject cycles (a Space cannot move under its descendants).

## Content

- **Passage captures** and **lexical captures** behave as in 0.2.x (per-item notes and tags unchanged).
- **Standalone notes** (`item_kind = note`) are ordered content with title + Markdown body.
- Child Spaces are listed separately from ordered items.

## Deletion

Use `spaces_delete_plan` + `spaces_delete_with_strategy`:

- `require_empty` — safest default.
- `promote_children` — reparent child Spaces; optional `move_items_to` for captures.
- `delete_cascade` — explicit destructive removal of descendants (UI must confirm).

## Drag and drop

Payload MIME: `application/vnd.versefolio.dnd+json` (`verses` | `space_items` | `space`). Legacy verse JSON remains supported for drops.