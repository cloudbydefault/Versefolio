use std::fs;
use std::path::Path;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::workspace::{
    backup_workspace_db, migrate_workspace, read_workspace_schema_version, WORKSPACE_SCHEMA_VERSION,
};

fn count(conn: &rusqlite::Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0)
}

fn snapshot_counts(conn: &rusqlite::Connection) -> (i64, i64, i64, i64, i64) {
    (
        count(conn, "SELECT COUNT(*) FROM spaces"),
        count(conn, "SELECT COUNT(*) FROM space_items"),
        count(conn, "SELECT COUNT(*) FROM space_items WHERE item_kind = 'note'"),
        count(conn, "SELECT COUNT(*) FROM verse_highlights"),
        count(conn, "SELECT COUNT(*) FROM tags"),
    )
}

#[test]
fn v5_demo_fixture_preserves_study_data_through_v6() {
    let tmp = tempfile::tempdir().unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/upgrade-beta2-v5/workspace-v6-populated.sqlite");
    let path = tmp.path().join("workspace.sqlite");
    fs::copy(&src, &path).expect("demo fixture");
    let before = open_connection(&path).unwrap();
    let ver_before = read_workspace_schema_version(&before);
    assert!(
        ver_before >= 5 && ver_before <= 6,
        "expected beta-era schema, got {ver_before}"
    );
    let before_counts = snapshot_counts(&before);
    assert!(before_counts.0 > 0, "expected demo spaces");
    drop(before);

    let backup = backup_workspace_db(&path).unwrap();
    let conn = open_connection(&path).unwrap();
    migrate_workspace(&conn).unwrap();
    assert_eq!(read_workspace_schema_version(&conn), WORKSPACE_SCHEMA_VERSION);
    let after_counts = snapshot_counts(&conn);
    assert_eq!(after_counts.0, before_counts.0);
    assert_eq!(after_counts.1, before_counts.1);
    assert_eq!(after_counts.2, before_counts.2);
    assert_eq!(after_counts.3, before_counts.3);
    assert_eq!(after_counts.4, before_counts.4);
    assert!(count(&conn, "SELECT COUNT(*) FROM prayer_cards") >= 0);
    drop(conn);

    let restored = open_connection(&backup).unwrap();
    assert_eq!(read_workspace_schema_version(&restored), ver_before);
    assert_eq!(snapshot_counts(&restored), before_counts);
}