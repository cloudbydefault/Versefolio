use rusqlite::Connection;
use std::fs;
use versefolio_lib::db::{open_bundled_connection, open_connection};

#[test]
fn bundled_database_is_readable_without_writes_or_sidecars() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("corpus #100%?.sqlite");
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE sample AS SELECT 'fixture' AS value")
        .unwrap();
    let before = fs::read(&path).unwrap();
    let conn = open_bundled_connection(&path).unwrap();
    let value: String = conn.query_row("SELECT value FROM sample", [], |row| row.get(0)).unwrap();
    assert_eq!(value, "fixture");
    assert!(conn.execute("DELETE FROM sample", []).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    drop(conn);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn bundled_database_rejects_wal_even_after_checkpoint_and_close() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("corpus.sqlite");
    open_connection(&path)
        .unwrap()
        .execute_batch("CREATE TABLE sample AS SELECT 1")
        .unwrap();
    assert!(open_bundled_connection(&path).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn bundled_database_rejects_pending_recovery_without_touching_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reference.sqlite");
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE sample AS SELECT 1")
        .unwrap();
    let journal = dir.path().join("reference.sqlite-journal");
    fs::write(&journal, b"fixture").unwrap();
    assert!(open_bundled_connection(&path).is_err());
    assert_eq!(fs::read(journal).unwrap(), b"fixture");
}
