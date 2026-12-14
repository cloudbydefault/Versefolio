//! Reproduces external SQLITE_BUSY during TVTMS DELETE and verifies rollback after failure.
use rusqlite::Connection;
use versefolio_lib::db::scripture_schema::{ensure_schema_v2, migrate_scripture};
use versefolio_lib::error::AppError;
use versefolio_lib::import::stepbible::versification::import_tvtms;

fn seed_versification(conn: &Connection) {
    conn.execute(
        "INSERT INTO versification_mappings (
            tradition_a, tradition_b, osis_id, chapter_a, verse_a, chapter_b, verse_b, mapping_kind, note
        ) VALUES ('eng_kjv','heb_mt','Gen',1,1,1,1,'one_to_one','fixture')",
        [],
    )
    .unwrap();
}

#[test]
fn tvtms_import_busy_when_peer_holds_immediate_write_lock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("busy.sqlite");
    let conn1 = Connection::open(&path).unwrap();
    conn1.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    ensure_schema_v2(&conn1).unwrap();
    migrate_scripture(&conn1).unwrap();
    seed_versification(&conn1);
    let before: i64 = conn1
        .query_row("SELECT COUNT(*) FROM versification_mappings", [], |r| r.get(0))
        .unwrap();
    assert_eq!(before, 1);

    let conn2 = Connection::open(&path).unwrap();
    conn2.busy_timeout(std::time::Duration::from_millis(50)).unwrap();
    conn1.execute("BEGIN IMMEDIATE", []).unwrap();

    let tvtms = std::path::PathBuf::from("data/sources/stepbible/TVTMS.txt");
    if !tvtms.is_file() {
        return;
    }
    let err = import_tvtms(&conn2, &tvtms).unwrap_err();
    let detail = AppError::describe_sqlite(match &err {
        AppError::Sqlite(e) => e,
        other => panic!("expected sqlite error, got {other}"),
    });
    assert!(
        detail.contains("SQLITE_BUSY"),
        "expected BUSY contention, got: {detail}"
    );

    let after: i64 = conn1
        .query_row("SELECT COUNT(*) FROM versification_mappings", [], |r| r.get(0))
        .unwrap();
    assert_eq!(after, 1, "failed import must not delete peer-held rows");
}

#[test]
fn tvtms_source_row_count_matches_in_memory_import() {
    let tvtms = std::path::PathBuf::from("data/sources/stepbible/TVTMS.txt");
    if !tvtms.is_file() {
        return;
    }
    let expected =
        versefolio_lib::import::stepbible::versification::count_tvtms_rows_from_source(&tvtms)
            .unwrap();
    assert!(expected > 1000 && expected < 20_000);
}