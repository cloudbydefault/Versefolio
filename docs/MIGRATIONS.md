# Database migrations

## scripture.sqlite — version 1

- Tables: `editions`, `books`, `book_aliases`, `verses`, `import_manifest`, `schema_meta`
- Optional FTS5 virtual table `verses_fts` when SQLite is compiled with FTS5 (bundled rusqlite).
- Seeded from embedded demo fixture when the database has zero verses.

## workspace.sqlite — version 1

- Tables: `spaces`, `space_items`, `space_item_verses`, `tags`, `space_tags`, `space_item_tags`, `settings`, `schema_meta`
- `space_items.capture_key` prevents duplicate identical captures within a Space.
- Foreign keys enabled; `ON DELETE CASCADE` for Space-owned rows.

### workspace.sqlite — version 3 (Milestone 0.3 Phase B)

- Nested Spaces (`parent_id`, `sort_order`, metadata), standalone notes (`item_kind = note`), `space_note_refs`.
- Pre-migration file backup when upgrading a live workspace.

### workspace.sqlite — version 4 (Milestone 0.3 Phase C)

- `verse_highlights` — edition-scoped verse highlights (personal, not captures).
- `workspace_knowledge_docs` + FTS5 `workspace_knowledge_fts` — offline personal knowledge search (separate from scripture FTS).
- Research session JSON stored in `settings` (`research_session_v1`).
- Pre-migration backup on v3 → v4; knowledge index rebuilt after restore or when empty.

### workspace.sqlite — version 5

- `space_items.reference_kind`, `reference_entity_id` for Bible Explorer captures.

### workspace.sqlite — version 6 (0.5.0 Prayer Journal)

- `prayer_cards`, `prayer_items`, `prayer_journal_entries`, `prayer_journal_scripture_refs`.
- Transactional migration with on-disk backup when upgrading an existing workspace (WAL checkpoint before copy).
- Startup migration already backed up sub-threshold workspaces; v6 adds a second backup inside the migration step when `conn.path()` is available.

Upgrades must never drop user workspace data. Corpus may be rebuilt or re-imported without touching `workspace.sqlite`.

## Corpus replacement (0.1B+)

Handled in `corpus/activate.rs` on startup when the bundled corpus version advances:

1. **Backup** existing `scripture.sqlite` beside the app data directory (SQLite backup API).
2. **Stage** new bundle copy; verify schema and verse counts.
3. **Verify** workspace captures still resolve against new corpus (`capture_key` + edition-aware verse refs).
4. **Swap** database atomically; leave backup for manual recovery if launch fails mid-flight.

`workspace.sqlite` is never deleted or overwritten during corpus upgrade. Failed staging keeps the previous scripture file active.

Synthetic tests: `tests/corpus_upgrade.rs` (workspace backup). Full interrupt/recovery testing should use temporary app data directories before release.