//! Simulates upgrading a populated pre-0.5.0 workspace (schema v5/v6) to v7 without losing study data.
use std::fs;
use std::path::Path;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::workspace::{
    backup_workspace_db, migrate_workspace, read_workspace_schema_version, WORKSPACE_SCHEMA_VERSION,
};

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../fixtures/upgrade-beta2-v5/{name}"))
}

fn count(conn: &rusqlite::Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0)
}

fn study_snapshot(conn: &rusqlite::Connection) -> (i64, i64, i64, i64, i64, i64) {
    (
        count(conn, "SELECT COUNT(*) FROM spaces"),
        count(conn, "SELECT COUNT(*) FROM space_items"),
        count(conn, "SELECT COUNT(*) FROM space_items WHERE item_kind = 'note'"),
        count(conn, "SELECT COUNT(*) FROM verse_highlights"),
        count(conn, "SELECT COUNT(*) FROM tags"),
        count(conn, "SELECT COUNT(*) FROM settings"),
    )
}

#[test]
fn populated_v6_fixture_reaches_v7_preserving_study_data() {
    let src = fixture("workspace-v6-populated.sqlite");
    assert!(src.is_file(), "missing {}", src.display());

    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("workspace.sqlite");
    fs::copy(&src, &path).unwrap();

    let before = open_connection(&path).unwrap();
    let ver_before = read_workspace_schema_version(&before);
    assert!(
        ver_before >= 5 && ver_before <= 6,
        "fixture schema {ver_before}"
    );
    let before_counts = study_snapshot(&before);
    assert!(before_counts.0 > 0, "expected populated spaces in fixture");
    drop(before);

    let backup = backup_workspace_db(&path).unwrap();
    let conn = open_connection(&path).unwrap();
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    let after_counts = study_snapshot(&conn);
    assert_eq!(after_counts, before_counts);

    assert!(
        count(&conn, "SELECT COUNT(*) FROM sqlite_master WHERE name='prayer_custom_themes'") == 1,
        "v7 prayer_custom_themes table"
    );
    drop(conn);

    let restored = open_connection(&backup).unwrap();
    assert_eq!(read_workspace_schema_version(&restored), ver_before);
    assert_eq!(study_snapshot(&restored), before_counts);
}

#[test]
fn minimal_v5_fixture_upgrades_to_v7() {
    let src = fixture("workspace.sqlite");
    assert!(src.is_file(), "missing {}", src.display());

    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("workspace.sqlite");
    fs::copy(&src, &path).unwrap();

    let conn = open_connection(&path).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), 5);
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
}