use crate::error::AppResult;
use rusqlite::{params, Connection};

#[allow(clippy::too_many_arguments)]
pub fn record_source_dataset(
    conn: &Connection,
    id: &str,
    upstream_url: &str,
    pinned_ref: &str,
    sha256: Option<&str>,
    license: &str,
    attribution: &str,
    imported_files: Option<&str>,
    normalization_notes: Option<&str>,
    source_row_count: Option<i64>,
    imported_row_count: Option<i64>,
    limitations: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO source_datasets (
            id, upstream_url, pinned_ref, acquired_at, sha256, license, attribution,
            imported_files, normalization_notes, source_row_count, imported_row_count, limitations
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            id,
            upstream_url,
            pinned_ref,
            chrono::Utc::now().to_rfc3339(),
            sha256,
            license,
            attribution,
            imported_files,
            normalization_notes,
            source_row_count,
            imported_row_count,
            limitations
        ],
    )?;
    Ok(())
}