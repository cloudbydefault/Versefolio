use crate::db::open_connection;
use crate::db::scripture_schema::{
    ensure_schema_v2, rebuild_search_indexes, ImportStats, CORPUS_PARSER_VERSION,
};
use crate::error::{AppError, AppResult};
use crate::import::aliases::rebuild_book_aliases;
use crate::import::osis::{order_index, testament_for_osis, CANONICAL_ORDER};
use crate::import::lexical_extract::{extract_lexical_spans_from_usfm, write_lexical_jsonl, VerseLexicalRecord};
use crate::import::usfm_parse::parse_usfm_file;
use crate::search::normalize::search_key_from_display;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct BuildOptions {
    pub bsb_dir: PathBuf,
    pub lsg_dir: PathBuf,
    pub out_path: PathBuf,
    /// Optional path for LSG Strong markup JSONL (not bundled in release).
    pub lexical_out: Option<PathBuf>,
}

pub fn build_corpus(opts: &BuildOptions) -> AppResult<ImportStats> {
    if opts.out_path.exists() {
        std::fs::remove_file(&opts.out_path)?;
    }
    let conn = open_connection(&opts.out_path)?;
    ensure_schema_v2(&conn)?;
    conn.execute_batch("PRAGMA synchronous = OFF;")?;

    let mut stats = ImportStats::default();
    let mut books: HashMap<String, (String, String, String)> = HashMap::new();
    let mut lexical_records: Vec<VerseLexicalRecord> = Vec::new();

    import_edition(
        &conn,
        "BSB",
        &opts.bsb_dir,
        false,
        &mut stats,
        &mut books,
        &mut None,
    )?;
    import_edition(
        &conn,
        "LSG1910",
        &opts.lsg_dir,
        true,
        &mut stats,
        &mut books,
        &mut Some(&mut lexical_records),
    )?;
    if let Some(path) = &opts.lexical_out {
        write_lexical_jsonl(path, &lexical_records)?;
        stats.warnings.push(format!(
            "Wrote {} LSG lexical records to {} (not redistributed in app bundle)",
            lexical_records.len(),
            path.display()
        ));
    }

    upsert_books(&conn, &books)?;
    rebuild_book_aliases(&conn)?;
    rebuild_search_indexes(&conn)?;
    build_vocabulary(&conn)?;
    write_manifest(&conn, &opts, &stats)?;
    if crate::import::stepbible::stepbible_dir().join("TBESH.txt").is_file() {
        let report = crate::import::stepbible::import_stepbible(&conn)?;
        stats.warnings.push(format!(
            "STEPBible: {} HB lex, {} GR lex, {} HB tokens, {} GR tokens (Greek display: SBLGNT when sources present), {} morph codes, {} versification rows",
            report.lexicon_hebrew,
            report.lexicon_greek,
            report.tokens_hebrew,
            report.tokens_greek,
            report.morphology_codes,
            report.versification_rows
        ));
    }
    validate_corpus(&conn)?;
    for note in crate::import::validate::run_integrity_checks(&conn)? {
        stats.warnings.push(note);
    }
    conn.execute_batch("PRAGMA synchronous = NORMAL;")?;
    stats.out_path = opts.out_path.display().to_string();
    Ok(stats)
}

fn import_edition(
    conn: &Connection,
    edition_id: &str,
    dir: &Path,
    merge_fr_names: bool,
    stats: &mut ImportStats,
    books: &mut HashMap<String, (String, String, String)>,
    lexical_out: &mut Option<&mut Vec<VerseLexicalRecord>>,
) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES (?1, ?2, ?3, 'osis', ?4, ?5)",
        params![
            edition_id,
            if edition_id == "BSB" {
                "Berean Standard Bible"
            } else {
                "Louis Segond 1910"
            },
            if edition_id == "BSB" { "en" } else { "fr" },
            if edition_id == "BSB" {
                "Public domain; berean.bible/terms.htm"
            } else {
                "Public domain text; ebible.org fraLSG"
            },
            if edition_id == "BSB" {
                "https://berean.bible/downloads.htm"
            } else {
                "https://ebible.org/Scriptures/details.php?id=fraLSG"
            }
        ],
    )?;

    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "usfm"))
        .collect();
    entries.sort();

    for path in entries {
        let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let raw = std::fs::read(&path)?;
        let sha = hex::encode(Sha256::digest(&raw));
        let classification = classify_file(&path, edition_id);
        if classification == "supplementary" {
            stats.skipped_files.push(file_name.to_string());
            conn.execute(
                "INSERT INTO source_files (edition_id, file_name, sha256, classification, usfm_id, osis_id)
                 VALUES (?1, ?2, ?3, ?4, NULL, NULL)",
                params![edition_id, file_name, sha, classification],
            )?;
            continue;
        }

        let book = parse_usfm_file(&path)?;
        if !CANONICAL_ORDER.contains(&book.osis_id.as_str()) {
            stats.warnings.push(format!("Non-canonical osis {} in {file_name}", book.osis_id));
        }
        let entry = books
            .entry(book.osis_id.clone())
            .or_insert((book.name_en.clone(), book.name_fr.clone(), book.osis_id.clone()));
        if edition_id == "BSB" {
            entry.0 = book.name_en.clone();
        }
        if merge_fr_names {
            entry.1 = book.name_fr.clone();
        }

        upsert_book_row(conn, &book.osis_id, &entry.0, &entry.1)?;

        conn.execute(
            "INSERT INTO source_files (edition_id, file_name, sha256, classification, usfm_id, osis_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                edition_id,
                file_name,
                sha,
                classification,
                book.usfm_id,
                book.osis_id
            ],
        )?;

        let tx = conn.unchecked_transaction()?;
        for h in &book.headings {
            tx.execute(
                "INSERT INTO section_headings (edition_id, osis_id, chapter, before_verse, level, display_text)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    edition_id,
                    h.osis_id,
                    h.chapter,
                    h.before_verse,
                    h.level,
                    h.display_text
                ],
            )?;
        }
        for v in &book.verses {
            if let Some(buf) = lexical_out.as_mut() {
                let spans = extract_lexical_spans_from_usfm(&v.raw_usfm);
                if !spans.is_empty() {
                    buf.push(VerseLexicalRecord {
                        edition_id: edition_id.to_string(),
                        osis_id: v.osis_id.clone(),
                        chapter: v.chapter,
                        verse_label: v.verse_label.clone(),
                        spans,
                        raw_segment_len: v.raw_usfm.len(),
                    });
                }
            }
            let search_text = search_key_from_display(&v.display_text);
            let source_ref = format!("{} {}:{}:{}", edition_id, v.osis_id, v.chapter, v.verse_label);
            tx.execute(
                "INSERT INTO verses (edition_id, osis_id, chapter, verse, verse_label, source_ref, display_text, search_text)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    edition_id,
                    v.osis_id,
                    v.chapter,
                    v.verse,
                    v.verse_label,
                    source_ref,
                    v.display_text,
                    search_text
                ],
            )?;
            stats.verse_count += 1;
        }
        tx.commit()?;
        stats.book_files += 1;
    }

    stats.edition_verse_counts.insert(
        edition_id.to_string(),
        conn.query_row(
            "SELECT COUNT(*) FROM verses WHERE edition_id = ?1",
            params![edition_id],
            |r| r.get::<_, i64>(0),
        )? as u64,
    );
    Ok(())
}

fn classify_file(path: &Path, edition_id: &str) -> &'static str {
    let _ = edition_id;
    if path.extension().is_none_or(|e| e != "usfm") {
        return "supplementary";
    }
    "canonical"
}

fn upsert_book_row(conn: &Connection, osis: &str, name_en: &str, name_fr: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO books (osis_id, name_en, name_fr, testament, order_index)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            osis,
            name_en,
            name_fr,
            testament_for_osis(osis),
            order_index(osis)
        ],
    )?;
    Ok(())
}

fn upsert_books(conn: &Connection, books: &HashMap<String, (String, String, String)>) -> AppResult<()> {
    for osis in CANONICAL_ORDER {
        let (en, fr, _) = books.get(*osis).cloned().unwrap_or_else(|| {
            ((*osis).to_string(), (*osis).to_string(), (*osis).to_string())
        });
        upsert_book_row(conn, osis, &en, &fr)?;
    }
    Ok(())
}

fn build_vocabulary(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM search_vocabulary", [])?;
    conn.execute(
        "INSERT INTO search_vocabulary (edition_id, token, frequency)
         SELECT edition_id, token, COUNT(*) FROM (
            SELECT edition_id, value as token FROM verses_fts, json_each('[' || search_text || ']')
         ) -- fallback simple tokenization via search_text splits",
        [],
    ).ok();
    // populate from distinct word splits
    let mut stmt = conn.prepare("SELECT edition_id, search_text FROM verses")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut freq: HashMap<(String, String), u32> = HashMap::new();
    for row in rows {
        let (ed, text) = row?;
        for token in text.split_whitespace() {
            if token.len() < 2 {
                continue;
            }
            *freq.entry((ed.clone(), token.to_string())).or_insert(0) += 1;
        }
    }
    for ((ed, token), count) in freq {
        conn.execute(
            "INSERT OR REPLACE INTO search_vocabulary (edition_id, token, frequency) VALUES (?1, ?2, ?3)",
            params![ed, token, count],
        )?;
    }
    Ok(())
}

fn write_manifest(conn: &Connection, opts: &BuildOptions, stats: &ImportStats) -> AppResult<()> {
    let fingerprint = crate::import::validate::corpus_content_fingerprint(conn)?;
    conn.execute("DELETE FROM import_manifest", [])?;
    conn.execute(
        "INSERT INTO import_manifest (
            id, label, is_demo_fixture, fixture_sha256, imported_at,
            corpus_generation, parser_version, verse_count, book_file_count
         ) VALUES (1, ?1, 0, ?2, datetime('now'), 3, ?3, ?4, ?5)",
        params![
            "Versefolio full corpus BSB + LSG1910",
            fingerprint,
            CORPUS_PARSER_VERSION,
            stats.verse_count,
            stats.book_files
        ],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('built_from', ?1)",
        params![format!(
            "bsb={}; lsg={}",
            opts.bsb_dir.display(),
            opts.lsg_dir.display()
        )],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('source_zip_note', ?1)",
        params!["SHA-256 covers extracted USFM files only; original ZIP archives not hashed."],
    )?;
    Ok(())
}

fn validate_corpus(conn: &Connection) -> AppResult<()> {
    for (ed, expected_books) in [("BSB", 66usize), ("LSG1910", 66)] {
        let books: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT osis_id) FROM verses WHERE edition_id = ?1",
            params![ed],
            |r| r.get(0),
        )?;
        if books as usize != expected_books {
            return Err(AppError::msg(format!(
                "Validation failed: {ed} has {books} books, expected {expected_books}"
            )));
        }
    }
  // spot-check John 3:16 BSB
    let j3_16: Option<String> = conn
        .query_row(
            "SELECT display_text FROM verses WHERE edition_id='BSB' AND osis_id='John' AND chapter=3 AND verse_label='16'",
            [],
            |r| r.get(0),
        )
        .ok();
    let text = j3_16.ok_or_else(|| AppError::msg("Missing John 3:16 in BSB"))?;
    if !text.to_lowercase().contains("god") {
        return Err(AppError::msg("John 3:16 text sanity check failed"));
    }
    Ok(())
}