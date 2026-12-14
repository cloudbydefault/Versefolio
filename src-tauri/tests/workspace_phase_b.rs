use rusqlite::Connection;
use versefolio_lib::db::workspace::{
    add_space_item, create_space, migrate_workspace, read_workspace_schema_version,
    WORKSPACE_SCHEMA_VERSION,
};
use versefolio_lib::db::workspace_hierarchy::{
    create_child_space, delete_space_with_strategy, is_descendant, move_space,
};
use versefolio_lib::db::workspace_items_ext::move_items_to_space;
use versefolio_lib::db::workspace_notes::{create_standalone_note, update_standalone_note};
use versefolio_lib::db::workspace_search::search_space;
use versefolio_lib::db::scripture::{migrate_scripture, seed_demo_corpus};
use versefolio_lib::models::VerseRef;

fn migrate_v2_only(conn: &Connection) {
    conn.execute_batch(
        "
        CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        CREATE TABLE spaces (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, note TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL
        );
        CREATE TABLE space_items (
            id TEXT PRIMARY KEY, space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            sort_order INTEGER NOT NULL, edition_id TEXT NOT NULL, note TEXT, created_at TEXT NOT NULL,
            capture_key TEXT NOT NULL, UNIQUE (space_id, capture_key)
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
        CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        INSERT INTO schema_meta VALUES ('workspace_schema_version', '2');
        INSERT INTO spaces VALUES ('sp-truth', 'Truth', NULL, '2020-01-01T00:00:00Z', '2020-01-01T00:00:00Z');
        ",
    )
    .unwrap();
}

#[test]
fn migrates_v2_workspace_to_v3_preserving_space_id() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_v2_only(&conn);
    assert_eq!(read_workspace_schema_version(&conn), 2);
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    let name: String = conn
        .query_row("SELECT name FROM spaces WHERE id = 'sp-truth'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(name, "Truth");
}

#[test]
fn hierarchy_blocks_cycles_and_supports_nesting() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_workspace(&conn).unwrap();
    let root = create_space(&conn, "Characters", None).unwrap();
    let child = create_child_space(&conn, &root.id, "Elisha", Some("prophet")).unwrap();
    let leaf = create_child_space(&conn, &child.id, "Dothan", None).unwrap();
    assert!(is_descendant(&conn, &root.id, &leaf.id).unwrap());
    assert!(move_space(&conn, &root.id, Some(&leaf.id), None).is_err());
    assert!(move_space(&conn, &leaf.id, Some(&root.id), None).is_ok());
}

#[test]
fn notes_search_and_item_move() {
    let scripture = Connection::open_in_memory().unwrap();
    migrate_scripture(&scripture).unwrap();
    seed_demo_corpus(&scripture).unwrap();
    let workspace = Connection::open_in_memory().unwrap();
    migrate_workspace(&workspace).unwrap();
    let a = create_space(&workspace, "A", None).unwrap();
    let b = create_space(&workspace, "B", None).unwrap();
    let note = create_standalone_note(&workspace, &a.id, "Covenant study").unwrap();
    update_standalone_note(
        &workspace,
        &note.id,
        None,
        Some("Messianic **hope** in Isaiah"),
        None,
    )
    .unwrap();
    let refs = vec![VerseRef {
        edition_id: "BSB".into(),
        osis_id: "John".into(),
        chapter: 3,
        verse: 16,
    }];
    let item = add_space_item(&scripture, &workspace, &a.id, &refs, None).unwrap();
    move_items_to_space(&scripture, &workspace, &[item.id.clone()], &b.id, "move").unwrap();
    let hits = search_space(&workspace, &a.id, "hope", true).unwrap();
    assert!(!hits.is_empty());
    delete_space_with_strategy(&workspace, &a.id, "promote_children", Some(&b.id)).unwrap();
}