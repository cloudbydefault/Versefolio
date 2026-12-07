use rusqlite::{params, Connection};
use crate::error::AppResult;

/// Rebuild `book_aliases` from imported `books` rows (English + French names and abbreviations).
pub fn rebuild_book_aliases(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM book_aliases", [])?;
    let mut stmt =
        conn.prepare("SELECT osis_id, name_en, name_fr FROM books ORDER BY order_index")?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    for row in rows {
        let (osis, en, fr) = row?;
        register_aliases(conn, &osis, &en, "en")?;
        register_aliases(conn, &osis, &fr, "fr")?;
    }
    Ok(())
}

fn register_aliases(conn: &Connection, osis: &str, name: &str, language: &str) -> AppResult<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    insert_alias(conn, &normalize_key(trimmed), osis, language)?;
    if let Some(suffix) = trimmed.strip_prefix(|c: char| c.is_ascii_digit()) {
        let num_part: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
        let rest = trimmed[num_part.len()..].trim();
        if !num_part.is_empty() && !rest.is_empty() {
            insert_alias(conn, &normalize_key(&format!("{num_part} {rest}")), osis, language)?;
            insert_alias(conn, &normalize_key(&format!("{num_part}{rest}")), osis, language)?;
        }
        let _ = suffix;
    }
    for abbrev in compact_abbrev(trimmed, osis, language) {
        insert_alias(conn, &abbrev, osis, language)?;
    }
    Ok(())
}

fn insert_alias(conn: &Connection, alias: &str, osis: &str, language: &str) -> AppResult<()> {
    if alias.is_empty() {
        return Ok(());
    }
    conn.execute(
        "INSERT OR IGNORE INTO book_aliases (alias, osis_id, language) VALUES (?1, ?2, ?3)",
        params![alias, osis, language],
    )?;
    Ok(())
}

fn normalize_key(s: &str) -> String {
    s.trim().to_lowercase()
}

fn compact_abbrev(name: &str, osis: &str, language: &str) -> Vec<String> {
    let key = normalize_key(name);
    let mut out = vec![key.clone()];
    if language == "en" {
        if let Some(stripped) = key.strip_prefix(|c: char| c.is_ascii_digit()) {
            let digits: String = key.chars().take_while(|c| c.is_ascii_digit()).collect();
            let rest = key[digits.len()..].trim();
            if digits.len() == 1 && !rest.is_empty() {
                out.push(format!("{digits}{rest}"));
                let short: String = rest.chars().take(3).collect();
                if short.len() >= 2 {
                    out.push(format!("{digits}{short}"));
                }
            }
        } else {
            let short: String = key.chars().take(3).collect();
            if short.len() >= 2 && short != key {
                out.push(short);
            }
        }
    }
    if language == "fr" {
        match osis {
            "John" => {
                out.push("jn".into());
                out.push("jean".into());
            }
            "1Kgs" => out.push("1 rois".into()),
            "2Kgs" => {
                out.push("2 rois".into());
                out.push("ii rois".into());
            }
            "1Sam" => out.push("1 samuel".into()),
            "2Sam" => out.push("2 samuel".into()),
            "Ps" => {
                out.push("psaume".into());
                out.push("psaumes".into());
                out.push("ps".into());
            }
            "Rev" => {
                out.push("apocalypse".into());
                out.push("apoc".into());
            }
            _ => {}
        }
    }
  if language == "en" {
        match osis {
            "John" => {
                out.push("jn".into());
                out.push("jhn".into());
            }
            "1Kgs" | "2Kgs" => {
                if osis == "1Kgs" {
                    out.push("1 kings".into());
                } else {
                    out.push("2 kings".into());
                }
            }
            "Gen" => out.push("gn".into()),
            "Ps" => {
                out.push("ps".into());
                out.push("psalm".into());
                out.push("psalms".into());
            }
            "Rev" => out.push("revelation".into()),
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}