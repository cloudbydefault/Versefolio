use crate::db::scripture::verse_display;
use crate::error::{AppError, AppResult};
use crate::models::SpaceItemVerse;
use crate::models::VerseRef;
use crate::reference::parser::{parse_or_error, refs_for_parsed};
use rusqlite::{params, Connection};
use std::collections::HashMap;

pub fn split_citation_queries(text: &str) -> Vec<String> {
    text
        .split(|c| c == '\n' || c == ';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.replace(['–', '—', '−'], "-"))
        .collect()
}

fn edition_exists(scripture: &Connection, edition_id: &str) -> AppResult<()> {
    let ok: i64 = scripture.query_row(
        "SELECT COUNT(*) FROM editions WHERE id = ?1",
        [edition_id],
        |r| r.get(0),
    )?;
    if ok == 0 {
        return Err(AppError::msg(format!("Edition not installed: {edition_id}")));
    }
    Ok(())
}

fn verify_verse(scripture: &Connection, r: &VerseRef) -> AppResult<()> {
    let ok: i64 = scripture.query_row(
        "SELECT COUNT(*) FROM verses WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
        (&r.edition_id, &r.osis_id, r.chapter, r.verse),
        |row| row.get(0),
    )?;
    if ok == 0 {
        return Err(AppError::msg(format!(
            "Verse not in corpus: {} {}:{} ({})",
            r.osis_id, r.chapter, r.verse, r.edition_id
        )));
    }
    Ok(())
}

pub fn parse_citations_to_refs(
    scripture: &Connection,
    edition_id: &str,
    query: &str,
    aliases: &HashMap<String, String>,
) -> AppResult<Vec<VerseRef>> {
    edition_exists(scripture, edition_id)?;
    let parts = split_citation_queries(query);
    if parts.is_empty() {
        return Err(AppError::msg("Enter a scripture reference"));
    }
    let mut all = Vec::new();
    for part in parts {
        let parsed = parse_or_error(&part, aliases)?;
        let refs = refs_for_parsed(edition_id, &parsed);
        for r in &refs {
            verify_verse(scripture, r)?;
        }
        all.extend(refs);
    }
    Ok(all)
}

pub fn verify_verse_refs(scripture: &Connection, refs: &[VerseRef]) -> AppResult<()> {
    for r in refs {
        edition_exists(scripture, &r.edition_id)?;
        verify_verse(scripture, r)?;
    }
    Ok(())
}

fn book_name(scripture: &Connection, edition_id: &str, osis_id: &str) -> AppResult<String> {
    scripture
        .query_row(
            "SELECT CASE WHEN e.language = 'fr' THEN b.name_fr ELSE b.name_en END
             FROM books b JOIN editions e ON e.id = ?1 WHERE b.osis_id = ?2",
            params![edition_id, osis_id],
            |r| r.get(0),
        )
        .map_err(AppError::from)
}

pub fn compact_label_for_refs(scripture: &Connection, refs: &[VerseRef]) -> AppResult<String> {
    if refs.is_empty() {
        return Ok(String::new());
    }
    let mut verses: Vec<SpaceItemVerse> = Vec::with_capacity(refs.len());
    for r in refs {
        let name = book_name(scripture, &r.edition_id, &r.osis_id)?;
        verses.push(SpaceItemVerse {
            edition_id: r.edition_id.clone(),
            osis_id: r.osis_id.clone(),
            book_name: name,
            chapter: r.chapter,
            verse: r.verse,
            display_text: verse_display(scripture, &r.edition_id, &r.osis_id, r.chapter, r.verse)
                .unwrap_or_default(),
            text_unresolved: false,
        });
    }
    Ok(crate::db::workspace_ref_label::compact_passage_ref_label(&verses))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_multiple_passages() {
        let parts = split_citation_queries("John 3:16\nRomans 8:28-30");
        assert_eq!(parts.len(), 2);
    }
}