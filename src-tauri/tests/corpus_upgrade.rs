use versefolio_lib::db::sqlite_file_backup;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::workspace::{create_space, migrate_workspace};
use tempfile::tempdir;

#[test]
fn workspace_sqlite_backup_preserves_spaces() {
    let dir = tempdir().unwrap();
    let ws = dir.path().join("workspace.sqlite");
    let backup = dir.path().join("workspace.sqlite.bak");
    let conn = open_connection(&ws).unwrap();
    migrate_workspace(&conn).unwrap();
    create_space(&conn, "Truth", None).unwrap();
    sqlite_file_backup(&ws, &backup).unwrap();
    let conn2 = open_connection(&backup).unwrap();
    let n: i64 = conn2
        .query_row("SELECT COUNT(*) FROM spaces WHERE name='Truth'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
}