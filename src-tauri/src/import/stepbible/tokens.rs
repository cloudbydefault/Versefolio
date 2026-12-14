use crate::error::{AppError, AppResult};
use crate::import::greek_align::{align_verse_sequences, AlignKind};
use crate::import::sblgnt::SBLGNT_EDITION;
use crate::import::stepbible::osis_map::step_book_to_osis;
use crate::import::stepbible::tahot_ref::{parse_tahot_line_ref, verse_sort_key};
use crate::import::strong_ids::{classical_from_field, greek_strong_from_tagnt};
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
                token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology,
                language, reading_flag, witness_note
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
        )?;
        for line in reader.lines() {
            let line = line?;
            if !line.contains('.') || !line.contains('#') || !line.contains('\t') {
                continue;
            }
            let (ref_part, rest) = line.split_once('\t').unwrap_or(("", ""));
            let Some(tref) = parse_tahot_line_ref(ref_part) else {
                continue;
            };
            if !tahot_is_leningrad_reading(&tref.reading_flag) {
                continue;
            }
            let osis = match step_book_to_osis(&tref.step_book) {
                Some(o) => o,
                None => continue,
            };
            let chapter = tref.chapter;
            let Some(verse) = verse_sort_key(&tref.verse_label) else {
                continue;
            };
            let position = tref.position.clone();
            let cols: Vec<&str> = rest.split('\t').collect();
            if cols.is_empty() {
                continue;
            }
            let surface = cols[0].trim();
            let translit = cols.get(1).unwrap_or(&"").trim();
            let gloss = cols.get(2).unwrap_or(&"").trim();
            let strong_field = cols.get(3).unwrap_or(&"").trim();
            let morph = cols.get(4).unwrap_or(&"").trim();
            let (classical, extended) = classical_from_field(strong_field);
            let token_key = format!(
                "{TAHOT_EDITION}:{osis}:{chapter}:{}:{position}",
                tref.verse_label
            );
            let language = if tref.step_book == "Dan" && chapter >= 2 {
                "arc"
            } else {
                "heb"
            };
            stmt.execute(params![
                token_key,
                TAHOT_EDITION,
                osis,
                chapter,
                verse,
                tref.verse_label,
                position,
                surface,
                translit,
                gloss,
                classical,
                extended,
                morph,
                language,
                tref.reading_flag,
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
                token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology,
                language, reading_flag, witness_note
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
        )?;
        for line in reader.lines() {
            let line = line?;
            if !line.contains('.') || !line.contains('#') || !line.contains('\t') {
                continue;
            }
            let (ref_part, rest) = line.split_once('\t').unwrap_or(("", ""));
            let Some(tref) = parse_tahot_line_ref(ref_part) else {
                continue;
            };
            let verse_label = tref.verse_label.clone();
            let position = tref.position.clone();
            let osis = match step_book_to_osis(&tref.step_book) {
                Some(o) => o,
                None => continue,
            };
            let chapter = tref.chapter;
            let Some(verse) = verse_sort_key(&verse_label) else {
                continue;
            };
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
            let (classical, extended) = greek_strong_from_tagnt(strong_morph);
            let morph = strong_morph.split('=').nth(1).unwrap_or("").to_string();
            let token_key = format!("{edition_id}:{osis}:{chapter}:{verse_label}:{position}");
            stmt.execute(params![
                token_key,
                edition_id,
                osis,
                chapter,
                verse,
                verse_label,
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

/// Leningrad-family base reading per TAHOT docs (=L plus L-prefixed variant notations).
fn tahot_is_leningrad_reading(flag: &str) -> bool {
    let f = flag.trim();
    if f == "L" {
        return true;
    }
    if f.starts_with('L') {
        return !f.starts_with('Q') && !f.starts_with('K') && f != "X" && f != "R";
    }
    false
}

struct StepLexToken {
    position: String,
    surface: String,
    transliteration: String,
    gloss: String,
    classical: String,
    extended: String,
    morph: String,
    token_key: String,
}

const OVERLAY_VERSE_BATCH: usize = 200;

/// Sequence-aware overlay of STEP-GNT-SBL lexical fields onto SBLGNT display tokens.
pub fn overlay_sblgnt_lexical_from_step(conn: &Connection) -> AppResult<u64> {
    conn.execute("BEGIN IMMEDIATE", [])?;
    let clear = conn.execute(
        "UPDATE ol_tokens SET
            transliteration = '',
            gloss_en = '',
            strong_classical = '',
            strong_extended = '',
            morphology = '',
            alignment_status = '',
            alignment_source_key = ''
         WHERE edition_id = ?1",
        params![SBLGNT_EDITION],
    );
    match clear {
        Ok(_) => {
            conn.execute("COMMIT", [])?;
        }
        Err(e) => {
            let _ = conn.execute("ROLLBACK", []);
            return Err(e.into());
        }
    }

    let mut verses: Vec<(String, u32, u32)> = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT DISTINCT osis_id, chapter, verse FROM ol_tokens
             WHERE edition_id = ?1 ORDER BY osis_id, chapter, verse",
        )?;
        let rows = stmt.query_map(params![SBLGNT_EDITION], |r| {
            Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?))
        })?;
        for row in rows {
            verses.push(row?);
        }
    }

    let mut updated = 0u64;
    for batch in verses.chunks(OVERLAY_VERSE_BATCH) {
        let tx = conn.unchecked_transaction()?;
        updated += overlay_verse_batch(&tx, batch)?;
        tx.commit()?;
    }
    update_occurrence_counts(conn, SBLGNT_EDITION)?;
    Ok(updated)
}

struct OverlayRow {
    token_key: String,
    transliteration: String,
    gloss: String,
    classical: String,
    extended: String,
    morph: String,
    status: &'static str,
    alignment_source_key: String,
}

fn overlay_verse_batch(
    conn: &Connection,
    batch: &[(String, u32, u32)],
) -> AppResult<u64> {
    let mut pending: Vec<OverlayRow> = Vec::new();
    for (osis, chapter, verse) in batch {
        let sbl = load_verse_tokens(conn, SBLGNT_EDITION, osis, *chapter, *verse)?;
        let step = load_step_lex(conn, osis, *chapter, *verse)?;
        if sbl.is_empty() {
            continue;
        }
        let s_surfaces: Vec<String> = sbl.iter().map(|t| t.surface.clone()).collect();
        let t_surfaces: Vec<String> = step.iter().map(|t| t.surface.clone()).collect();
        let (pairs, _) = align_verse_sequences(&s_surfaces, &t_surfaces);
        for pair in pairs {
            let (Some(si), Some(ti), kind) = (pair.sbl_index, pair.step_index, pair.kind) else {
                continue;
            };
            if !matches!(kind, AlignKind::Exact | AlignKind::Normalized) {
                continue;
            }
            let s = &sbl[si];
            let t = &step[ti];
            let status = match kind {
                AlignKind::Exact => "exact",
                AlignKind::Normalized => "normalized",
                _ => "",
            };
            pending.push(OverlayRow {
                token_key: s.token_key.clone(),
                transliteration: t.transliteration.clone(),
                gloss: t.gloss.clone(),
                classical: t.classical.clone(),
                extended: t.extended.clone(),
                morph: t.morph.clone(),
                status,
                alignment_source_key: t.token_key.clone(),
            });
        }
    }

    let mut updated = 0u64;
    let mut upd = conn.prepare(
        "UPDATE ol_tokens SET transliteration=?1, gloss_en=?2, strong_classical=?3,
         strong_extended=?4, morphology=?5, alignment_status=?6, alignment_source_key=?7
         WHERE token_key=?8",
    )?;
    for row in pending {
        upd.execute(params![
            row.transliteration,
            row.gloss,
            row.classical,
            row.extended,
            row.morph,
            row.status,
            row.alignment_source_key,
            row.token_key
        ])?;
        updated += 1;
    }
    Ok(updated)
}

struct VerseTok {
    token_key: String,
    surface: String,
}

fn load_verse_tokens(
    conn: &Connection,
    edition: &str,
    osis: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<Vec<VerseTok>> {
    let mut stmt = conn.prepare(
        "SELECT token_key, surface_text FROM ol_tokens
         WHERE edition_id=?1 AND osis_id=?2 AND chapter=?3 AND verse=?4
         ORDER BY position",
    )?;
    let rows = stmt.query_map(params![edition, osis, chapter, verse], |r| {
        Ok(VerseTok {
            token_key: r.get(0)?,
            surface: r.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn load_step_lex(
    conn: &Connection,
    osis: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<Vec<StepLexToken>> {
    let mut stmt = conn.prepare(
        "SELECT token_key, position, surface_text, transliteration, gloss_en,
                strong_classical, strong_extended, morphology
         FROM ol_tokens
         WHERE edition_id=?1 AND osis_id=?2 AND chapter=?3 AND verse=?4
         ORDER BY position",
    )?;
    let rows = stmt.query_map(params![STEP_GNT_SBL_EDITION, osis, chapter, verse], |r| {
        Ok(StepLexToken {
            token_key: r.get(0)?,
            position: r.get(1)?,
            surface: r.get(2)?,
            transliteration: r.get(3)?,
            gloss: r.get(4)?,
            classical: r.get(5)?,
            extended: r.get(6)?,
            morph: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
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