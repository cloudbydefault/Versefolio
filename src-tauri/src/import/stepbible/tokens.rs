use crate::error::{AppError, AppResult};
use crate::import::stepbible::osis_map::step_book_to_osis;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

const TAHOT_EDITION: &str = "TAHOT";
pub const TAGNT_NA28_EDITION: &str = "TAGNT-NA28";
pub const STEP_GNT_SBL_EDITION: &str = "STEP-GNT-SBL";

pub struct TokenImportStats {
    pub hebrew_tokens: u64,
    pub greek_tokens: u64,
}

pub fn register_original_editions(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES (?1, ?2, ?3, 'osis', ?4, ?5)",
        params![
            TAHOT_EDITION,
            "STEP Hebrew OT (Leningrad-based TAHOT)",
            "hbo",
            "CC BY 4.0; Tyndale House / STEP Bible TAHOT",
            "https://github.com/STEPBible/STEPBible-Data"
        ],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES (?1, ?2, ?3, 'osis', ?4, ?5)",
        params![
            STEP_GNT_SBL_EDITION,
            "STEP TAGNT (SBLGNT-alignment lexical witness)",
            "grc",
            "CC BY 4.0 annotations only; not a substitute for SBLGNT redistribution rights",
            "https://github.com/STEPBible/STEPBible-Data"
        ],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES (?1, ?2, ?3, 'osis', ?4, ?5)",
        params![
            TAGNT_NA28_EDITION,
            "STEP TAGNT (NA28 witness — research, not for redistribution)",
            "grc",
            "Research reconstruction; NA28 text rights not granted — do not redistribute",
            "https://github.com/STEPBible/STEPBible-Data"
        ],
    )?;
    Ok(())
}

pub fn import_tahot_files(conn: &Connection, paths: &[PathBuf]) -> AppResult<u64> {
    register_original_editions(conn)?;
    conn.execute("DELETE FROM ol_tokens WHERE edition_id = ?1", params![TAHOT_EDITION])?;
    let mut count = 0u64;
    for path in paths {
        count += import_tahot_file(conn, path)?;
    }
    update_occurrence_counts(conn, TAHOT_EDITION)?;
    Ok(count)
}

use std::path::PathBuf;

fn import_tahot_file(conn: &Connection, path: &Path) -> AppResult<u64> {
    let f = File::open(path).map_err(|e| AppError::msg(format!("open {path:?}: {e}")))?;
    let reader = BufReader::new(f);
    let tx = conn.unchecked_transaction()?;
    let mut count = 0u64;
    {
        let mut stmt = tx.prepare(
            "INSERT OR REPLACE INTO ol_tokens (
                token_key, edition_id, osis_id, chapter, verse, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology,
                language, reading_flag, witness_note
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
        )?;
        for line in reader.lines() {
            let line = line?;
            if !line.contains('.') || !line.contains('#') || !line.contains('\t') {
                continue;
            }
            let (ref_part, rest) = line.split_once('\t').unwrap_or(("", ""));
            let (ref_core, reading_flag) = ref_part.rsplit_once('=').unwrap_or((ref_part, "L"));
            if reading_flag != "L" {
                continue;
            }
            let Some((book_part, tail)) = ref_core.split_once('.') else { continue };
            let Some((ch_str, vtail)) = tail.split_once('.') else { continue };
            let verse_str = vtail.split('#').next().unwrap_or(vtail);
            let position = vtail
                .split('#')
                .nth(1)
                .and_then(|s| s.split('=').next())
                .unwrap_or("00");
            let osis = match step_book_to_osis(book_part) {
                Some(o) => o,
                None => continue,
            };
            let chapter: u32 = ch_str.parse().unwrap_or(0);
            let verse: u32 = verse_str.parse().unwrap_or(0);
            if chapter == 0 || verse == 0 {
                continue;
            }
            let cols: Vec<&str> = rest.split('\t').collect();
            if cols.is_empty() {
                continue;
            }
            let surface = cols[0].trim();
            let translit = cols.get(1).unwrap_or(&"").trim();
            let gloss = cols.get(2).unwrap_or(&"").trim();
            let strong_field = cols.get(3).unwrap_or(&"").trim();
            let morph = cols.get(4).unwrap_or(&"").trim();
            let (classical, extended) = parse_strong_field(strong_field);
            let token_key = format!("{TAHOT_EDITION}:{osis}:{chapter}:{verse}:{position}");
            let language = if book_part == "Dan" && chapter >= 2 { "arc" } else { "heb" };
            stmt.execute(params![
                token_key,
                TAHOT_EDITION,
                osis,
                chapter,
                verse,
                position,
                surface,
                translit,
                gloss,
                classical,
                extended,
                morph,
                language,
                reading_flag,
                ""
            ])?;
            count += 1;
        }
    }
    tx.commit()?;
    Ok(count)
}

pub fn import_tagnt_sbl_lexical(conn: &Connection, paths: &[PathBuf]) -> AppResult<u64> {
    register_original_editions(conn)?;
    let mut count = 0u64;
    conn.execute(
        "DELETE FROM ol_tokens WHERE edition_id = ?1",
        params![STEP_GNT_SBL_EDITION],
    )?;
    for path in paths {
        count += import_tagnt_file(conn, path, EditionWitness::SblAlignment)?;
    }
    update_occurrence_counts(conn, STEP_GNT_SBL_EDITION)?;
    Ok(count)
}

pub fn import_tagnt_na28_research(conn: &Connection, paths: &[PathBuf]) -> AppResult<u64> {
    register_original_editions(conn)?;
    let mut count = 0u64;
    conn.execute(
        "DELETE FROM ol_tokens WHERE edition_id = ?1",
        params![TAGNT_NA28_EDITION],
    )?;
    for path in paths {
        count += import_tagnt_file(conn, path, EditionWitness::Na28)?;
    }
    update_occurrence_counts(conn, TAGNT_NA28_EDITION)?;
    Ok(count)
}

enum EditionWitness {
    SblAlignment,
    Na28,
}

fn import_tagnt_file(conn: &Connection, path: &Path, witness: EditionWitness) -> AppResult<u64> {
    let f = File::open(path).map_err(|e| AppError::msg(format!("open {path:?}: {e}")))?;
    let reader = BufReader::new(f);
    let tx = conn.unchecked_transaction()?;
    let mut count = 0u64;
    {
        let mut stmt = tx.prepare(
            "INSERT OR REPLACE INTO ol_tokens (
                token_key, edition_id, osis_id, chapter, verse, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology,
                language, reading_flag, witness_note
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
        )?;
        for line in reader.lines() {
            let line = line?;
            if !line.contains('.') || !line.contains('#') || !line.contains('\t') {
                continue;
            }
            let (ref_part, rest) = line.split_once('\t').unwrap_or(("", ""));
            let ref_core = ref_part.split('=').next().unwrap_or(ref_part);
            let Some((book_part, tail)) = ref_core.split_once('.') else { continue };
            let Some((ch_str, vtail)) = tail.split_once('.') else { continue };
            let verse_label = vtail.split('#').next().unwrap_or(vtail);
            let verse_digits: String = verse_label
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let position = vtail
                .split('#')
                .nth(1)
                .and_then(|s| s.split('=').next())
                .unwrap_or("00");
            let osis = match step_book_to_osis(book_part) {
                Some(o) => o,
                None => continue,
            };
            let chapter: u32 = ch_str.trim().parse().unwrap_or(0);
            let verse: u32 = verse_digits.parse().unwrap_or(0);
            if chapter == 0 || verse == 0 {
                continue;
            }
            let cols: Vec<&str> = rest.split('\t').collect();
            if cols.len() < 5 {
                continue;
            }
            let (edition_id, reading_flag) = match witness {
                EditionWitness::Na28 => {
                    let ok = cols.iter().skip(3).any(|c| c.contains("NA28"));
                    if !ok {
                        continue;
                    }
                    (TAGNT_NA28_EDITION, "NA28")
                }
                EditionWitness::SblAlignment => {
                    let ok = cols.iter().skip(3).any(|c| c.contains("+SBL+"));
                    if !ok {
                        continue;
                    }
                    (STEP_GNT_SBL_EDITION, "SBL")
                }
            };
            let (surface, translit) = split_greek_surface(cols[0].trim());
            let gloss = cols[1].trim();
            let strong_morph = cols[2].trim();
            let lemma_field = cols.get(3).unwrap_or(&"").trim();
            let (classical, extended) = parse_greek_strong(strong_morph);
            let morph = strong_morph.split('=').nth(1).unwrap_or("").to_string();
            let token_key = format!("{edition_id}:{osis}:{chapter}:{verse}:{position}");
            stmt.execute(params![
                token_key,
                edition_id,
                osis,
                chapter,
                verse,
                position,
                surface,
                translit,
                gloss,
                classical,
                extended,
                morph,
                "grc",
                reading_flag,
                lemma_field
            ])?;
            count += 1;
        }
    }
    tx.commit()?;
    Ok(count)
}

fn split_greek_surface(col: &str) -> (String, String) {
    if let Some(i) = col.find('(') {
        let surface = col[..i].trim().to_string();
        let translit = col[i + 1..].trim_end_matches(')').trim().to_string();
        (surface, translit)
    } else {
        (col.to_string(), String::new())
    }
}

fn parse_greek_strong(field: &str) -> (String, String) {
    let id = field.split('=').next().unwrap_or("").trim();
    if id.is_empty() {
        return (String::new(), String::new());
    }
    (id.to_string(), id.to_string())
}

fn parse_strong_field(field: &str) -> (String, String) {
    let mut classical = String::new();
    let mut extended = String::new();
    for part in field.split(|c| c == '/' || c == '{' || c == '}') {
        let p = part.trim().trim_end_matches(',');
        if p.starts_with('H') || p.starts_with('G') {
            if extended.is_empty() {
                extended = p.to_string();
            }
            if classical.is_empty() {
                let digits: String = p.chars().filter(|c| c.is_ascii_digit()).collect();
                classical = format!("{}{}", p.chars().next().unwrap_or('H'), digits);
            }
        }
    }
    (classical, extended)
}

/// Copy Strong/morphology/gloss from STEP SBL witness onto SBLGNT tokens by verse position.
pub fn overlay_sblgnt_lexical_from_step(conn: &Connection) -> AppResult<u64> {
    use crate::import::sblgnt::SBLGNT_EDITION;
    let updated = conn.execute(
        "UPDATE ol_tokens AS s SET
            transliteration = COALESCE(NULLIF((SELECT t.transliteration FROM ol_tokens t
                WHERE t.edition_id = ?2 AND t.osis_id = s.osis_id AND t.chapter = s.chapter
                  AND t.verse = s.verse AND t.position = s.position), ''), s.transliteration),
            gloss_en = COALESCE(NULLIF((SELECT t.gloss_en FROM ol_tokens t
                WHERE t.edition_id = ?2 AND t.osis_id = s.osis_id AND t.chapter = s.chapter
                  AND t.verse = s.verse AND t.position = s.position), ''), s.gloss_en),
            strong_classical = COALESCE(NULLIF((SELECT t.strong_classical FROM ol_tokens t
                WHERE t.edition_id = ?2 AND t.osis_id = s.osis_id AND t.chapter = s.chapter
                  AND t.verse = s.verse AND t.position = s.position), ''), s.strong_classical),
            strong_extended = COALESCE(NULLIF((SELECT t.strong_extended FROM ol_tokens t
                WHERE t.edition_id = ?2 AND t.osis_id = s.osis_id AND t.chapter = s.chapter
                  AND t.verse = s.verse AND t.position = s.position), ''), s.strong_extended),
            morphology = COALESCE(NULLIF((SELECT t.morphology FROM ol_tokens t
                WHERE t.edition_id = ?2 AND t.osis_id = s.osis_id AND t.chapter = s.chapter
                  AND t.verse = s.verse AND t.position = s.position), ''), s.morphology)
         WHERE s.edition_id = ?1",
        params![SBLGNT_EDITION, STEP_GNT_SBL_EDITION],
    )?;
    update_occurrence_counts(conn, SBLGNT_EDITION)?;
    Ok(updated as u64)
}

pub fn update_occurrence_counts(conn: &Connection, edition_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM lexicon_occurrences WHERE edition_id = ?1",
        params![edition_id],
    )?;
    conn.execute(
        "INSERT INTO lexicon_occurrences (edition_id, strong_extended, word_count, verse_count)
         SELECT ?1, strong_extended, COUNT(*), COUNT(DISTINCT osis_id || ':' || chapter || ':' || verse)
         FROM ol_tokens WHERE edition_id = ?1 AND strong_extended != ''
         GROUP BY strong_extended",
        params![edition_id],
    )?;
    Ok(())
}