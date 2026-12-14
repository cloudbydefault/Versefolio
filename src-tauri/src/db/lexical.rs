use crate::db::versification::map_verse_between_editions;
use crate::error::AppResult;
use crate::import::strong_ids::classify_strong_id;
use crate::models::{LexiconEntry, LexiconOccurrence, OlToken};
use crate::search::normalize::normalize_latin;
use rusqlite::{params, Connection};

pub fn lexicon_lookup(conn: &Connection, strong: &str) -> AppResult<Option<LexiconEntry>> {
    let mut stmt = conn.prepare(
        "SELECT strong_extended, strong_classical, language, lemma, transliteration, pos,
                gloss_brief, definition, source_dataset
         FROM lexicon_senses WHERE strong_extended = ?1 OR strong_classical = ?1 LIMIT 1",
    )?;
    let mut candidates: Vec<String> = Vec::new();
    if let Some(c) = classify_strong_id(strong) {
        if !c.extended.is_empty() {
            candidates.push(c.extended);
        }
        if !c.classical.is_empty() {
            candidates.push(c.classical);
        }
    }
    let trimmed = strong.trim();
    let upper = trimmed.to_uppercase();
    for key in [trimmed, upper.as_str()] {
        if !key.is_empty() && !candidates.iter().any(|c| c == key) {
            candidates.push(key.to_string());
        }
    }
    for key in candidates {
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            return Ok(Some(map_lexicon(row)?));
        }
    }
    Ok(None)
}

pub fn lexicon_search(
    conn: &Connection,
    query: &str,
    language: Option<&str>,
    limit: u32,
) -> AppResult<Vec<LexiconEntry>> {
    let norm = normalize_latin(query);
    let like = format!("%{norm}%");
    if let Some(lang) = language {
        let mut stmt = conn.prepare(
            "SELECT strong_extended, strong_classical, language, lemma, transliteration, pos,
                    gloss_brief, definition, source_dataset
             FROM lexicon_senses
             WHERE language = ?1 AND (search_key LIKE ?2 OR strong_classical LIKE ?2 OR strong_extended LIKE ?2)
             ORDER BY LENGTH(lemma) LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![lang, like, limit], map_lexicon)?;
        return Ok(rows.collect::<Result<Vec<_>, _>>()?);
    }
    let mut stmt = conn.prepare(
        "SELECT strong_extended, strong_classical, language, lemma, transliteration, pos,
                gloss_brief, definition, source_dataset
         FROM lexicon_senses
         WHERE search_key LIKE ?1 OR strong_classical LIKE ?1 OR strong_extended LIKE ?1
         ORDER BY LENGTH(lemma) LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![like, limit], map_lexicon)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn lexicon_occurrences(
    conn: &Connection,
    strong_extended: &str,
) -> AppResult<Vec<LexiconOccurrence>> {
    let classified = classify_strong_id(strong_extended);
    let canonical = classified
        .as_ref()
        .map(|c| c.extended.clone())
        .unwrap_or_else(|| strong_extended.trim().to_uppercase());
    let with_suffix = classified.is_some_and(|c| !c.suffix.is_empty());
    if with_suffix {
        let mut stmt = conn.prepare(
            "SELECT edition_id, word_count, verse_count FROM lexicon_occurrences
             WHERE strong_extended = ?1 OR strong_extended LIKE ?2",
        )?;
        let pattern = format!("{canonical}%");
        let rows = stmt.query_map(params![canonical, pattern], map_occurrence)?;
        return Ok(rows.collect::<Result<Vec<_>, _>>()?);
    }
    let mut stmt = conn.prepare(
        "SELECT edition_id, word_count, verse_count FROM lexicon_occurrences
         WHERE strong_extended = ?1",
    )?;
    let rows = stmt.query_map(params![canonical], map_occurrence)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn map_occurrence(r: &rusqlite::Row<'_>) -> rusqlite::Result<LexiconOccurrence> {
    Ok(LexiconOccurrence {
        edition_id: r.get(0)?,
        word_count: r.get(1)?,
        verse_count: r.get(2)?,
    })
}

/// Load OL tokens aligned to a translation chapter via TVTMS mappings when traditions differ.
pub fn get_ol_chapter_for_translation(
    conn: &Connection,
    ol_edition_id: &str,
    translation_edition_id: &str,
    osis_id: &str,
    chapter: u32,
) -> AppResult<Vec<OlToken>> {
    let labels: Vec<u32> = conn
        .prepare(
            "SELECT verse FROM verses WHERE edition_id=?1 AND osis_id=?2 AND chapter=?3 ORDER BY verse",
        )?
        .query_map(params![translation_edition_id, osis_id, chapter], |r| r.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for v in labels {
        let mapped =
            map_verse_between_editions(conn, translation_edition_id, ol_edition_id, osis_id, chapter, v)?;
        let mut tokens = get_ol_verse(conn, ol_edition_id, osis_id, mapped.chapter, mapped.verse)?;
        for t in &mut tokens {
            t.verse = v;
            t.chapter = chapter;
        }
        out.extend(tokens);
    }
    Ok(out)
}

pub fn get_ol_chapter(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
) -> AppResult<Vec<OlToken>> {
    let mut stmt = conn.prepare(
        "SELECT token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology, language,
                alignment_status, alignment_source_key
         FROM ol_tokens
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3
         ORDER BY verse, verse_label, position",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id, chapter], map_token)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn get_ol_verse(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<Vec<OlToken>> {
    let mut stmt = conn.prepare(
        "SELECT token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology, language,
                alignment_status, alignment_source_key
         FROM ol_tokens
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4
         ORDER BY verse_label, position",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id, chapter, verse], map_token)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn search_strong_occurrences(
    conn: &Connection,
    strong: &str,
    edition_id: Option<&str>,
    offset: u32,
    limit: u32,
) -> AppResult<Vec<OlToken>> {
    let classified = classify_strong_id(strong);
    let (classical, extended) = classified
        .as_ref()
        .map(|c| (c.classical.clone(), c.extended.clone()))
        .unwrap_or_else(|| {
            let key = strong.trim().to_uppercase();
            (key.clone(), key)
        });
    let with_suffix = classified.is_some_and(|c| !c.suffix.is_empty());
    let (sql, ed) = if with_suffix {
        if let Some(e) = edition_id {
            (
                "SELECT token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                        transliteration, gloss_en, strong_classical, strong_extended, morphology, language,
                        alignment_status, alignment_source_key
                 FROM ol_tokens
                 WHERE edition_id = ?1 AND (
                    strong_extended = ?2 OR strong_classical = ?3 OR strong_extended LIKE ?4)
                 ORDER BY osis_id, chapter, verse, position LIMIT ?5 OFFSET ?6",
                Some(e),
            )
        } else {
            (
                "SELECT token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                        transliteration, gloss_en, strong_classical, strong_extended, morphology, language,
                        alignment_status, alignment_source_key
                 FROM ol_tokens
                 WHERE strong_extended = ?1 OR strong_classical = ?2 OR strong_extended LIKE ?3
                 ORDER BY edition_id, osis_id, chapter, verse, position LIMIT ?4 OFFSET ?5",
                None,
            )
        }
    } else if let Some(e) = edition_id {
        (
            "SELECT token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                    transliteration, gloss_en, strong_classical, strong_extended, morphology, language,
                    alignment_status, alignment_source_key
             FROM ol_tokens
             WHERE edition_id = ?1 AND (strong_extended = ?2 OR strong_classical = ?3)
             ORDER BY osis_id, chapter, verse, position LIMIT ?4 OFFSET ?5",
            Some(e),
        )
    } else {
        (
            "SELECT token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                    transliteration, gloss_en, strong_classical, strong_extended, morphology, language,
                    alignment_status, alignment_source_key
             FROM ol_tokens
             WHERE strong_extended = ?1 OR strong_classical = ?2
             ORDER BY edition_id, osis_id, chapter, verse, position LIMIT ?3 OFFSET ?4",
            None,
        )
    };
    let like_suffix = format!("{extended}%");
    let mut stmt = conn.prepare(sql)?;
    let rows = match (ed, with_suffix) {
        (Some(e), true) => stmt.query_map(
            params![e, extended, classical, like_suffix, limit, offset],
            map_token,
        )?,
        (Some(e), false) => stmt.query_map(
            params![e, extended, classical, limit, offset],
            map_token,
        )?,
        (None, true) => stmt.query_map(
            params![extended, classical, like_suffix, limit, offset],
            map_token,
        )?,
        (None, false) => stmt.query_map(params![extended, classical, limit, offset], map_token)?,
    };
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn map_lexicon(row: &rusqlite::Row<'_>) -> rusqlite::Result<LexiconEntry> {
    Ok(LexiconEntry {
        strong_extended: row.get(0)?,
        strong_classical: row.get(1)?,
        language: row.get(2)?,
        lemma: row.get(3)?,
        transliteration: row.get(4)?,
        pos: row.get(5)?,
        gloss_brief: row.get(6)?,
        definition: row.get(7)?,
        source_dataset: row.get(8)?,
    })
}

pub fn morphology_expansion(
    conn: &Connection,
    code: &str,
    language: &str,
) -> AppResult<Option<String>> {
    let c = code.trim();
    if c.is_empty() {
        return Ok(None);
    }
    let mut stmt = conn.prepare(
        "SELECT expansion FROM morphology_expansions WHERE code = ?1 AND language = ?2 LIMIT 1",
    )?;
    let mut rows = stmt.query(params![c, language])?;
    if let Some(row) = rows.next()? {
        return Ok(Some(row.get(0)?));
    }
    Ok(None)
}

fn map_token(row: &rusqlite::Row<'_>) -> rusqlite::Result<OlToken> {
    Ok(OlToken {
        token_key: row.get(0)?,
        edition_id: row.get(1)?,
        osis_id: row.get(2)?,
        chapter: row.get(3)?,
        verse: row.get(4)?,
        verse_label: row.get::<_, String>(5).unwrap_or_default(),
        position: row.get(6)?,
        surface_text: row.get(7)?,
        transliteration: row.get(8)?,
        gloss_en: row.get(9)?,
        strong_classical: row.get(10)?,
        strong_extended: row.get(11)?,
        morphology: row.get(12)?,
        language: row.get(13)?,
        alignment_status: row.get::<_, String>(14).unwrap_or_default(),
        alignment_source_key: row.get::<_, String>(15).unwrap_or_default(),
    })
}