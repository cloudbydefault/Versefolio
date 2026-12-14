use crate::annotation_operation::AnnotationOperationProgress;
use crate::db::open_connection;
use crate::db::scripture::{is_demo_fixture, migrate_scripture, validate_full_corpus};
use crate::db::scripture_schema::{
    drop_translation_word_annotations_table, ensure_translation_word_annotations_table,
};
use crate::db::translation_annotations::require_annotation_corpus;
use crate::error::{AppError, AppResult};
use crate::import::lexical_extract::VerseLexicalRecord;
use crate::import::translation_align::align_spans_to_display;
use crate::models::{TranslationAnnotationCorpusCheck, TranslationAnnotationValidation};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct VerseKey {
    osis_id: String,
    chapter: u32,
    verse_label: String,
}

pub struct VerseDisplayCache {
    display: HashMap<VerseKey, String>,
}

impl VerseDisplayCache {
    pub fn load(conn: &Connection, edition_id: &str) -> AppResult<Self> {
        let mut stmt = conn.prepare(
            "SELECT osis_id, chapter, verse_label, display_text
             FROM verses WHERE edition_id = ?1",
        )?;
        let mut display = HashMap::new();
        let rows = stmt.query_map(params![edition_id], |row| {
            Ok((
                VerseKey {
                    osis_id: row.get(0)?,
                    chapter: row.get(1)?,
                    verse_label: row.get(2)?,
                },
                row.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (k, t) = row?;
            display.insert(k, t);
        }
        Ok(Self { display })
    }

    pub fn display_text(&self, osis: &str, chapter: u32, label: &str) -> Option<&str> {
        self.display
            .get(&VerseKey {
                osis_id: osis.to_string(),
                chapter,
                verse_label: label.to_string(),
            })
            .map(|s| s.as_str())
    }

    pub fn verse_exists(&self, osis: &str, chapter: u32, label: &str) -> bool {
        self.display.contains_key(&VerseKey {
            osis_id: osis.to_string(),
            chapter,
            verse_label: label.to_string(),
        })
    }
}

pub fn file_digest(path: &Path) -> AppResult<String> {
    let meta = fs::metadata(path).map_err(|e| AppError::msg(e.to_string()))?;
    let modified = meta
        .modified()
        .unwrap_or(SystemTime::UNIX_EPOCH)
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(format!("{}:{}:{}", path.display(), meta.len(), modified))
}

fn ensure_staging_schema(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS translation_word_annotations_staging (
            annotation_key TEXT PRIMARY KEY,
            edition_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            verse_label TEXT NOT NULL,
            word_index INTEGER NOT NULL,
            surface TEXT NOT NULL,
            strong_ids TEXT NOT NULL,
            source_ref TEXT NOT NULL DEFAULT ''
        );
        ",
    )?;
    Ok(())
}

pub fn clear_staging(conn: &Connection, edition_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM translation_word_annotations_staging WHERE edition_id = ?1",
        params![edition_id],
    )?;
    Ok(())
}

pub fn staging_row_count(conn: &Connection, edition_id: &str) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM translation_word_annotations_staging WHERE edition_id = ?1",
        params![edition_id],
        |r| r.get(0),
    )
    .map_err(AppError::from)
}

#[derive(Clone)]
pub struct JsonlScanStats {
    pub validation: TranslationAnnotationValidation,
    pub corpus_check: TranslationAnnotationCorpusCheck,
    pub staging_rows: u64,
    pub digest: String,
}

fn translation_table_has_other_editions(
    conn: &Connection,
    edition_id: &str,
) -> AppResult<bool> {
    let others: i64 = conn.query_row(
        "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id != ?1",
        params![edition_id],
        |r| r.get(0),
    )?;
    Ok(others > 0)
}

fn ensure_annotation_indexes(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_trans_ann_verse
            ON translation_word_annotations(edition_id, osis_id, chapter, verse_label);
         CREATE INDEX IF NOT EXISTS idx_trans_ann_edition
            ON translation_word_annotations(edition_id);",
    )?;
    Ok(())
}

fn activate_staging_by_table_swap(conn: &Connection, edition_id: &str) -> AppResult<u64> {
    let count = staging_row_count(conn, edition_id)? as u64;
    if translation_table_has_other_editions(conn, edition_id)? {
        return Err(AppError::msg("Use row replace fallback"));
    }
    conn.execute_batch(
        "DROP TABLE IF EXISTS translation_word_annotations_retired;
         ALTER TABLE translation_word_annotations RENAME TO translation_word_annotations_retired;
         ALTER TABLE translation_word_annotations_staging RENAME TO translation_word_annotations;
         DROP TABLE translation_word_annotations_retired;",
    )?;
    ensure_annotation_indexes(conn)?;
    ensure_staging_schema(conn)?;
    Ok(count)
}

pub fn scan_jsonl(
    scripture_path: &Path,
    edition_id: &str,
    path: &Path,
    operation_id: &str,
    kind: &str,
    write_staging: bool,
    cancel: Arc<AtomicBool>,
    mut emit: impl FnMut(AnnotationOperationProgress),
) -> AppResult<JsonlScanStats> {
    let conn = open_connection(scripture_path)?;
    migrate_scripture(&conn)?;
    let _ = conn.execute_batch("PRAGMA journal_mode=WAL;");
    require_annotation_corpus(&conn, edition_id)?;

    let mut stage_emit = |p: AnnotationOperationProgress| {
        let mut p = p;
        p.cancellable = write_staging || kind == "validate";
        emit(p);
    };

    stage_emit(AnnotationOperationProgress {
        operation_id: operation_id.to_string(),
        kind: kind.to_string(),
        stage: "Reading source".into(),
        processed: 0,
        total: None,
        matched: 0,
        unmatched: 0,
        ambiguous: 0,
        elapsed_ms: 0,
        cancellable: true,
        done: false,
        success: false,
        error: None,
        validation_digest: None,
    });

    if is_demo_fixture(&conn)? {
        return Err(AppError::msg("Demo fixture corpus active"));
    }
    validate_full_corpus(&conn)?;

    stage_emit(AnnotationOperationProgress {
        operation_id: operation_id.to_string(),
        kind: kind.to_string(),
        stage: "Loading corpus verse cache".into(),
        processed: 0,
        total: None,
        matched: 0,
        unmatched: 0,
        ambiguous: 0,
        elapsed_ms: 0,
        cancellable: true,
        done: false,
        success: false,
        error: None,
        validation_digest: None,
    });

    let cache = VerseDisplayCache::load(&conn, edition_id)?;
    let digest = file_digest(path)?;
    let mut lines_ok = 0u64;
    let mut lines_skipped_edition = 0u64;
    let mut annotated_words_jsonl = 0u64;
    let mut annotated_verses_jsonl = std::collections::HashSet::<String>::new();
    let mut format_errors: Vec<String> = Vec::new();
    const MAX_FORMAT_ERRORS: usize = 40;

    if write_staging {
        ensure_staging_schema(&conn)?;
        clear_staging(&conn, edition_id)?;
    }

    let f = fs::File::open(path).map_err(|e| AppError::msg(e.to_string()))?;
    let reader = BufReader::new(f);

    let mut matched_verses = 0u64;
    let mut unmatched_verses = 0u64;
    let mut source_records = 0u64;
    let mut matched_words = 0u64;
    let mut unmatched_words = 0u64;
    let mut ambiguous_words = 0u64;
    let mut errors: Vec<String> = Vec::new();
    const MAX_ERRORS: usize = 20;
    let mut line_no = 0u64;
    let mut staging_rows = 0u64;

    let tx = if write_staging {
        Some(conn.unchecked_transaction()?)
    } else {
        None
    };
    let mut insert_stmt = if let Some(ref tx) = tx {
        Some(
            tx.prepare(
                "INSERT OR REPLACE INTO translation_word_annotations_staging (
                annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
                surface, strong_ids, source_ref
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            )?,
        )
    } else {
        None
    };

    let started = std::time::Instant::now();
    let mut last_emit = started;

    for line in reader.lines() {
        line_no += 1;
        if line_no % 64 == 0 && cancel.load(Ordering::SeqCst) {
            drop(insert_stmt);
            if let Some(tx) = tx {
                let _ = tx.rollback();
            }
            if write_staging {
                clear_staging(&conn, edition_id)?;
            }
            return Err(AppError::msg("Cancelled"));
        }
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: VerseLexicalRecord = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                if format_errors.len() < MAX_FORMAT_ERRORS {
                    format_errors.push(format!("line {line_no}: {e}"));
                }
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
        let mut words_in_rec = 0u64;
        for span in &rec.spans {
            if !span.strong_id.is_empty() && !span.surface.is_empty() {
                words_in_rec += 1;
            }
        }
        if words_in_rec > 0 {
            annotated_words_jsonl += words_in_rec;
            annotated_verses_jsonl.insert(format!(
                "{}:{}:{}",
                rec.osis_id, rec.chapter, rec.verse_label
            ));
        }
        if !cache.verse_exists(&rec.osis_id, rec.chapter, &rec.verse_label) {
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
        source_records += rec
            .spans
            .iter()
            .filter(|s| !s.strong_id.is_empty() && !s.surface.is_empty())
            .count() as u64;
        let display = cache
            .display_text(&rec.osis_id, rec.chapter, &rec.verse_label)
            .unwrap_or("");
        let (aligned, st) = align_spans_to_display(display, &rec.spans);
        matched_words += st.matched;
        unmatched_words += st.unmatched;
        ambiguous_words += st.ambiguous;

        if let Some(stmt) = insert_stmt.as_mut() {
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
                staging_rows += 1;
            }
        }

        if last_emit.elapsed().as_millis() >= 200 {
            last_emit = std::time::Instant::now();
            stage_emit(AnnotationOperationProgress {
                operation_id: operation_id.to_string(),
                kind: kind.to_string(),
                stage: if write_staging {
                    "Matching word spans".into()
                } else {
                    "Checking corpus compatibility".into()
                },
                processed: line_no,
                total: None,
                matched: matched_words,
                unmatched: unmatched_words,
                ambiguous: ambiguous_words,
                elapsed_ms: started.elapsed().as_millis() as u64,
                cancellable: true,
                done: false,
                success: false,
                error: None,
                validation_digest: Some(digest.clone()),
            });
        }
    }

    drop(insert_stmt);
    if let Some(tx) = tx {
        tx.commit()?;
    }

    let corpus_check = TranslationAnnotationCorpusCheck {
        compatible: errors.is_empty() && unmatched_verses == 0 && matched_verses > 0,
        matched_verses,
        unmatched_verses,
        source_annotation_records: source_records,
        matched_words,
        unmatched_words,
        ambiguous_words,
        errors,
    };
    let format_valid = format_errors.is_empty() && annotated_words_jsonl > 0;
    let mut format = TranslationAnnotationValidation {
        path: path.display().to_string(),
        edition_id: edition_id.to_string(),
        lines_ok,
        lines_skipped_edition,
        annotated_word_count: annotated_words_jsonl,
        annotated_verse_count: annotated_verses_jsonl.len() as u64,
        errors: format_errors,
        valid: format_valid,
        corpus_check: Some(corpus_check.clone()),
    };
    if !corpus_check.compatible {
        format.valid = false;
        if write_staging {
            clear_staging(&conn, edition_id)?;
        }
    }

    Ok(JsonlScanStats {
        validation: format,
        corpus_check,
        staging_rows,
        digest,
    })
}

pub fn activate_staging_replacement(
    scripture_path: &Path,
    workspace_path: &Path,
    edition_id: &str,
    path: &Path,
    stats: &JsonlScanStats,
    operation_id: &str,
    cancel: Arc<AtomicBool>,
    mut emit: impl FnMut(AnnotationOperationProgress),
) -> AppResult<u64> {
    if cancel.load(Ordering::SeqCst) {
        return Err(AppError::msg("Cancelled"));
    }

    let conn = open_connection(scripture_path)?;
    migrate_scripture(&conn)?;
    ensure_staging_schema(&conn)?;

    let count = staging_row_count(&conn, edition_id)?;
    if count == 0 {
        return Err(AppError::msg(
            "No prepared annotations in staging. Run Validate first on this JSONL file.",
        ));
    }

    emit(AnnotationOperationProgress {
        operation_id: operation_id.to_string(),
        kind: "replace".into(),
        stage: "Preparing verified annotations".into(),
        processed: count as u64,
        total: Some(count as u64),
        matched: stats.corpus_check.matched_words,
        unmatched: stats.corpus_check.unmatched_words,
        ambiguous: stats.corpus_check.ambiguous_words,
        elapsed_ms: 0,
        cancellable: false,
        done: false,
        success: false,
        error: None,
        validation_digest: Some(stats.digest.clone()),
    });

    emit(AnnotationOperationProgress {
        operation_id: operation_id.to_string(),
        kind: "replace".into(),
        stage: "Writing annotations".into(),
        processed: 0,
        total: Some(count as u64),
        matched: stats.corpus_check.matched_words,
        unmatched: stats.corpus_check.unmatched_words,
        ambiguous: stats.corpus_check.ambiguous_words,
        elapsed_ms: 0,
        cancellable: false,
        done: false,
        success: false,
        error: None,
        validation_digest: file_digest(path).ok(),
    });

    let n = match activate_staging_by_table_swap(&conn, edition_id) {
        Ok(n) => n,
        Err(_) => {
            let tx = conn.unchecked_transaction()?;
            tx.execute(
                "DELETE FROM translation_word_annotations WHERE edition_id = ?1",
                params![edition_id],
            )?;
            tx.execute(
                "INSERT OR REPLACE INTO translation_word_annotations (
                annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
                surface, strong_ids, source_ref
            )
            SELECT annotation_key, edition_id, osis_id, chapter, verse_label, word_index,
                   surface, strong_ids, source_ref
            FROM translation_word_annotations_staging WHERE edition_id = ?1",
                params![edition_id],
            )?;
            tx.execute(
                "DELETE FROM translation_word_annotations_staging WHERE edition_id = ?1",
                params![edition_id],
            )?;
            tx.commit()?;
            count as u64
        }
    };

    let workspace = open_connection(workspace_path)?;
    crate::db::workspace::migrate_workspace(&workspace)?;
    let prov = serde_json::json!({
        "edition_id": edition_id,
        "path": path.display().to_string(),
        "imported_count": n,
        "imported_at": chrono::Utc::now().to_rfc3339(),
    });
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import:{edition_id}"),
        &prov.to_string(),
    )?;
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import_meta:{edition_id}"),
        &serde_json::json!({
            "source_annotation_records": stats.corpus_check.source_annotation_records,
            "reader_usable_words": n,
            "annotated_verse_count": stats.corpus_check.matched_verses,
            "imported_at": chrono::Utc::now().to_rfc3339(),
        })
        .to_string(),
    )?;

    emit(AnnotationOperationProgress {
        operation_id: operation_id.to_string(),
        kind: "replace".into(),
        stage: "Verifying results".into(),
        processed: n,
        total: Some(n),
        matched: stats.corpus_check.matched_words,
        unmatched: stats.corpus_check.unmatched_words,
        ambiguous: stats.corpus_check.ambiguous_words,
        elapsed_ms: 0,
        cancellable: false,
        done: false,
        success: false,
        error: None,
        validation_digest: file_digest(path).ok(),
    });

    Ok(n)
}

const DELETE_CHUNK: i64 = 25_000;

fn delete_annotations_chunked(
    conn: &Connection,
    edition_id: &str,
    operation_id: &str,
    emit: &mut impl FnMut(AnnotationOperationProgress),
) -> AppResult<u64> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id = ?1",
        params![edition_id],
        |r| r.get(0),
    )?;
    if total == 0 {
        clear_staging(conn, edition_id)?;
        return Ok(0);
    }
    let mut removed = 0u64;
    let started = std::time::Instant::now();
    loop {
        let n = conn.execute(
            "DELETE FROM translation_word_annotations WHERE rowid IN (
                SELECT rowid FROM translation_word_annotations WHERE edition_id = ?1 LIMIT ?2
             )",
            params![edition_id, DELETE_CHUNK],
        )? as u64;
        if n == 0 {
            break;
        }
        removed += n;
        emit(AnnotationOperationProgress {
            operation_id: operation_id.to_string(),
            kind: "remove".into(),
            stage: "Writing annotations".into(),
            processed: removed,
            total: Some(total as u64),
            matched: 0,
            unmatched: 0,
            ambiguous: 0,
            elapsed_ms: started.elapsed().as_millis() as u64,
            cancellable: false,
            done: false,
            success: false,
            error: None,
            validation_digest: None,
        });
    }
    clear_staging(conn, edition_id)?;
    Ok(removed)
}

pub fn remove_edition_job(
    scripture_path: &Path,
    workspace_path: &Path,
    edition_id: &str,
    operation_id: &str,
    mut emit: impl FnMut(AnnotationOperationProgress),
) -> AppResult<u64> {
    emit(AnnotationOperationProgress {
        operation_id: operation_id.to_string(),
        kind: "remove".into(),
        stage: "Writing annotations".into(),
        processed: 0,
        total: None,
        matched: 0,
        unmatched: 0,
        ambiguous: 0,
        elapsed_ms: 0,
        cancellable: false,
        done: false,
        success: false,
        error: None,
        validation_digest: None,
    });
    let conn = open_connection(scripture_path)?;
    migrate_scripture(&conn)?;
    let n = if translation_table_has_other_editions(&conn, edition_id)? {
        delete_annotations_chunked(&conn, edition_id, operation_id, &mut emit)?
    } else {
        let before: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id = ?1",
                params![edition_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        drop_translation_word_annotations_table(&conn)?;
        ensure_translation_word_annotations_table(&conn)?;
        ensure_staging_schema(&conn)?;
        before as u64
    };
    let workspace = open_connection(workspace_path)?;
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import:{edition_id}"),
        "",
    )?;
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import_meta:{edition_id}"),
        "",
    )?;
    Ok(n)
}

pub fn benchmark_scan_only(
    scripture_path: &Path,
    edition_id: &str,
    jsonl_path: &Path,
) -> AppResult<(u64, u64, u64)> {
    let op_id = String::from("bench");
    let cancel = Arc::new(AtomicBool::new(false));
    let stats = scan_jsonl(
        scripture_path,
        edition_id,
        jsonl_path,
        &op_id,
        "validate",
        true,
        cancel,
        |_| {},
    )?;
    Ok((
        stats.corpus_check.source_annotation_records,
        stats.corpus_check.matched_words,
        stats.corpus_check.unmatched_words,
    ))
}