use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};

/// Post-import integrity checks beyond book-count sanity.
pub fn run_integrity_checks(conn: &Connection) -> AppResult<Vec<String>> {
    let mut notes = Vec::new();
    let dup: i64 = conn.query_row(
        "SELECT COUNT(*) FROM (
            SELECT edition_id, osis_id, chapter, verse_label, COUNT(*) c
            FROM verses GROUP BY edition_id, osis_id, chapter, verse_label HAVING c > 1
         )",
        [],
        |r| r.get(0),
    )?;
    if dup > 0 {
        return Err(AppError::msg(format!("Duplicate verse keys: {dup}")));
    }

    let residual = scan_residual_markup(conn)?;
    if residual > 0 {
        return Err(AppError::msg(format!(
            "{residual} verses contain residual USFM / annotation markup in display_text"
        )));
    }

    for (ed, osis, ch) in [
        ("BSB", "Gen", 1u32),
        ("BSB", "John", 3),
        ("LSG1910", "John", 3),
        ("LSG1910", "Ps", 23),
        ("LSG1910", "2Kgs", 6),
    ]
    .iter()
    .map(|(a, b, c)| (*a, *b, *c))
    {
        let n: i64 = conn.query_row(
            "SELECT COUNT(*) FROM verses WHERE edition_id=?1 AND osis_id=?2 AND chapter=?3",
            params![ed, osis, ch],
            |r| r.get(0),
        )?;
        if n == 0 {
            return Err(AppError::msg(format!("Missing spot-check chapter {ed} {osis} {ch}")));
        }
    }

    verify_spot_verses(conn)?;

    Ok(notes)
}

pub fn scan_residual_markup(conn: &Connection) -> AppResult<i64> {
    let mut stmt = conn.prepare("SELECT display_text FROM verses")?;
    let mut n = 0i64;
    for row in stmt.query_map([], |r| r.get::<_, String>(0))? {
        if display_text_has_residual(&row?) {
            n += 1;
        }
    }
    Ok(n)
}

pub fn display_text_has_residual(text: &str) -> bool {
    if text.contains('\\') || text.contains("|strong=") {
        return true;
    }
    let lower = text.to_ascii_lowercase();
    // Heuristic leaks from partial cross-ref stripping (edition-specific; fails build if reintroduced).
    lower.contains("o 3.16")
        || lower.contains("\\x")
        || text.contains("\\f")
        || text.contains("\\wj")
}

fn verify_spot_verses(conn: &Connection) -> AppResult<()> {
    let jhn316: String = conn.query_row(
        "SELECT display_text FROM verses
         WHERE edition_id='LSG1910' AND osis_id='John' AND chapter=3 AND verse=16",
        [],
        |r| r.get(0),
    )?;
    if jhn316.contains("Lu 19:10") || jhn316.contains("Ro 5:8") || jhn316.contains("o 3.16") {
        return Err(AppError::msg(format!(
            "LSG John 3:16 still contains cross-reference leakage: {jhn316}"
        )));
    }
  if !jhn316.contains("aimé") || !jhn316.contains("éternelle") {
        return Err(AppError::msg(format!(
            "LSG John 3:16 missing expected Scripture words: {jhn316}"
        )));
    }
    Ok(())
}

/// Fingerprints all imported USFM source files (sorted SHA-256 concatenation).
pub fn corpus_content_fingerprint(conn: &Connection) -> AppResult<String> {
    let mut stmt = conn.prepare(
        "SELECT sha256 FROM source_files WHERE classification='canonical' ORDER BY edition_id, file_name",
    )?;
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for row in stmt.query_map([], |r| r.get::<_, String>(0))? {
        h.update(row?.as_bytes());
        h.update(b"\n");
    }
    Ok(hex::encode(h.finalize()))
}