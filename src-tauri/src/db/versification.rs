use crate::error::AppResult;
use crate::import::stepbible::versification::{edition_tradition, TRADITION_ENG_KJV, TRADITION_HEB_MT};
use rusqlite::{params, Connection};

#[derive(Debug, Clone, serde::Serialize)]
pub struct MappedVerse {
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub mapping_kind: String,
    pub verified: bool,
    pub note: String,
}

pub fn map_verse_between_editions(
    conn: &Connection,
    from_edition: &str,
    to_edition: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<MappedVerse> {
    let from_t = edition_tradition(from_edition);
    let to_t = edition_tradition(to_edition);
    if from_t.is_none() || to_t.is_none() {
        return Ok(MappedVerse {
            osis_id: osis_id.to_string(),
            chapter,
            verse,
            mapping_kind: "identity".into(),
            verified: false,
            note: "Edition versification tradition unknown".into(),
        });
    }
    let from_t = from_t.unwrap();
    let to_t = to_t.unwrap();
    if from_t == to_t {
        return Ok(MappedVerse {
            osis_id: osis_id.to_string(),
            chapter,
            verse,
            mapping_kind: "identity".into(),
            verified: true,
            note: String::new(),
        });
    }
    if let Some(m) = lookup_map(conn, from_t, to_t, osis_id, chapter, verse)? {
        return Ok(m);
    }
    if let Some(m) = lookup_map(conn, to_t, from_t, osis_id, chapter, verse)? {
        return Ok(MappedVerse {
            osis_id: m.osis_id,
            chapter: m.chapter,
            verse: m.verse,
            mapping_kind: format!("inverse:{}", m.mapping_kind),
            verified: true,
            note: m.note,
        });
    }
    Ok(MappedVerse {
        osis_id: osis_id.to_string(),
        chapter,
        verse,
        mapping_kind: "unavailable".into(),
        verified: false,
        note: "No TVTMS mapping for this reference; parallel view may be misaligned".into(),
    })
}

fn lookup_map(
    conn: &Connection,
    from_t: &str,
    to_t: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<Option<MappedVerse>> {
    let mut stmt = conn.prepare(
        "SELECT chapter_b, verse_b, mapping_kind, note FROM versification_mappings
         WHERE tradition_a=?1 AND tradition_b=?2 AND osis_id=?3 AND chapter_a=?4 AND verse_a=?5
         ORDER BY CASE mapping_kind
           WHEN 'one_to_one' THEN 0
           WHEN 'bridge' THEN 1
           WHEN 'many_to_one' THEN 2
           WHEN 'one_to_many' THEN 3
           WHEN 'range_bridge' THEN 4
           ELSE 5 END
         LIMIT 1",
    )?;
    let mut rows = stmt.query(params![from_t, to_t, osis_id, chapter, verse])?;
    if let Some(row) = rows.next()? {
        return Ok(Some(MappedVerse {
            osis_id: osis_id.to_string(),
            chapter: row.get::<_, i32>(0)? as u32,
            verse: row.get::<_, i32>(1)? as u32,
            mapping_kind: row.get(2)?,
            verified: true,
            note: row.get(3)?,
        }));
    }
    Ok(None)
}

pub fn tradition_label(edition_id: &str) -> &'static str {
    match edition_id {
        "TAHOT" => TRADITION_HEB_MT,
        "BSB" | "LSG1910" | "SBLGNT" => TRADITION_ENG_KJV,
        _ => "unknown",
    }
}