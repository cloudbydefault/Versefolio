use crate::error::{AppError, AppResult};
use crate::import::lexical_extract::VerseLexicalRecord;
use crate::models::{
    TranslationAnnotationEditionStatus, TranslationAnnotationValidation, TranslationWordAnnotation,
};
use rusqlite::{params, Connection};
use std::io::{BufRead, BufReader};
use std::path::Path;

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

pub fn clear_edition(conn: &Connection, edition_id: &str) -> AppResult<u64> {
    let n = conn.execute(
        "DELETE FROM translation_word_annotations WHERE edition_id = ?1",
        params![edition_id],
    )?;
    Ok(n as u64)
}

pub fn edition_status(conn: &Connection, edition_id: &str) -> AppResult<TranslationAnnotationEditionStatus> {
    let annotation_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id = ?1",
        params![edition_id],
        |r| r.get(0),
    )?;
    let verse_count: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT osis_id || ':' || chapter || ':' || verse_label)
         FROM translation_word_annotations WHERE edition_id = ?1",
        params![edition_id],
        |r| r.get(0),
    )?;
    let source_ref: Option<String> = conn
        .query_row(
            "SELECT source_ref FROM translation_word_annotations
             WHERE edition_id = ?1 ORDER BY rowid DESC LIMIT 1",
            params![edition_id],
            |r| r.get(0),
        )
        .ok();
    Ok(TranslationAnnotationEditionStatus {
        edition_id: edition_id.to_string(),
        annotation_count: annotation_count as u64,
        annotated_verse_count: verse_count as u64,
        source_ref,
    })
}

pub fn validate_jsonl(
    path: &Path,
    edition_id: &str,
) -> AppResult<TranslationAnnotationValidation> {
    const MAX_ERRORS: usize = 40;
    let f = std::fs::File::open(path)
        .map_err(|e| AppError::msg(format!("open {}: {e}", path.display())))?;
    let reader = BufReader::new(f);
    let mut lines_ok = 0u64;
    let mut lines_skipped_edition = 0u64;
    let mut annotated_words = 0u64;
    let mut annotated_verses = std::collections::HashSet::<String>::new();
    let mut errors = Vec::new();
    let mut line_no = 0u64;
    for line in reader.lines() {
        line_no += 1;
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: VerseLexicalRecord = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                if errors.len() < MAX_ERRORS {
                    errors.push(format!("line {line_no}: {e}"));
                }
                continue;
            }
        };
        if rec.edition_id != edition_id {
            lines_skipped_edition += 1;
            continue;
        }
        lines_ok += 1;
        let mut words = 0u64;
        for span in &rec.spans {
            if !span.strong_id.is_empty() && !span.surface.is_empty() {
                words += 1;
            }
        }
        if words > 0 {
            annotated_words += words;
            annotated_verses.insert(format!(
                "{}:{}:{}",
                rec.osis_id, rec.chapter, rec.verse_label
            ));
        }
    }
    let valid = errors.is_empty() && annotated_words > 0;
    Ok(TranslationAnnotationValidation {
        path: path.display().to_string(),
        edition_id: edition_id.to_string(),
        lines_ok,
        lines_skipped_edition,
        annotated_word_count: annotated_words,
        annotated_verse_count: annotated_verses.len() as u64,
        errors,
        valid,
    })
}

pub fn import_jsonl(conn: &Connection, edition_id: &str, path: &Path) -> AppResult<u64> {
    let validation = validate_jsonl(path, edition_id)?;
    if !validation.valid {
        return Err(AppError::msg(if validation.errors.is_empty() {
            "JSONL contains no annotated words for this edition".into()
        } else {
            validation.errors.join("; ")
        }));
    }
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
                    rec.osis_id, rec.chapter, rec.verse_label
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