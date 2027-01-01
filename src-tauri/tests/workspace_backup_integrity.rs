use std::path::PathBuf;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::workspace::{backup_workspace_db, create_space, migrate_workspace, read_workspace_schema_version};
use versefolio_lib::db::{sqlite_file_backup_verified, verify_sqlite_integrity};

#[test]
fn verified_backup_passes_integrity_check() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("workspace.sqlite");
    let conn = open_connection(&path).unwrap();
    migrate_workspace(&conn).unwrap();
    create_space(&conn, "Backup test", None).unwrap();
    drop(conn);

    let backup = backup_workspace_db(&path).unwrap();
    verify_sqlite_integrity(&backup).unwrap();
}

#[test]
fn backup_preserves_schema_version() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("workspace.sqlite");
    let conn = open_connection(&path).unwrap();
    migrate_workspace(&conn).unwrap();
    let ver = read_workspace_schema_version(&conn);
    drop(conn);
    let backup = backup_workspace_db(&path).unwrap();
    let backup_conn = open_connection(&backup).unwrap();
    assert_eq!(read_workspace_schema_version(&backup_conn), ver);
}

#[test]
fn corrupt_backup_destination_fails_verified_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("workspace.sqlite");
    let conn = open_connection(&src).unwrap();
    migrate_workspace(&conn).unwrap();
    drop(conn);
    let dst = PathBuf::from("/dev/null/impossible/workspace.sqlite");
    assert!(sqlite_file_backup_verified(&src, &dst).is_err());
}