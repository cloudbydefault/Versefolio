//! Reference bundle identity for upgrade detection.

pub const REFERENCE_CONTENT_FINGERPRINT: &str = "0.4.0-beta.1-tipnr-gui-acceptance-1";

pub fn write_reference_fingerprint(conn: &rusqlite::Connection) -> crate::error::AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('reference_content_fingerprint', ?1)",
        [REFERENCE_CONTENT_FINGERPRINT],
    )?;
    Ok(())
}

pub fn read_reference_fingerprint(conn: &rusqlite::Connection) -> Option<String> {
    conn.query_row(
        "SELECT value FROM schema_meta WHERE key = 'reference_content_fingerprint'",
        [],
        |r| r.get(0),
    )
    .ok()
}