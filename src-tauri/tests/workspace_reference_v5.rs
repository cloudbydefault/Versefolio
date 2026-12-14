use rusqlite::Connection;
use versefolio_lib::db::workspace::{
    add_space_reference_item, create_space, migrate_workspace, read_workspace_schema_version,
    WORKSPACE_SCHEMA_VERSION,
};

#[test]
fn migrates_v4_to_v5_and_reference_capture_indexed() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "
        CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        INSERT INTO schema_meta VALUES ('workspace_schema_version', '4');
        CREATE TABLE spaces (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, note TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
            parent_id TEXT, description TEXT, icon TEXT, color TEXT, sort_order INTEGER NOT NULL DEFAULT 0,
            is_expanded INTEGER NOT NULL DEFAULT 1
        );
        CREATE TABLE space_items (
            id TEXT PRIMARY KEY, space_id TEXT NOT NULL, sort_order INTEGER NOT NULL,
            edition_id TEXT NOT NULL, note TEXT, created_at TEXT NOT NULL, capture_key TEXT NOT NULL,
            item_kind TEXT NOT NULL DEFAULT 'passage', title TEXT, body_markdown TEXT,
            lexical_strong TEXT, lexical_lemma TEXT, lexical_language TEXT, lexical_label TEXT,
            updated_at TEXT, UNIQUE (space_id, capture_key)
        );
        CREATE TABLE space_item_verses (
            id INTEGER PRIMARY KEY, space_item_id TEXT NOT NULL, sort_order INTEGER NOT NULL,
            edition_id TEXT NOT NULL, osis_id TEXT NOT NULL, chapter INTEGER NOT NULL, verse INTEGER NOT NULL
        );
        CREATE TABLE tags (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
        CREATE TABLE space_tags (space_id TEXT NOT NULL, tag_id TEXT NOT NULL, PRIMARY KEY (space_id, tag_id));
        CREATE TABLE space_item_tags (space_item_id TEXT NOT NULL, tag_id TEXT NOT NULL, PRIMARY KEY (space_item_id, tag_id));
        CREATE TABLE space_note_refs (
            id INTEGER PRIMARY KEY, space_item_id TEXT NOT NULL, ref_kind TEXT NOT NULL,
            edition_id TEXT, osis_id TEXT, chapter INTEGER, verse INTEGER, strong_id TEXT, linked_item_id TEXT
        );
        CREATE TABLE verse_highlights (
            id TEXT PRIMARY KEY, edition_id TEXT NOT NULL, osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL, verse INTEGER NOT NULL, color TEXT NOT NULL, created_at TEXT NOT NULL
        );
        CREATE TABLE workspace_knowledge_docs (
            id TEXT PRIMARY KEY, space_id TEXT, item_id TEXT, kind TEXT NOT NULL,
            title TEXT NOT NULL, body TEXT NOT NULL, tags TEXT NOT NULL, updated_at TEXT NOT NULL
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        ",
    )
    .unwrap();
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    let cols: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('space_items') WHERE name IN ('reference_kind','reference_entity_id')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(cols, 2);
    let sp = create_space(&conn, "References", None).unwrap();
    let item = add_space_reference_item(
        &conn,
        &sp.id,
        "person",
        "theo_person:david_994",
        Some("David"),
        Some("Saul contrast study"),
    )
    .unwrap();
    assert_eq!(item.reference_kind.as_deref(), Some("person"));
    assert_eq!(
        item.reference_entity_id.as_deref(),
        Some("theo_person:david_994")
    );
}