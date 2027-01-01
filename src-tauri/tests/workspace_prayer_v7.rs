use rusqlite::Connection;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::workspace::{migrate_workspace, read_workspace_schema_version, WORKSPACE_SCHEMA_VERSION};
use versefolio_lib::db::workspace_prayer::{create_prayer_card, get_prayer_card};
use versefolio_lib::db::workspace_prayer_themes::{
    create_prayer_custom_theme, delete_prayer_custom_theme, list_prayer_custom_themes,
    rename_prayer_custom_theme, BUILTIN_PRAYER_THEMES,
};
use versefolio_lib::reference::citation::parse_citations_to_refs;
use versefolio_lib::reference::parser::load_alias_map;

#[test]
fn v7_migration_imports_distinct_card_themes() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);

    create_prayer_card(&conn, "A", "", "My Outreach", "#6366f1", None, None).unwrap();
    create_prayer_card(&conn, "B", "", "My Outreach", "#6366f1", None, None).unwrap();
    create_prayer_card(&conn, "C", "", BUILTIN_PRAYER_THEMES[0], "#6366f1", None, None).unwrap();
    versefolio_lib::db::workspace_prayer_themes::sync_prayer_custom_themes_from_cards(&conn).unwrap();

    let themes = list_prayer_custom_themes(&conn).unwrap();
    assert_eq!(themes.len(), 1);
    assert_eq!(themes[0].name, "My Outreach");
}

#[test]
fn custom_theme_rename_updates_cards() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();

    let theme = create_prayer_custom_theme(&conn, "Campus", None).unwrap();
    let card = create_prayer_card(&conn, "U", "", "Campus", "#6366f1", None, None).unwrap();
    rename_prayer_custom_theme(&conn, &theme.id, "University").unwrap();
    let detail = get_prayer_card(&conn, &card.id).unwrap();
    assert_eq!(detail.summary.theme, "University");
}

#[test]
fn delete_theme_reassigns_cards_without_deleting_journal() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();

    let theme = create_prayer_custom_theme(&conn, "Old", None).unwrap();
    let card = create_prayer_card(&conn, "Keep", "", "Old", "#6366f1", None, None).unwrap();
    use versefolio_lib::db::workspace_prayer::create_journal_entry;
    create_journal_entry(&conn, &card.id, "note", "Journal text", "2026-01-01", None, None, &[])
        .unwrap();

    delete_prayer_custom_theme(&conn, &theme.id, Some("Family"), false).unwrap();
    let detail = get_prayer_card(&conn, &card.id).unwrap();
    assert_eq!(detail.summary.theme, "Family");
    assert_eq!(detail.journal.len(), 1);
    assert!(list_prayer_custom_themes(&conn).unwrap().is_empty());
}

#[test]
fn theme_name_validation_is_case_insensitive() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();
    create_prayer_custom_theme(&conn, "Neighbors", None).unwrap();
    assert!(create_prayer_custom_theme(&conn, "neighbors", None).is_err());
}

#[test]
fn parse_citations_expands_ranges_against_demo_corpus() {
    let conn = Connection::open_in_memory().unwrap();
    versefolio_lib::db::scripture::migrate_scripture(&conn).unwrap();
    versefolio_lib::db::scripture::seed_demo_corpus(&conn).unwrap();
    let aliases = load_alias_map(&conn).unwrap();
    let refs = parse_citations_to_refs(&conn, "BSB", "John 3:16-17", &aliases).unwrap();
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0].verse, 16);
}

#[test]
fn file_workspace_migration_creates_verified_backup_sidecar() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("workspace.sqlite");
    {
        let conn = open_connection(&path).unwrap();
        migrate_workspace(&conn).unwrap();
        assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    }
    let has_backup = std::fs::read_dir(tmp.path())
        .unwrap()
        .any(|e| {
            e.as_ref()
                .map(|x| x.file_name().to_string_lossy().contains("backup"))
                .unwrap_or(false)
        });
    assert!(has_backup, "expected verified backup during schema upgrade");
}