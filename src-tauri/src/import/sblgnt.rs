use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use std::fs;
use std::path::{Path, PathBuf};

pub const SBLGNT_EDITION: &str = "SBLGNT";

pub fn sblgnt_source_dir() -> PathBuf {
    PathBuf::from("data/sources/sblgnt/_upstream/data/sblgnt/xml")
}

pub fn register_sblgnt_edition(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES (?1, ?2, ?3, 'osis', ?4, ?5)",
        params![
            SBLGNT_EDITION,
            "SBL Greek New Testament",
            "grc",
            "CC BY 4.0 — Society of Biblical Literature & Logos Bible Software; see sblgnt.com/license",
            "https://github.com/Faithlife/SBLGNT"
        ],
    )?;
    Ok(())
}

pub fn import_sblgnt_xml(conn: &Connection, xml_dir: &Path) -> AppResult<u64> {
    register_sblgnt_edition(conn)?;
    conn.execute(
        "DELETE FROM ol_tokens WHERE edition_id = ?1",
        params![SBLGNT_EDITION],
    )?;
    let mut total = 0u64;
    for entry in fs::read_dir(xml_dir).map_err(|e| AppError::msg(format!("read {xml_dir:?}: {e}")))? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("xml") {
            continue;
        }
        if path.file_name().and_then(|n| n.to_str()) == Some("sblgnt.xml") {
            continue;
        }
        if let Ok(n) = import_sblgnt_file(conn, &path) {
            total += n;
        }
    }
    crate::import::stepbible::tokens::update_occurrence_counts(conn, SBLGNT_EDITION)?;
    Ok(total)
}

fn sblgnt_book_to_osis(id: &str) -> Option<&'static str> {
    Some(match id {
        "Mt" => "Matt",
        "Mk" => "Mark",
        "Lu" => "Luke",
        "Jn" => "John",
        "Ac" => "Acts",
        "Ro" => "Rom",
        "1Co" => "1Cor",
        "2Co" => "2Cor",
        "Gal" => "Gal",
        "Eph" => "Eph",
        "Php" => "Phil",
        "Col" => "Col",
        "1Th" => "1Thess",
        "2Th" => "2Thess",
        "1Tim" => "1Tim",
        "2Tim" => "2Tim",
        "Tit" => "Titus",
        "Phm" => "Phlm",
        "Heb" => "Heb",
        "Jam" => "Jas",
        "1Pe" => "1Pet",
        "2Pe" => "2Pet",
        "1Jn" => "1John",
        "2Jn" => "2John",
        "3Jn" => "3John",
        "Jud" => "Jude",
        "Re" => "Rev",
        _ => return None,
    })
}

fn import_sblgnt_file(conn: &Connection, path: &Path) -> AppResult<u64> {
    let xml = fs::read_to_string(path).map_err(|e| AppError::msg(format!("read {path:?}: {e}")))?;
    let Some(book_id) = xml
        .split_once("<book id=\"")
        .and_then(|(_, rest)| rest.split_once('\"').map(|(b, _)| b))
    else {
        return Ok(0);
    };
    let default_osis = sblgnt_book_to_osis(book_id)
        .ok_or_else(|| AppError::msg(format!("Unknown SBLGNT book id {book_id}")))?;

    let tx = conn.unchecked_transaction()?;
    let mut count = 0u64;
    let mut osis_id = default_osis.to_string();
    let mut chapter: u32 = 0;
    let mut verse: u32 = 0;
    let mut position: u32 = 0;
    let mut pending_surface = String::new();
    let mut witness = String::new();

    {
        let mut stmt = tx.prepare(
            "INSERT OR REPLACE INTO ol_tokens (
                token_key, edition_id, osis_id, chapter, verse, verse_label, position, surface_text,
                transliteration, gloss_en, strong_classical, strong_extended, morphology,
                language, reading_flag, witness_note
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
        )?;

        for line in xml.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("<verse-number id=\"") {
                if let Some((id_attr, _)) = rest.split_once("\">") {
                    if let Some((book_part, cv)) = id_attr.rsplit_once(' ') {
                        if let Some(o) = book_to_osis_name(book_part) {
                            osis_id = o.to_string();
                        }
                        if let Some((ch, v)) = cv.split_once(':') {
                            chapter = ch.parse().unwrap_or(0);
                            verse = v.parse().unwrap_or(0);
                        }
                    } else if let Some((ch, v)) = id_attr.split_once(':') {
                        chapter = ch.parse().unwrap_or(0);
                        verse = v.parse().unwrap_or(0);
                    }
                    position = 0;
                    witness.clear();
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("<prefix>") {
                if let Some(p) = rest.strip_suffix("</prefix>") {
                    if !p.trim().is_empty() {
                        witness = p.trim().to_string();
                    }
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("<w>") {
                if let Some(w) = rest.strip_suffix("</w>") {
                    pending_surface = w.to_string();
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("<suffix>") {
                let suffix = rest.strip_suffix("</suffix>").unwrap_or("");
                let mut surface = pending_surface.clone();
                surface.push_str(suffix);
                pending_surface.clear();
                let note = if witness.is_empty() {
                    String::new()
                } else {
                    let n = witness.clone();
                    witness.clear();
                    n
                };
                if chapter > 0 && verse > 0 && !surface.trim().is_empty() {
                    position += 1;
                    let pos = format!("{position:02}");
                    let token_key =
                        format!("{SBLGNT_EDITION}:{osis_id}:{chapter}:{verse}:{pos}");
                    let vl = verse.to_string();
                    stmt.execute(params![
                        token_key,
                        SBLGNT_EDITION,
                        &osis_id,
                        chapter,
                        verse,
                        vl,
                        pos,
                        surface.trim(),
                        "",
                        "",
                        "",
                        "",
                        "",
                        "grc",
                        "SBLGNT",
                        &note
                    ])?;
                    count += 1;
                }
                continue;
            }
        }
    }
    tx.commit()?;
    Ok(count)
}

fn book_to_osis_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "Matthew" => "Matt",
        "Mark" => "Mark",
        "Luke" => "Luke",
        "John" => "John",
        "Acts" => "Acts",
        "Romans" => "Rom",
        "1 Corinthians" => "1Cor",
        "2 Corinthians" => "2Cor",
        "Galatians" => "Gal",
        "Ephesians" => "Eph",
        "Philippians" => "Phil",
        "Colossians" => "Col",
        "1 Thessalonians" => "1Thess",
        "2 Thessalonians" => "2Thess",
        "1 Timothy" => "1Tim",
        "2 Timothy" => "2Tim",
        "Titus" => "Titus",
        "Philemon" => "Phlm",
        "Hebrews" => "Heb",
        "James" => "Jas",
        "1 Peter" => "1Pet",
        "2 Peter" => "2Pet",
        "1 John" => "1John",
        "2 John" => "2John",
        "3 John" => "3John",
        "Jude" => "Jude",
        "Revelation" => "Rev",
        _ => return None,
    })
}