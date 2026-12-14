use rusqlite::Connection;
use versefolio_lib::db::workspace::{
    create_space, migrate_workspace, read_workspace_schema_version, WORKSPACE_SCHEMA_VERSION,
};
use versefolio_lib::db::workspace_highlights::{highlights_for_chapter, upsert_highlights};
use versefolio_lib::db::workspace_knowledge::{rebuild_knowledge_index, search_knowledge};
use versefolio_lib::db::workspace_notes::{create_standalone_note, update_standalone_note};
use versefolio_lib::db::scripture::{migrate_scripture, seed_demo_corpus};

fn migrate_v3_only(conn: &Connection) {
    conn.execute_batch(
        "
        CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        CREATE TABLE spaces (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, note TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
            parent_id TEXT, description TEXT, icon TEXT, color TEXT, sort_order INTEGER NOT NULL DEFAULT 0,
            is_expanded INTEGER NOT NULL DEFAULT 1
        );
        CREATE TABLE space_items (
            id TEXT PRIMARY KEY, space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            sort_order INTEGER NOT NULL, edition_id TEXT NOT NULL, note TEXT, created_at TEXT NOT NULL,
            capture_key TEXT NOT NULL, item_kind TEXT NOT NULL DEFAULT 'passage',
            title TEXT, body_markdown TEXT, lexical_strong TEXT, lexical_lemma TEXT, lexical_language TEXT, lexical_label TEXT,
            updated_at TEXT, UNIQUE (space_id, capture_key)
        );
        CREATE TABLE space_item_verses (
            id INTEGER PRIMARY KEY, space_item_id TEXT NOT NULL REFERENCES space_items(id) ON DELETE CASCADE,
            sort_order INTEGER NOT NULL, edition_id TEXT NOT NULL, osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL, verse INTEGER NOT NULL
        );
        CREATE TABLE tags (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
        CREATE TABLE space_tags (
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (space_id, tag_id)
        );
        CREATE TABLE space_item_tags (
            space_item_id TEXT NOT NULL REFERENCES space_items(id) ON DELETE CASCADE,
            tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (space_item_id, tag_id)
        );
        CREATE TABLE space_note_refs (
            id INTEGER PRIMARY KEY,
            space_item_id TEXT NOT NULL REFERENCES space_items(id) ON DELETE CASCADE,
            ref_kind TEXT NOT NULL,
            edition_id TEXT,
            osis_id TEXT,
            chapter INTEGER,
            verse INTEGER,
            strong_id TEXT,
            linked_item_id TEXT
        );
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        INSERT INTO schema_meta VALUES ('workspace_schema_version', '3');
        INSERT INTO spaces VALUES ('sp-v3', 'V3 Space', NULL, '2020-01-01T00:00:00Z', '2020-01-01T00:00:00Z', NULL, NULL, NULL, NULL, 0, 1);
        ",
    )
    .unwrap();
}

#[test]
fn migrates_v3_workspace_to_v4_adds_highlights_and_knowledge() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_v3_only(&conn);
    assert_eq!(read_workspace_schema_version(&conn), 3);
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    let name: String = conn
        .query_row("SELECT name FROM spaces WHERE id = 'sp-v3'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(name, "V3 Space");
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE name = 'verse_highlights'",
        [],
        |r| r.get::<_, i64>(0),
    )
    .unwrap();
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE name = 'workspace_knowledge_docs'",
        [],
        |r| r.get::<_, i64>(0),
    )
    .unwrap();
}

#[test]
fn highlights_and_knowledge_search_integration() {
    let scripture = Connection::open_in_memory().unwrap();
    migrate_scripture(&scripture).unwrap();
    seed_demo_corpus(&scripture).unwrap();
    let workspace = Connection::open_in_memory().unwrap();
    migrate_workspace(&workspace).unwrap();

    let highlights = upsert_highlights(&workspace, "BSB", "John", 3, &[16, 17], "gold").unwrap();
    assert_eq!(highlights.len(), 2);
    let chapter_hl = highlights_for_chapter(&workspace, "BSB", "John", 3).unwrap();
    assert_eq!(chapter_hl.len(), 2);

    let sp = create_space(&workspace, "Phase C", None).unwrap();
    let note = create_standalone_note(&workspace, &sp.id, "Faith note").unwrap();
    update_standalone_note(
        &workspace,
        &note.id,
        None,
        Some("Searching grace and peace in John."),
        None,
    )
    .unwrap();
    rebuild_knowledge_index(&workspace, &scripture).unwrap();
    let hits = search_knowledge(&workspace, "grace", None, None, "relevance", 20).unwrap();
    assert!(hits.iter().any(|h| h.item_id.as_deref() == Some(note.id.as_str())));
    let hl_hits = search_knowledge(&workspace, "John", None, Some(&["highlight".to_string()]), "relevance", 20)
        .unwrap();
    assert!(!hl_hits.is_empty());
}