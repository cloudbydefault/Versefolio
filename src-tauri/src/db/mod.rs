pub mod lexical;
pub mod scripture;
pub mod scripture_schema;
pub mod translation_annotations;
pub mod translation_annotations_job;
pub mod versification;
pub mod workspace;

use rusqlite::{backup::Backup, Connection};
use std::path::Path;
use std::time::Duration;

pub fn open_connection(path: &Path) -> rusqlite::Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            rusqlite::Error::ToSqlConversionFailure(Box::new(e))
        })?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode=WAL;")?;
    Ok(conn)
}

pub fn sqlite_file_backup(src: &Path, dst: &Path) -> rusqlite::Result<()> {
    let src_conn = open_connection(src)?;
    let mut dst_conn = open_connection(dst)?;
    let backup = Backup::new(&src_conn, &mut dst_conn)?;
    backup.run_to_completion(500, Duration::from_millis(10), None)?;
    Ok(())
}