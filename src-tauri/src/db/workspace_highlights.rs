use crate::error::{AppError, AppResult};
use crate::models::VerseHighlight;
use chrono::Utc;
use rusqlite::{params, Connection};

pub const HIGHLIGHT_COLORS: [&str; 5] = [
    "gold",
    "blue",
    "sage",
    "rose",
    "lavender",
];

pub fn normalize_color(c: &str) -> AppResult<String> {
    let key = c.trim().to_lowercase();
    if HIGHLIGHT_COLORS.contains(&key.as_str()) {
        Ok(key)
    } else {
        Err(AppError::msg("Invalid highlight color"))
    }
}

pub fn upsert_highlights(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verses: &[u32],
    color: &str,
) -> AppResult<Vec<VerseHighlight>> {
    let color = normalize_color(color)?;
    let now = Utc::now().to_rfc3339();
    let tx = conn.unchecked_transaction()?;
    for v in verses {
        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM verse_highlights WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
                params![edition_id, osis_id, chapter, v],
                |r| r.get(0),
            )
            .ok();
        if let Some(id) = existing {
            tx.execute(
                "UPDATE verse_highlights SET color = ?1, updated_at = ?2 WHERE id = ?3",
                params![color, now, id],
            )?;
        } else {
            tx.execute(
                "INSERT INTO verse_highlights (id, edition_id, osis_id, chapter, verse, color, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                params![
                    crate::db::workspace::new_id("vh"),
                    edition_id,
                    osis_id,
                    chapter,
                    v,
                    color,
                    now
                ],
            )?;
        }
    }
    tx.commit()?;
    list_highlights_for_verses(conn, edition_id, osis_id, chapter, verses)
}

pub fn remove_highlights(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verses: &[u32],
) -> AppResult<u32> {
    let mut n = 0u32;
    for v in verses {
        n += conn.execute(
            "DELETE FROM verse_highlights WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
            params![edition_id, osis_id, chapter, v],
        )? as u32;
    }
    Ok(n)
}

pub fn set_highlight_color(
    conn: &Connection,
    highlight_id: &str,
    color: &str,
) -> AppResult<VerseHighlight> {
    let color = normalize_color(color)?;
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE verse_highlights SET color = ?1, updated_at = ?2 WHERE id = ?3",
        params![color, now, highlight_id],
    )?;
    get_highlight(conn, highlight_id)
}

fn get_highlight(conn: &Connection, id: &str) -> AppResult<VerseHighlight> {
    conn.query_row(
        "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
         FROM verse_highlights WHERE id = ?1",
        params![id],
        map_highlight_row,
    )
    .map_err(Into::into)
}

fn map_highlight_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<VerseHighlight> {
    Ok(VerseHighlight {
        id: row.get(0)?,
        edition_id: row.get(1)?,
        osis_id: row.get(2)?,
        chapter: row.get(3)?,
        verse: row.get(4)?,
        color: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

pub fn list_highlights(
    conn: &Connection,
    edition_id: Option<&str>,
    color: Option<&str>,
    limit: u32,
) -> AppResult<Vec<VerseHighlight>> {
    let lim = limit.max(1).min(500) as i64;
    match (edition_id, color) {
        (Some(ed), Some(c)) => {
            let mut stmt = conn.prepare(
                "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
                 FROM verse_highlights WHERE edition_id = ?1 AND color = ?2 ORDER BY updated_at DESC LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![ed, c, lim], map_highlight_row)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }
        (Some(ed), None) => {
            let mut stmt = conn.prepare(
                "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
                 FROM verse_highlights WHERE edition_id = ?1 ORDER BY updated_at DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![ed, lim], map_highlight_row)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }
        (None, Some(c)) => {
            let mut stmt = conn.prepare(
                "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
                 FROM verse_highlights WHERE color = ?1 ORDER BY updated_at DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![c, lim], map_highlight_row)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }
        (None, None) => {
            let mut stmt = conn.prepare(
                "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
                 FROM verse_highlights ORDER BY updated_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![lim], map_highlight_row)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }
    }
}

fn list_highlights_for_verses(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verses: &[u32],
) -> AppResult<Vec<VerseHighlight>> {
    let mut out = Vec::new();
    for v in verses {
        if let Ok(h) = conn.query_row(
            "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
             FROM verse_highlights WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
            params![edition_id, osis_id, chapter, v],
            map_highlight_row,
        ) {
            out.push(h);
        }
    }
    Ok(out)
}

pub fn highlights_for_chapter(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
) -> AppResult<Vec<VerseHighlight>> {
    let mut stmt = conn.prepare(
        "SELECT id, edition_id, osis_id, chapter, verse, color, created_at, updated_at
         FROM verse_highlights WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 ORDER BY verse",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id, chapter], map_highlight_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::workspace::migrate_workspace;
    use rusqlite::Connection;

    #[test]
    fn highlight_upsert_and_remove() {
        let conn = Connection::open_in_memory().unwrap();
        migrate_workspace(&conn).unwrap();
        let h = upsert_highlights(&conn, "BSB", "John", 3, &[16, 17], "gold").unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!(remove_highlights(&conn, "BSB", "John", 3, &[16]).unwrap(), 1);
        let left = highlights_for_chapter(&conn, "BSB", "John", 3).unwrap();
        assert_eq!(left.len(), 1);
    }
}