use crate::error::{AppError, AppResult};
use crate::models::TranslationWordAnnotation;
use rusqlite::{params, Connection};

pub fn edition_has_annotations(conn: &Connection, edition_id: &str) -> AppResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id = ?1 LIMIT 1",
        params![edition_id],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub fn list_chapter_annotations(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
) -> AppResult<Vec<TranslationWordAnnotation>> {
    let mut stmt = conn.prepare(
        "SELECT annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
                surface, strong_ids, source_ref
         FROM translation_word_annotations
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3
         ORDER BY verse_label, word_index",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id, chapter], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TranslationWordAnnotation> {
    Ok(TranslationWordAnnotation {
        annotation_key: row.get(0)?,
        edition_id: row.get(1)?,
        osis_id: row.get(2)?,
        chapter: row.get(3)?,
        verse_label: row.get(4)?,
        word_index: row.get(5)?,
        surface: row.get(6)?,
        strong_ids: row.get(7)?,
        source_ref: row.get(8)?,
    })
}

pub fn import_jsonl(conn: &Connection, edition_id: &str, path: &std::path::Path) -> AppResult<u64> {
    use crate::import::lexical_extract::VerseLexicalRecord;
    use std::io::{BufRead, BufReader};
    let f = std::fs::File::open(path)
        .map_err(|e| AppError::msg(format!("open {}: {e}", path.display())))?;
    let reader = BufReader::new(f);
    conn.execute(
        "DELETE FROM translation_word_annotations WHERE edition_id = ?1",
        params![edition_id],
    )?;
    let tx = conn.unchecked_transaction()?;
    let mut count = 0u64;
    {
    let mut stmt = tx.prepare(
        "INSERT OR REPLACE INTO translation_word_annotations (
            annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
            surface, strong_ids, source_ref
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
    )?;
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: VerseLexicalRecord = serde_json::from_str(&line)
            .map_err(|e| AppError::msg(format!("JSONL parse: {e}")))?;
        if rec.edition_id != edition_id {
            continue;
        }
        for (idx, span) in rec.spans.iter().enumerate() {
            if span.strong_id.is_empty() || span.surface.is_empty() {
                continue;
            }
            let key = format!(
                "{edition_id}:{}:{}:{}:{idx}",
                rec.osis_id,
                rec.chapter,
                rec.verse_label
            );
            stmt.execute(params![
                key,
                edition_id,
                rec.osis_id,
                rec.chapter,
                rec.verse_label,
                idx as i64,
                span.surface,
                span.strong_id,
                format!("jsonl:{}", path.display())
            ])?;
            count += 1;
        }
    }
    }
    tx.commit()?;
    Ok(count)
}