use crate::error::{AppError, AppResult};
use openbible_book::osis_for_openbible_book;
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ResolvedRef {
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub verse_end: u32,
    pub ok: bool,
}

pub fn parse_openbible_ref(raw: &str) -> AppResult<ResolvedRef> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(AppError::msg("empty ref"));
    }
    let (left, right) = if let Some(idx) = raw.find('-') {
        (&raw[..idx], Some(&raw[idx + 1..]))
    } else {
        (raw, None)
    };
    let mut parse_one = |s: &str| -> AppResult<(String, u32, u32)> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() < 3 {
            return Err(AppError::msg(format!("bad ref segment: {s}")));
        }
        let book = parts[0];
        let chapter: u32 = parts[1].parse().map_err(|_| AppError::msg("chapter"))?;
        let verse_part = parts[2];
        let verse: u32 = verse_part
            .parse()
            .map_err(|_| AppError::msg(format!("verse: {verse_part}")))?;
        let osis = osis_for_openbible_book(book)?;
        Ok((osis, chapter, verse))
    };
    let (osis, chapter, verse) = parse_one(left)?;
    let mut verse_end = verse;
    if let Some(r) = right {
        let (to_osis, _ch, to_v) = parse_one(r)?;
        if to_osis != osis {
            return Ok(ResolvedRef {
                osis_id: osis,
                chapter,
                verse,
                verse_end: verse,
                ok: false,
            });
        }
        verse_end = to_v;
    }
    Ok(ResolvedRef {
        osis_id: osis,
        chapter,
        verse,
        verse_end,
        ok: true,
    })
}

pub struct XrefImportStats {
    pub rows_read: u64,
    pub rows_imported: u64,
    pub unresolved: u64,
}

pub fn import_cross_references(conn: &Connection, path: &Path) -> AppResult<XrefImportStats> {
    let file = File::open(path).map_err(|e| AppError::msg(e.to_string()))?;
    let reader = BufReader::new(file);
    conn.execute_batch("PRAGMA synchronous=OFF; PRAGMA journal_mode=MEMORY;")?;
    conn.execute("DELETE FROM cross_reference_edges", [])?;
    let tx = conn.unchecked_transaction()?;
    let mut stmt = tx.prepare(
        "INSERT INTO cross_reference_edges (
            from_ref, to_ref, votes,
            from_osis_id, from_chapter, from_verse, from_verse_end,
            to_osis_id, to_chapter, to_verse, to_verse_end, resolve_status
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
    )?;
    let mut rows_read = 0u64;
    let mut rows_imported = 0u64;
    let mut unresolved = 0u64;
    for line in reader.lines() {
        let line = line.map_err(|e| AppError::msg(e.to_string()))?;
        if line.starts_with("From Verse") || line.trim().is_empty() {
            continue;
        }
        rows_read += 1;
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 {
            continue;
        }
        let from_raw = parts[0].trim();
        let to_raw = parts[1].trim();
        let votes: i64 = parts[2].trim().parse().unwrap_or(0);
        if votes < 0 {
            continue;
        }
        let from = parse_openbible_ref(from_raw).unwrap_or(ResolvedRef {
            osis_id: String::new(),
            chapter: 0,
            verse: 0,
            verse_end: 0,
            ok: false,
        });
        let to = parse_openbible_ref(to_raw).unwrap_or(ResolvedRef {
            osis_id: String::new(),
            chapter: 0,
            verse: 0,
            verse_end: 0,
            ok: false,
        });
        let status = if from.ok && to.ok {
            "ok"
        } else {
            unresolved += 1;
            "unresolved"
        };
        stmt.execute(params![
            from_raw,
            to_raw,
            votes,
            if from.ok { Some(from.osis_id.as_str()) } else { None },
            if from.ok { Some(from.chapter as i64) } else { None },
            if from.ok { Some(from.verse as i64) } else { None },
            if from.ok { Some(from.verse_end as i64) } else { None },
            if to.ok { Some(to.osis_id.as_str()) } else { None },
            if to.ok { Some(to.chapter as i64) } else { None },
            if to.ok { Some(to.verse as i64) } else { None },
            if to.ok { Some(to.verse_end as i64) } else { None },
            status,
        ])?;
        rows_imported += 1;
    }
    drop(stmt);
    tx.commit()?;
    Ok(XrefImportStats {
        rows_read,
        rows_imported,
        unresolved,
    })
}

mod openbible_book {
    use crate::error::{AppError, AppResult};
    use std::collections::HashMap;
    use std::sync::OnceLock;

    pub fn osis_for_openbible_book(book: &str) -> AppResult<String> {
        static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
        let map = MAP.get_or_init(|| {
            let mut m = HashMap::new();
            for &(k, v) in BOOKS {
                m.insert(k, v);
            }
            m
        });
        map.get(book)
            .map(|s| (*s).to_string())
            .ok_or_else(|| AppError::msg(format!("unknown OpenBible book: {book}")))
    }

    const BOOKS: &[(&str, &str)] = &[
        ("Gen", "Gen"),
        ("Exod", "Exod"),
        ("Ex", "Exod"),
        ("Lev", "Lev"),
        ("Num", "Num"),
        ("Deut", "Deut"),
        ("Josh", "Josh"),
        ("Judg", "Judg"),
        ("Ruth", "Ruth"),
        ("1Sam", "1Sam"),
        ("2Sam", "2Sam"),
        ("1Kgs", "1Kgs"),
        ("2Kgs", "2Kgs"),
        ("1Chr", "1Chr"),
        ("2Chr", "2Chr"),
        ("Ezra", "Ezra"),
        ("Neh", "Neh"),
        ("Esth", "Esth"),
        ("Job", "Job"),
        ("Ps", "Ps"),
        ("Prov", "Prov"),
        ("Eccl", "Eccl"),
        ("Song", "Song"),
        ("Isa", "Isa"),
        ("Jer", "Jer"),
        ("Lam", "Lam"),
        ("Ezek", "Ezek"),
        ("Dan", "Dan"),
        ("Hos", "Hos"),
        ("Joel", "Joel"),
        ("Amos", "Amos"),
        ("Obad", "Obad"),
        ("Jonah", "Jonah"),
        ("Mic", "Mic"),
        ("Nah", "Nah"),
        ("Hab", "Hab"),
        ("Zeph", "Zeph"),
        ("Hag", "Hag"),
        ("Zech", "Zech"),
        ("Mal", "Mal"),
        ("Matt", "Matt"),
        ("Mark", "Mark"),
        ("Luke", "Luke"),
        ("John", "John"),
        ("Acts", "Acts"),
        ("Rom", "Rom"),
        ("1Cor", "1Cor"),
        ("2Cor", "2Cor"),
        ("Gal", "Gal"),
        ("Eph", "Eph"),
        ("Phil", "Phil"),
        ("Col", "Col"),
        ("1Thess", "1Thess"),
        ("2Thess", "2Thess"),
        ("1Tim", "1Tim"),
        ("2Tim", "2Tim"),
        ("Titus", "Titus"),
        ("Phlm", "Phlm"),
        ("Heb", "Heb"),
        ("Jas", "Jas"),
        ("1Pet", "1Pet"),
        ("2Pet", "2Pet"),
        ("1John", "1John"),
        ("2John", "2John"),
        ("3John", "3John"),
        ("Jude", "Jude"),
        ("Rev", "Rev"),
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_genesis_ref() {
        let r = parse_openbible_ref("Gen.1.1").unwrap();
        assert_eq!(r.osis_id, "Gen");
        assert!(r.ok);
    }

    #[test]
    fn parses_range() {
        let r = parse_openbible_ref("John.1.1-John.1.3").unwrap();
        assert_eq!(r.verse_end, 3);
    }
}