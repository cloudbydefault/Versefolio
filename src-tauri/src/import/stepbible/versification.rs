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
        "BSB" | "LSG1910" | "LSG1910-STRONG" => Some(TRADITION_ENG_KJV),
        "TAHOT" => Some(TRADITION_HEB_MT),
        "SBLGNT" => Some(TRADITION_ENG_KJV),
        _ => None,
    }
}

#[derive(Debug, Clone)]
struct StepRef {
    osis: String,
    chapter: i32,
    verse: i32,
    verse_end: i32,
}

/// Re-import TVTMS mappings using a single write transaction (BEGIN IMMEDIATE).
pub fn import_tvtms(conn: &Connection, path: &Path) -> AppResult<u64> {
    conn.execute("BEGIN IMMEDIATE", [])?;
    let result = (|| {
        conn.execute("DELETE FROM versification_mappings", [])?;
        import_tvtms_lines(conn, path)
    })();
    match result {
        Ok(count) => {
            conn.execute("COMMIT", [])?;
            Ok(count)
        }
        Err(e) => {
            let _ = conn.execute("ROLLBACK", []);
            Err(e)
        }
    }
}

/// Idempotent row count for audits (does not delete existing data).
pub fn count_tvtms_rows_from_source(path: &Path) -> AppResult<u64> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch(
        "CREATE TABLE versification_mappings (
            id INTEGER PRIMARY KEY,
            tradition_a TEXT, tradition_b TEXT, osis_id TEXT,
            chapter_a INTEGER, verse_a INTEGER, chapter_b INTEGER, verse_b INTEGER,
            mapping_kind TEXT, note TEXT
        );",
    )?;
    import_tvtms_lines(&conn, path)
}

fn import_tvtms_lines(conn: &Connection, path: &Path) -> AppResult<u64> {
    let f = File::open(path).map_err(|e| AppError::msg(format!("open {path:?}: {e}")))?;
    let reader = BufReader::new(f);
    let mut count = 0u64;
    {
        let mut stmt = conn.prepare(
            "INSERT INTO versification_mappings (
            tradition_a, tradition_b, osis_id, chapter_a, verse_a, chapter_b, verse_b, mapping_kind, note
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        )?;
        for line in reader.lines() {
            let line = line?;
            if line.starts_with("OneToOne\t") {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 3 {
                    if let (Some(e), Some(h)) = (parse_step_ref(cols[1]), parse_step_ref(cols[2])) {
                        if e.osis == h.osis {
                            count += insert_ref_pairs(
                                &mut stmt,
                                &e,
                                &h,
                                "one_to_one",
                                "TVTMS OneToOne",
                            )?;
                        }
                    }
                }
                continue;
            }
            if is_jsword_bridge_line(&line) {
                if let Some((lhs, rhs)) = line.split_once('=') {
                    let lhs = lhs.trim().trim_matches('"').trim_matches(',');
                    let rhs = rhs.trim().trim_matches('"').trim_matches(',');
                    if let (Some(a), Some(b)) = (parse_step_ref(lhs), parse_step_ref(rhs)) {
                        if a.osis == b.osis && (a.chapter != b.chapter || a.verse != b.verse) {
                            count += insert_ref_pairs(&mut stmt, &a, &b, "bridge", "TVTMS jsword")?;
                            continue;
                        }
                    }
                }
            }
            if line.contains('\t') && !line.starts_with('$') && !line.starts_with('\'') {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() == 2 {
                    if let (Some(a), Some(b)) = (parse_step_ref(cols[0]), parse_step_ref(cols[1])) {
                        if a.osis == b.osis && (a.chapter != b.chapter || a.verse != b.verse) {
                            count +=
                                insert_ref_pairs(&mut stmt, &a, &b, "bridge", "TVTMS ref bridge")?;
                        }
                    }
                }
            }
        }
    }
    Ok(count)
}

/// Jsword export lines look like `"Acts.19.40!a=Acts.19.40"` — not spreadsheet metadata.
fn is_jsword_bridge_line(line: &str) -> bool {
    if !line.contains('=') || !line.contains('.') {
        return false;
    }
    let lhs = line.split('=').next().unwrap_or("").trim();
    let lhs = lhs.trim_matches('"').trim_matches(',');
    let Some((book, rest)) = lhs.split_once('.') else {
        return false;
    };
    if book.is_empty() || rest.is_empty() {
        return false;
    }
    let book = book.trim_start_matches('*');
    book.chars().all(|c| c.is_ascii_alphabetic()) && rest.chars().next().is_some_and(|c| c.is_ascii_digit())
}

fn insert_ref_pairs(
    stmt: &mut rusqlite::Statement<'_>,
    a: &StepRef,
    b: &StepRef,
    kind: &str,
    note: &str,
) -> rusqlite::Result<u64> {
    let mut n = 0u64;
    let a_verses = expand_ref(a);
    let b_verses = expand_ref(b);
    if a_verses.len() == 1 && b_verses.len() == 1 {
        stmt.execute(params![
            TRADITION_ENG_KJV,
            TRADITION_HEB_MT,
            a.osis,
            a_verses[0].0,
            a_verses[0].1,
            b_verses[0].0,
            b_verses[0].1,
            kind,
            note
        ])?;
        return Ok(1);
    }
    if a_verses.len() == b_verses.len() && a_verses.len() > 1 {
        for (av, bv) in a_verses.iter().zip(b_verses.iter()) {
            stmt.execute(params![
                TRADITION_ENG_KJV,
                TRADITION_HEB_MT,
                a.osis,
                av.0,
                av.1,
                bv.0,
                bv.1,
                "one_to_one",
                format!("{note} (range_zipped)")
            ])?;
            n += 1;
        }
        return Ok(n);
    }
    if a_verses.len() == 1 {
        for &(bc, bv) in &b_verses {
            stmt.execute(params![
                TRADITION_ENG_KJV,
                TRADITION_HEB_MT,
                a.osis,
                a_verses[0].0,
                a_verses[0].1,
                bc,
                bv,
                "one_to_many",
                format!("{note} (one_to_many)")
            ])?;
            n += 1;
        }
        return Ok(n);
    }
    if b_verses.len() == 1 {
        for &(ac, av) in &a_verses {
            stmt.execute(params![
                TRADITION_ENG_KJV,
                TRADITION_HEB_MT,
                a.osis,
                ac,
                av,
                b_verses[0].0,
                b_verses[0].1,
                "many_to_one",
                format!("{note} (many_to_one)")
            ])?;
            n += 1;
        }
        return Ok(n);
    }
    stmt.execute(params![
        TRADITION_ENG_KJV,
        TRADITION_HEB_MT,
        a.osis,
        a_verses[0].0,
        a_verses[0].1,
        b_verses[0].0,
        b_verses[0].1,
        "bridge",
        format!("{note} (range_endpoints_only)")
    ])?;
    Ok(1)
}

fn expand_ref(r: &StepRef) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let (ch_start, ch_end) = (r.chapter, r.chapter);
    if ch_start == ch_end {
        for v in r.verse..=r.verse_end {
            out.push((ch_start, v));
        }
    } else {
        out.push((r.chapter, r.verse));
    }
    out
}

/// Parse refs such as `Gen.3:1`, `Mal.4:1`, `Gen.32:1-32`, `Acts.19.40!a`.
pub fn parse_step_ref(raw: &str) -> Option<StepRef> {
    let s = raw.trim().trim_start_matches('*');
    if s.is_empty() || s.contains('<') || s.contains('>') {
        return None;
    }
    let (book, mut rest) = s.split_once('.')?;
    let book = book.replace(':', "");
    let osis = step_book_to_osis(&book)?;
    rest = rest.split('=').next().unwrap_or(rest).trim();
    rest = rest.split('!').next().unwrap_or(rest).trim();
    let (ch_part, v_part) = if let Some((ch, v)) = rest.split_once(':') {
        (ch, v)
    } else if let Some((ch, v)) = rest.split_once('.') {
        (ch, v)
    } else {
        return None;
    };
    let chapter: i32 = ch_part.parse().ok()?;
    let v_part = v_part.split('.').next()?.trim();
    let (verse_s, verse_e) = if let Some((a, b)) = v_part.split_once('-') {
        (a.trim(), b.trim())
    } else {
        (v_part, v_part)
    };
    let verse: i32 = verse_s.parse().ok()?;
    let verse_end: i32 = verse_e.parse().unwrap_or(verse);
    Some(StepRef {
        osis: osis.to_string(),
        chapter,
        verse,
        verse_end,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gen_ref() {
        let r = parse_step_ref("Gen.3:1").unwrap();
        assert_eq!(r.osis, "Gen");
        assert_eq!(r.verse, 1);
    }

    #[test]
    fn malachi_bridge_ref() {
        let a = parse_step_ref("Mal.4:1").unwrap();
        let b = parse_step_ref("Mal.3:19").unwrap();
        assert_eq!(a.verse, 1);
        assert_eq!(b.verse, 19);
    }

    #[test]
    fn parse_range() {
        let r = parse_step_ref("Gen.32:1-32").unwrap();
        assert_eq!(r.verse_end, 32);
        assert_eq!(expand_ref(&r).len(), 32);
    }

    #[test]
    fn parse_suffix_dot_form() {
        let r = parse_step_ref("Acts.19.40!a").unwrap();
        assert_eq!(r.osis, "Acts");
        assert_eq!(r.chapter, 19);
        assert_eq!(r.verse, 40);
    }

    #[test]
    fn jsword_bridge_line_detection() {
        assert!(is_jsword_bridge_line(r#""Mal.4:1=Mal.3:19","#));
        assert!(!is_jsword_bridge_line(
            "Spreadsheet version at https://docs.google.com/spreadsheets/d/1mx"
        ));
    }
}