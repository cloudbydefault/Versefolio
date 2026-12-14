pub mod lexical;
pub mod scripture;
pub mod scripture_schema;
pub mod translation_annotations;
pub mod translation_annotations_job;
pub mod versification;
pub mod workspace;
pub mod workspace_backup;
pub mod workspace_hierarchy;
pub mod workspace_items_ext;
pub mod workspace_passage;
pub mod workspace_notes;
pub mod workspace_search;
pub mod workspace_highlights;
pub mod workspace_knowledge;
pub mod workspace_ref_label;
pub mod workspace_links;
pub mod workspace_export;

use rusqlite::{backup::Backup, Connection, OpenFlags};
use std::path::Path;
use std::time::Duration;

/// Read-only open for bundled corpus paths — avoids creating WAL/SHM files inside the repo (Tauri dev watcher).
pub fn open_readonly_connection(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA query_only = ON;")?;
    Ok(conn)
}

pub fn open_connection(path: &Path) -> rusqlite::Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            rusqlite::Error::ToSqlConversionFailure(Box::new(e))
        })?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON; PRAGMA journal_mode=WAL; PRAGMA busy_timeout=30000;",
    )?;
    Ok(conn)
}

pub fn sqlite_file_backup(src: &Path, dst: &Path) -> rusqlite::Result<()> {
    let src_conn = open_connection(src)?;
    let mut dst_conn = open_connection(dst)?;
    let backup = Backup::new(&src_conn, &mut dst_conn)?;
    backup.run_to_completion(500, Duration::from_millis(10), None)?;
    Ok(())
}

/// Remove WAL/SHM/journal files for a main `.sqlite` path so a replaced DB file is not merged with stale journals.
pub fn remove_sqlite_sidecars(main: &Path) {
    let path = main.to_string_lossy();
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = format!("{path}{suffix}");
        let _ = std::fs::remove_file(sidecar);
    }
}