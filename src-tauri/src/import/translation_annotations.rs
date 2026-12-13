use crate::db::translation_annotations::import_jsonl;
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::Path;

pub const LSG_STRONG_EDITION: &str = "LSG1910";

/// User-initiated import of word-level Strong spans (JSONL from corpus extract or custom).
/// Does not modify clean `verses.display_text`.
pub fn import_lsg_strong_jsonl(conn: &Connection, path: &Path) -> AppResult<u64> {
    if !path.is_file() {
        return Err(AppError::msg(format!("Missing annotation file {}", path.display())));
    }
    import_jsonl(conn, LSG_STRONG_EDITION, path)
}