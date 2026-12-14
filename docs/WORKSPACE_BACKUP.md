# Workspace backup and restore

## What is included

`workspace.sqlite` backup via SQLite online backup API:

- Spaces (hierarchy), captures, standalone notes, tags, ordering
- Verse **highlights** and personal knowledge FTS content (schema v4)
- **Reference captures** (`reference_kind`, `reference_entity_id` on space items, schema v5)
- Workspace `settings` (including research tab session, theme, reading settings, search history, inspector state)

## What is excluded

- Installed **Scripture corpus** (`scripture.sqlite` in app data)
- **LSG annotation** rows — use Library annotation JSONL import/export
- Bundled `src-tauri/resources/scripture.sqlite`

## Files

- User-chosen `*.sqlite` backup
- Sidecar `*.versefolio-backup.json` with counts and schema version

## Restore

1. Preview compatibility (`workspace_restore_preview`)
2. Confirm in UI
3. Safety copy `workspace.pre-restore-<timestamp>.sqlite` beside app data
4. Replace workspace and reload connection
5. Rebuild **My Knowledge** search index from restored rows (automatic)

Failed restore: safety copy remains for manual recovery.