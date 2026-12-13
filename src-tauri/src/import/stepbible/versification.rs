use crate::error::{AppError, AppResult};
use crate::import::stepbible::osis_map::step_book_to_osis;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub const TRADITION_ENG_KJV: &str = "eng_kjv";
pub const TRADITION_HEB_MT: &str = "heb_mt";
pub const TRADITION_GRC_NT: &str = "grc_nt";

pub fn edition_tradition(edition_id: &str) -> Option<&'static str> {
    match edition_id {
        "BSB" | "LSG1910" => Some(TRADITION_ENG_KJV),
        "TAHOT" => Some(TRADITION_HEB_MT),
        "SBLGNT" => Some(TRADITION_ENG_KJV),
        _ => None,
    }
}

pub fn import_tvtms(conn: &Connection, path: &Path) -> AppResult<u64> {
    let f = File::open(path).map_err(|e| AppError::msg(format!("open {path:?}: {e}")))?;
    let reader = BufReader::new(f);
    conn.execute("DELETE FROM versification_mappings", [])?;
    let tx = conn.unchecked_transaction()?;
    let mut count = 0u64;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO versification_mappings (
                tradition_a, tradition_b, osis_id, chapter_a, verse_a, chapter_b, verse_b, mapping_kind, note
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        )?;
        for line in reader.lines() {
        let line = line?;
        if line.starts_with("OneToOne\t") {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 5 {
                if let (Some(e), Some(h)) = (parse_step_ref(cols[1]), parse_step_ref(cols[2])) {
                    if e.0 == h.0 {
                        stmt.execute(params![
                            TRADITION_ENG_KJV,
                            TRADITION_HEB_MT,
                            e.0,
                            e.1,
                            e.2,
                            h.1,
                            h.2,
                            "one_to_one",
                            "TVTMS OneToOne"
                        ])?;
                        count += 1;
                    }
                }
            }
            continue;
        }
        if line.contains('\t') && !line.starts_with('$') && !line.starts_with('\'') {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() == 2 {
                if let (Some(a), Some(b)) = (parse_step_ref(cols[0]), parse_step_ref(cols[1])) {
                    if a.0 == b.0 && (a.1 != b.1 || a.2 != b.2) {
                        stmt.execute(params![
                            TRADITION_ENG_KJV,
                            TRADITION_HEB_MT,
                            a.0,
                            a.1,
                            a.2,
                            b.1,
                            b.2,
                            "bridge",
                            "TVTMS ref bridge"
                        ])?;
                        count += 1;
                    }
                }
            }
        }
        }
    }
    tx.commit()?;
    Ok(count)
}

/// (osis_id, chapter, verse)
fn parse_step_ref(raw: &str) -> Option<(String, i32, i32)> {
    let s = raw.trim().trim_start_matches('*');
    if s.is_empty() || s.contains('=') || s.contains('<') || s.contains('>') {
        return None;
    }
    let (book, rest) = s.split_once('.')?;
    let book = book.replace(':', "");
    let osis = step_book_to_osis(&book)?;
    let rest = rest.split('-').next()?.split('!').next()?.trim();
    if let Some((ch, v)) = rest.split_once(':') {
        let chapter: i32 = ch.parse().ok()?;
        let verse_part = v.split('.').next()?.trim();
        let verse: i32 = verse_part.parse().ok()?;
        return Some((osis.to_string(), chapter, verse));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gen_ref() {
        let r = parse_step_ref("Gen.3:1").unwrap();
        assert_eq!(r.0, "Gen");
        assert_eq!(r.1, 3);
        assert_eq!(r.2, 1);
    }

    #[test]
    fn malachi_bridge_ref() {
        let a = parse_step_ref("Mal.4:1").unwrap();
        let b = parse_step_ref("Mal.3:19").unwrap();
        assert_eq!(a.0, "Mal");
        assert_eq!(b.2, 19);
    }
}