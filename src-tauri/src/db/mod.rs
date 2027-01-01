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
pub mod workspace_prayer;
pub mod workspace_prayer_themes;

use crate::error::{AppError, AppResult};
use rusqlite::{backup::Backup, Connection, OpenFlags};
use std::io::Read;
use std::path::Path;
use std::time::Duration;

/// Read-only open for live app-data databases. SQLite can still use WAL sidecars.
pub fn open_readonly_connection(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA query_only = ON;")?;
    Ok(conn)
}

/// Open a standalone, checkpointed resource without ever creating SQLite sidecars.
/// `immutable=1` skips locking/recovery, so reject resources that might need either.
pub fn open_bundled_connection(path: &Path) -> AppResult<Connection> {
    let path = path.canonicalize()?;
    let mut header = [0; 20];
    std::fs::File::open(&path)?.read_exact(&mut header)?;
    if &header[..16] != b"SQLite format 3\0" || header[18..20] != [1, 1] {
        return Err(AppError::msg(format!(
            "Bundled database must use rollback journal mode: {}",
            path.display()
        )));
    }
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        match std::fs::symlink_metadata(&sidecar) {
            Ok(_) => return Err(AppError::msg(format!("Unexpected bundled SQLite sidecar: {sidecar:?}"))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    let mut uri = tauri::Url::from_file_path(&path)
        .map_err(|_| AppError::msg(format!("Invalid bundled database path: {}", path.display())))?;
    uri.set_query(Some("mode=ro&immutable=1"));
    let conn = Connection::open_with_flags(
        uri.as_str(),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX,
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

/// Online backup API snapshot (includes committed WAL pages after checkpoint).
pub fn sqlite_file_backup(src: &Path, dst: &Path) -> rusqlite::Result<()> {
    let src_conn = open_connection(src)?;
    src_conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);")?;
    let mut dst_conn = open_connection(dst)?;
    let backup = Backup::new(&src_conn, &mut dst_conn)?;
    backup.run_to_completion(500, Duration::from_millis(10), None)?;
    Ok(())
}

pub fn verify_sqlite_integrity(path: &Path) -> AppResult<()> {
    let conn = Connection::open(path)?;
    let message: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if message != "ok" {
        return Err(AppError::msg(format!(
            "SQLite integrity_check failed for {}: {message}",
            path.display()
        )));
    }
    Ok(())
}

pub fn sqlite_file_backup_verified(src: &Path, dst: &Path) -> AppResult<()> {
    sqlite_file_backup(src, dst).map_err(AppError::from)?;
    verify_sqlite_integrity(dst)?;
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