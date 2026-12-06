use crate::error::{AppError, AppResult};
use crate::models::VerseRef;
use rusqlite::Connection;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ParsedReference {
    pub osis_id: String,
    pub chapter: u32,
    pub verse_start: u32,
    pub verse_end: u32,
}

pub fn load_alias_map(conn: &Connection) -> AppResult<HashMap<String, String>> {
    let mut map = HashMap::new();
    let mut stmt = conn.prepare("SELECT alias, osis_id FROM book_aliases")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (alias, osis) = row?;
        map.insert(normalize_alias(&alias), osis);
    }
    Ok(map)
}

fn normalize_alias(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Parses references like `John 3:16`, `Jn 3:16-17`, `Genèse 1:1`.
pub fn parse_reference(query: &str, aliases: &HashMap<String, String>) -> Option<ParsedReference> {
    let trimmed = query.trim();
    if trimmed.is_empty() || !trimmed.contains(':') {
        return None;
    }
    let colon = trimmed.rfind(':')?;
    let before = trimmed[..colon].trim();
    let verse_part = trimmed[colon + 1..].trim();
    let (book_part, chapter_str) = before.rsplit_once(' ')?;
    let chapter: u32 = chapter_str.parse().ok()?;
    let (v_start, v_end) = if let Some((a, b)) = verse_part.split_once('-') {
        (a.trim().parse().ok()?, b.trim().parse().ok()?)
    } else {
        let v: u32 = verse_part.parse().ok()?;
        (v, v)
    };
    let osis_id = aliases.get(&normalize_alias(book_part))?.clone();

    Some(ParsedReference {
        osis_id,
        chapter,
        verse_start: v_start,
        verse_end: v_end,
    })
}

pub fn refs_for_parsed(
    edition_id: &str,
    parsed: &ParsedReference,
) -> Vec<VerseRef> {
    (parsed.verse_start..=parsed.verse_end)
        .map(|verse| VerseRef {
            edition_id: edition_id.to_string(),
            osis_id: parsed.osis_id.clone(),
            chapter: parsed.chapter,
            verse,
        })
        .collect()
}

pub fn parse_or_error(query: &str, aliases: &HashMap<String, String>) -> AppResult<ParsedReference> {
    parse_reference(query, aliases).ok_or_else(|| {
        AppError::msg(format!("Could not parse reference: {query}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::scripture::migrate_scripture;
    use crate::db::scripture::seed_demo_corpus;
    use rusqlite::Connection;

    fn test_aliases() -> HashMap<String, String> {
        let conn = Connection::open_in_memory().unwrap();
        migrate_scripture(&conn).unwrap();
        seed_demo_corpus(&conn).unwrap();
        load_alias_map(&conn).unwrap()
    }

    #[test]
    fn parses_english_reference() {
        let aliases = test_aliases();
        let p = parse_reference("John 3:16", &aliases).unwrap();
        assert_eq!(p.osis_id, "John");
        assert_eq!(p.chapter, 3);
        assert_eq!(p.verse_start, 16);
    }

    #[test]
    fn parses_range() {
        let aliases = test_aliases();
        let p = parse_reference("Gen 1:1-3", &aliases).unwrap();
        assert_eq!(p.verse_end, 3);
    }
}