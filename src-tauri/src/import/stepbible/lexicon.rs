use crate::error::{AppError, AppResult};
use crate::import::strong_ids::classify_strong_id;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub struct LexiconImportStats {
    pub hebrew_entries: u64,
    pub greek_entries: u64,
}

fn is_data_row(line: &str, prefix: char) -> bool {
    let Some(first) = line.chars().next() else { return false };
    first == prefix && line.contains('\t') && line.len() > 4
}

pub fn import_tbesh(conn: &Connection, path: &Path) -> AppResult<u64> {
    import_lexicon_file(conn, path, 'H', "TBESH")
}

pub fn import_tbesg(conn: &Connection, path: &Path) -> AppResult<u64> {
    import_lexicon_file(conn, path, 'G', "TBESG")
}

fn import_lexicon_file(
    conn: &Connection,
    path: &Path,
    prefix: char,
    source: &str,
) -> AppResult<u64> {
    let f = File::open(path).map_err(|e| AppError::msg(format!("open {path:?}: {e}")))?;
    let reader = BufReader::new(f);
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM lexicon_senses WHERE source_dataset = ?1", params![source])?;
    let mut count = 0u64;
    {
    let mut stmt = tx.prepare(
        "INSERT OR REPLACE INTO lexicon_senses (
            strong_extended, strong_classical, language, lemma, transliteration, pos,
            gloss_brief, definition, source_dataset, search_key
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    for line in reader.lines() {
        let line = line?;
        if !is_data_row(&line, prefix) {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 8 {
            continue;
        }
        let extended_raw = cols[2].trim();
        if extended_raw.is_empty() {
            continue;
        }
        let extended = classify_strong_id(extended_raw)
            .map(|c| c.extended)
            .unwrap_or_else(|| extended_raw.to_string());
        let classical = classify_strong_id(cols[0].trim())
            .or_else(|| classify_strong_id(extended_raw))
            .map(|c| c.classical)
            .unwrap_or_default();
        let lemma = cols[3].trim();
        let translit = cols[4].trim();
        let pos = cols[5].trim();
        let gloss = cols[6].trim();
        let definition = cols[7].trim();
        let language = if prefix == 'H' { "heb" } else { "grc" };
        let search_key = crate::search::normalize::normalize_latin(&format!(
            "{classical} {extended} {lemma} {gloss} {definition}"
        ));
        stmt.execute(params![
            extended,
            classical,
            language,
            lemma,
            translit,
            pos,
            gloss,
            definition,
            source,
            search_key
        ])?;
        count += 1;
    }
    }
    tx.commit()?;
    Ok(count)
}