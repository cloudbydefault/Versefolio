use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use versefolio_lib::db::open_connection;
use versefolio_lib::db::workspace::{
    create_space, migrate_workspace, read_workspace_schema_version, WORKSPACE_SCHEMA_VERSION,
};
use versefolio_lib::db::workspace_prayer::{
    create_journal_entry, create_prayer_card, create_prayer_item, get_prayer_card, list_prayer_cards,
    update_journal_entry, update_prayer_item,
};
use versefolio_lib::models::VerseRef;
use versefolio_lib::models::PrayerCardFilter;

fn fixture_v5_workspace(dir: &Path) -> PathBuf {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/upgrade-beta2-v5/workspace.sqlite");
    let dst = dir.join("workspace.sqlite");
    fs::copy(&src, &dst).expect("tracked v5 workspace fixture");
    dst
}

#[test]
fn migrate_v5_fixture_preserves_spaces_and_adds_prayer_tables() {
    let tmp = tempfile::tempdir().unwrap();
    let path = fixture_v5_workspace(tmp.path());
    let before = open_connection(&path).unwrap();
    let before_version = read_workspace_schema_version(&before);
    assert_eq!(before_version, 5, "fixture must exercise the v5 upgrade");
    // The checked-in v5 fixture has no personal data. Seed only its temp copy.
    before
        .execute(
            "INSERT INTO spaces (id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            ["sample-space", "Sample Space", "2026-01-01T00:00:00Z"],
        )
        .unwrap();
    let space_name: String = before
        .query_row("SELECT name FROM spaces LIMIT 1", [], |r| r.get(0))
        .unwrap();
    let space_count: i64 = before
        .query_row("SELECT COUNT(*) FROM spaces", [], |r| r.get(0))
        .unwrap();
    drop(before);

    let conn = open_connection(&path).unwrap();
    if before_version < WORKSPACE_SCHEMA_VERSION {
        migrate_workspace(&conn).unwrap();
    }
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    let after_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM spaces", [], |r| r.get(0))
        .unwrap();
    assert_eq!(after_count, space_count);
    let still: String = conn
        .query_row("SELECT name FROM spaces LIMIT 1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(still, space_name);

    let prayer_tables = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name='prayer_cards'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap();
    assert_eq!(prayer_tables, 1);
}

#[test]
fn prayer_crud_and_search_after_v6_migration() {
    let tmp = tempfile::tempdir().unwrap();
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();
    create_space(&conn, "Fixture", None).unwrap();

    let card = create_prayer_card(
        &conn,
        "Neighbors",
        "Pray for peace",
        "Community",
        "#6366f1",
        Some("Kenya"),
        Some("Nairobi"),
    )
    .unwrap();
    create_prayer_item(&conn, &card.id, "Open doors", "Wisdom for outreach", None, None)
        .unwrap();

    let hits = list_prayer_cards(&conn, PrayerCardFilter::Ongoing, Some("Nairobi")).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].prayer_count, 1);
}

#[test]
fn update_prayer_item_preserves_id_and_scripture_journal_refs() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();
    create_space(&conn, "Fixture", None).unwrap();

    let card = create_prayer_card(&conn, "Card", "", "", "#6366f1", None, None).unwrap();
    let item = create_prayer_item(&conn, &card.id, "First", "Body", None, None).unwrap();
    let refs = vec![VerseRef {
        edition_id: "kjv".into(),
        osis_id: "John".into(),
        chapter: 3,
        verse: 16,
    }];
    let entry = create_journal_entry(
        &conn,
        &card.id,
        "scripture",
        "Ref note",
        "2026-01-10",
        None,
        None,
        &refs,
    )
    .unwrap();
    assert_eq!(entry.scripture_refs.len(), 1);

    let updated = update_prayer_item(
        &conn,
        &item.id,
        "Renamed",
        "New body",
        Some("USA"),
        Some("Austin"),
        Some("2026-02-01"),
        Some(true),
    )
    .unwrap();
    assert_eq!(updated.id, item.id);
    assert!(updated.is_answered);
    assert_eq!(updated.created_at, "2026-02-01T12:00:00Z");

    let detail = get_prayer_card(&conn, &card.id).unwrap();
    let journal = detail
        .journal
        .into_iter()
        .find(|e| e.id == entry.id)
        .expect("journal entry kept");
    assert_eq!(journal.scripture_refs[0].osis_id, "John");
}

#[test]
fn journal_entry_date_change_affects_sort_order() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    migrate_workspace(&conn).unwrap();
    create_space(&conn, "Fixture", None).unwrap();

    let card = create_prayer_card(&conn, "Card", "", "", "#6366f1", None, None).unwrap();
    let early = create_journal_entry(&conn, &card.id, "note", "Early", "2026-01-01", None, None, &[])
        .unwrap();
    let late = create_journal_entry(&conn, &card.id, "note", "Late", "2026-12-01", None, None, &[])
        .unwrap();

    update_journal_entry(
        &conn,
        &late.id,
        "note",
        "Late",
        "2026-02-01",
        None,
        None,
        &[],
    )
    .unwrap();

    let detail = get_prayer_card(&conn, &card.id).unwrap();
    let dates: Vec<_> = detail.journal.iter().map(|e| e.entry_date.as_str()).collect();
    assert_eq!(dates, vec!["2026-02-01", "2026-01-01"]);
    assert_ne!(early.id, late.id);
}

#[test]
fn repeated_startup_migration_is_idempotent() {
    let tmp = tempfile::tempdir().unwrap();
    let path = fixture_v5_workspace(tmp.path());
    for _ in 0..3 {
        let conn = open_connection(&path).unwrap();
        migrate_workspace(&conn).unwrap();
        assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    }
}