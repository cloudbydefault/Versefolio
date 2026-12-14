use crate::db::scripture::{is_demo_fixture, validate_full_corpus};
use crate::error::{AppError, AppResult};
use crate::import::lexical_extract::VerseLexicalRecord;
use crate::import::translation_align::align_spans_to_display;
use crate::models::{
    TranslationAnnotationCorpusCheck, TranslationAnnotationEditionStatus,
    TranslationAnnotationValidation, TranslationWordAnnotation,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct TranslationAnnotationRow {
    pub annotation_key: String,
    pub edition_id: String,
    pub osis_id: String,
    pub chapter: u32,
    pub verse_label: String,
    pub word_index: i64,
    pub surface: String,
    pub strong_ids: String,
    pub source_ref: String,
}

pub fn copy_translation_annotations(conn: &Connection) -> AppResult<Vec<TranslationAnnotationRow>> {
    let table_exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='translation_word_annotations'",
        [],
        |r| r.get(0),
    )?;
    if table_exists == 0 {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare(
        "SELECT annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
                surface, strong_ids, source_ref
         FROM translation_word_annotations",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(TranslationAnnotationRow {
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
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Drop annotation rows that no longer align with current `verses.display_text` (post-corpus text change).
pub fn prune_translation_annotations_against_corpus(
    conn: &Connection,
    edition_id: &str,
) -> AppResult<u64> {
    use crate::db::translation_annotations_job::VerseDisplayCache;
    use crate::import::translation_align::{segment_display_text, words_match, DisplaySegment};

    let cache = VerseDisplayCache::load(conn, edition_id)?;
    let mut stmt = conn.prepare(
        "SELECT annotation_key, osis_id, chapter, verse_label, word_index, surface
         FROM translation_word_annotations WHERE edition_id = ?1",
    )?;
    let rows = stmt
        .query_map(params![edition_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, u32>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut delete_keys = Vec::new();
    for (key, osis, chapter, label, word_index, surface) in rows {
        let Some(display) = cache.display_text(&osis, chapter, &label) else {
            delete_keys.push(key);
            continue;
        };
        let mut matched = false;
        for seg in segment_display_text(display) {
            if let DisplaySegment::Word {
                text,
                word_index: wi,
            } = seg
            {
                if wi == word_index as u32 && words_match(&text, &surface) {
                    matched = true;
                    break;
                }
            }
        }
        if !matched {
            delete_keys.push(key);
        }
    }

    if delete_keys.is_empty() {
        return Ok(0);
    }
    let tx = conn.unchecked_transaction()?;
    let mut removed = 0u64;
    for key in delete_keys {
        removed += tx.execute(
            "DELETE FROM translation_word_annotations WHERE annotation_key = ?1",
            params![key],
        )? as u64;
    }
    tx.commit()?;
    Ok(removed)
}

pub fn restore_translation_annotations(
    conn: &Connection,
    rows: &[TranslationAnnotationRow],
) -> AppResult<u64> {
    if rows.is_empty() {
        return Ok(0);
    }
    let tx = conn.unchecked_transaction()?;
    let mut n = 0u64;
    {
        let mut stmt = tx.prepare(
            "INSERT OR REPLACE INTO translation_word_annotations (
            annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
            surface, strong_ids, source_ref
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        )?;
        for row in rows {
            stmt.execute(params![
                row.annotation_key,
                row.edition_id,
                row.osis_id,
                row.chapter,
                row.verse_label,
                row.word_index,
                row.surface,
                row.strong_ids,
                row.source_ref
            ])?;
            n += 1;
        }
    }
    tx.commit()?;
    Ok(n)
}

pub fn require_annotation_corpus(conn: &Connection, edition_id: &str) -> AppResult<()> {
    if is_demo_fixture(conn)? {
        return Err(AppError::msg(
            "The active library is the demo fixture. Import annotated translation data only after the complete offline corpus is installed.",
        ));
    }
    validate_full_corpus(conn)?;
    let verses: i64 = conn.query_row(
        "SELECT COUNT(*) FROM verses WHERE edition_id = ?1",
        params![edition_id],
        |r| r.get(0),
    )?;
    if verses < 10_000 {
        return Err(AppError::msg(format!(
            "Edition {edition_id} is incomplete ({verses} verses); annotation import requires the full LSG 1910 corpus."
        )));
    }
    Ok(())
}

pub fn edition_has_annotations(conn: &Connection, edition_id: &str) -> AppResult<bool> {
    let hit: Option<i32> = conn
        .query_row(
            "SELECT 1 FROM translation_word_annotations WHERE edition_id = ?1 LIMIT 1",
            params![edition_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(hit.is_some())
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
        source_annotation_records: None,
        reader_usable_words: annotation_count as u64,
        source_ref,
    })
}

pub fn edition_status_with_import_meta(
    conn: &Connection,
    workspace: &Connection,
    edition_id: &str,
) -> AppResult<TranslationAnnotationEditionStatus> {
    let meta_key = format!("translation_import_meta:{edition_id}");
    if let Ok(Some(raw)) = crate::db::workspace::get_setting(workspace, &meta_key) {
        if raw.trim().is_empty() {
            return Ok(TranslationAnnotationEditionStatus {
                edition_id: edition_id.to_string(),
                annotation_count: 0,
                annotated_verse_count: 0,
                source_annotation_records: None,
                reader_usable_words: 0,
                source_ref: None,
            });
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(reader) = v.get("reader_usable_words").and_then(|x| x.as_u64()) {
                return Ok(TranslationAnnotationEditionStatus {
                    edition_id: edition_id.to_string(),
                    annotation_count: reader,
                    annotated_verse_count: v
                        .get("annotated_verse_count")
                        .and_then(|x| x.as_u64())
                        .unwrap_or(0),
                    source_annotation_records: v
                        .get("source_annotation_records")
                        .and_then(|x| x.as_u64()),
                    reader_usable_words: reader,
                    source_ref: None,
                });
            }
        }
    }
    edition_status(conn, edition_id)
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
        corpus_check: None,
    })
}

fn verse_label_exists(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse_label: &str,
) -> AppResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM verses
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3
           AND (verse_label = ?4 OR CAST(verse AS TEXT) = ?4)",
        params![edition_id, osis_id, chapter, verse_label],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

fn verse_display_text(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse_label: &str,
) -> AppResult<Option<String>> {
    conn.query_row(
        "SELECT display_text FROM verses
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3
           AND (verse_label = ?4 OR CAST(verse AS TEXT) = ?4)
         LIMIT 1",
        params![edition_id, osis_id, chapter, verse_label],
        |r| r.get(0),
    )
    .optional()
    .map_err(Into::into)
}

pub fn check_jsonl_against_corpus(
    conn: &Connection,
    path: &Path,
    edition_id: &str,
) -> AppResult<TranslationAnnotationCorpusCheck> {
    const MAX_ERRORS: usize = 20;
    if is_demo_fixture(conn)? {
        return Ok(TranslationAnnotationCorpusCheck {
            compatible: false,
            matched_verses: 0,
            unmatched_verses: 0,
            source_annotation_records: 0,
            matched_words: 0,
            unmatched_words: 0,
            ambiguous_words: 0,
            errors: vec![
                "Active library is the demo fixture — install the complete corpus before importing annotations."
                    .into(),
            ],
        });
    }
    let full = validate_full_corpus(conn);
    let mut errors = Vec::new();
    if let Err(e) = full {
        errors.push(e.to_string());
        return Ok(TranslationAnnotationCorpusCheck {
            compatible: false,
            matched_verses: 0,
            unmatched_verses: 0,
            source_annotation_records: 0,
            matched_words: 0,
            unmatched_words: 0,
            ambiguous_words: 0,
            errors,
        });
    }

    let f = std::fs::File::open(path)
        .map_err(|e| AppError::msg(format!("open {}: {e}", path.display())))?;
    let reader = BufReader::new(f);
    let mut matched_verses = 0u64;
    let mut unmatched_verses = 0u64;
    let mut source_annotation_records = 0u64;
    let mut matched_words = 0u64;
    let mut unmatched_words = 0u64;
    let mut ambiguous_words = 0u64;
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
            continue;
        }
        if !verse_label_exists(conn, edition_id, &rec.osis_id, rec.chapter, &rec.verse_label)? {
            unmatched_verses += 1;
            if errors.len() < MAX_ERRORS {
                errors.push(format!(
                    "line {line_no}: verse not in corpus: {} {}:{} {}",
                    edition_id, rec.osis_id, rec.chapter, rec.verse_label
                ));
            }
            continue;
        }
        matched_verses += 1;
        let display = verse_display_text(
            conn,
            edition_id,
            &rec.osis_id,
            rec.chapter,
            &rec.verse_label,
        )?;
        let display = display.unwrap_or_default();
        source_annotation_records += rec
            .spans
            .iter()
            .filter(|s| !s.strong_id.is_empty() && !s.surface.is_empty())
            .count() as u64;
        let (_, st) = align_spans_to_display(&display, &rec.spans);
        matched_words += st.matched;
        unmatched_words += st.unmatched;
        ambiguous_words += st.ambiguous;
    }
    let compatible = errors.is_empty() && unmatched_verses == 0 && matched_verses > 0;
    Ok(TranslationAnnotationCorpusCheck {
        compatible,
        matched_verses,
        unmatched_verses,
        source_annotation_records,
        matched_words,
        unmatched_words,
        ambiguous_words,
        errors,
    })
}

pub fn validate_jsonl_with_corpus(
    conn: &Connection,
    path: &Path,
    edition_id: &str,
) -> AppResult<TranslationAnnotationValidation> {
    let mut validation = validate_jsonl(path, edition_id)?;
    if validation.valid {
        validation.corpus_check = Some(check_jsonl_against_corpus(conn, path, edition_id)?);
        if let Some(ref check) = validation.corpus_check {
            if !check.compatible {
                validation.valid = false;
            }
        }
    }
    Ok(validation)
}

pub fn import_jsonl(conn: &Connection, edition_id: &str, path: &Path) -> AppResult<u64> {
    use crate::db::translation_annotations_job::VerseDisplayCache;
    require_annotation_corpus(conn, edition_id)?;
    let format = validate_jsonl(path, edition_id)?;
    if !format.valid {
        return Err(AppError::msg(if format.errors.is_empty() {
            "JSONL contains no annotated words for this edition".into()
        } else {
            format.errors.join("; ")
        }));
    }
    let cache = VerseDisplayCache::load(conn, edition_id)?;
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
            if !cache.verse_exists(&rec.osis_id, rec.chapter, &rec.verse_label) {
                continue;
            }
            let display = cache
                .display_text(&rec.osis_id, rec.chapter, &rec.verse_label)
                .unwrap_or("");
            let (aligned, _) = align_spans_to_display(display, &rec.spans);
            for a in aligned {
                let key = format!(
                    "{edition_id}:{}:{}:{}:{}",
                    rec.osis_id, rec.chapter, rec.verse_label, a.word_index
                );
                stmt.execute(params![
                    key,
                    edition_id,
                    rec.osis_id,
                    rec.chapter,
                    rec.verse_label,
                    a.word_index as i64,
                    a.surface,
                    a.strong_ids,
                    format!("jsonl:{}", path.display())
                ])?;
                count += 1;
            }
        }
    }
    tx.commit()?;
    Ok(count)
}