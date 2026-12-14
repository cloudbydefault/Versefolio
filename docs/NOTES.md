# Standalone Markdown notes

Notes are workspace `space_items` with `item_kind = note`. They do **not** replace:

- Space-level notes (`spaces.note`)
- Passage capture notes (`space_items.note` on passage/lexical rows)

## Fields

- `title`, `body_markdown`, `updated_at`
- Optional `space_note_refs` links (verse, Strong, or linked capture id)
- Tags via existing `space_item_tags`

## Editor

Center pane: edit/preview toggle, debounced autosave (~600ms), save status. Inspector shows metadata/tags; long writing stays in the center pane.