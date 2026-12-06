# Database migrations

## scripture.sqlite — version 1

- Tables: `editions`, `books`, `book_aliases`, `verses`, `import_manifest`, `schema_meta`
- Optional FTS5 virtual table `verses_fts` when SQLite is compiled with FTS5 (bundled rusqlite).
- Seeded from embedded demo fixture when the database has zero verses.

## workspace.sqlite — version 1

- Tables: `spaces`, `space_items`, `space_item_verses`, `tags`, `space_tags`, `space_item_tags`, `settings`, `schema_meta`
- `space_items.capture_key` prevents duplicate identical captures within a Space.
- Foreign keys enabled; `ON DELETE CASCADE` for Space-owned rows.

Upgrades must never drop user workspace data. Corpus may be rebuilt or re-imported without touching `workspace.sqlite`.