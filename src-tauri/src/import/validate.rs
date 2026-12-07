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

    let residual: i64 = conn.query_row(
        "SELECT COUNT(*) FROM verses WHERE display_text LIKE '%\\w %' OR display_text LIKE '%|strong=%'",
        [],
        |r| r.get(0),
    )?;
    if residual > 0 {
        notes.push(format!("{residual} verses still contain residual USFM/Strong markers in display_text"));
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

    Ok(notes)
}