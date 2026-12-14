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

The sidebar **Delete Space** action opens a plan dialog (`spaces_delete_plan` → `spaces_delete_with_strategy`):

| Strategy | Behavior |
|----------|----------|
| `promote_children` | Default when supported: child Spaces reparent to the deleted Space’s parent; optional destination Space for research objects. |
| `require_empty` | Allowed only when the subtree has no descendant Spaces and no items. |
| `delete_cascade` | Removes the Space and all descendants; UI requires typing `DELETE`. |

Counts shown: direct children, total descendant Spaces, and items in the subtree.

## In-Space ordering

With filter **All**, items reorder via drag handles (HTML5 DnD on the list, not a second DnD stack), insertion indicators, and item context menu **Move up/down**. Persistence: `spaces_items_reorder` with optimistic UI and rollback on failure. Reorder is disabled while a type filter is active (order would be ambiguous).

## Bulk actions

Multi-select (checkbox / modifier clicks) supports bulk tagging and bulk remove with a toast **Undo** that restores prior placement.

## Drag and drop

Payload MIME: `application/vnd.versefolio.dnd+json` (`verses` | `space_items` | `space`). Legacy verse JSON remains supported for drops.

Sidebar: auto-scroll during drag, expand collapsed Space targets on hover, invalid targets styled (e.g. parent into descendant). **Alt** while dragging space items copies instead of moving. **Escape** cancels the drag session. Item drags start from handles to avoid conflicting with Scripture selection or note editing.

## After workspace restore

Backup restore flushes/cancels pending note autosave, then reloads Spaces, tags, items, clears selections and inspector, and navigates to a safe Space or Scripture view (`docs/WORKSPACE_BACKUP.md`).