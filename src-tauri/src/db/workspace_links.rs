use crate::error::AppResult;
use crate::models::RelatedStudyItem;
use rusqlite::{params, Connection};

pub fn related_for_verse(
    workspace: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<Vec<RelatedStudyItem>> {
    let mut out = Vec::new();
    let mut stmt = workspace.prepare(
        "SELECT DISTINCT si.id, si.space_id, COALESCE(si.title, ''), si.item_kind
         FROM space_items si
         JOIN space_item_verses siv ON siv.space_item_id = si.id
         WHERE siv.edition_id = ?1 AND siv.osis_id = ?2 AND siv.chapter = ?3 AND siv.verse = ?4",
    )?;
    for row in stmt.query_map(params![edition_id, osis_id, chapter, verse], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })? {
        let (id, space_id, title, kind) = row?;
        out.push(RelatedStudyItem {
            kind: kind.clone(),
            title: if kind == "note" && title.is_empty() {
                "Untitled note".into()
            } else if kind == "passage" {
                "Passage capture".into()
            } else {
                title
            },
            space_id: Some(space_id),
            item_id: Some(id),
            highlight_id: None,
            edition_id: Some(edition_id.to_string()),
            osis_id: Some(osis_id.to_string()),
            chapter: Some(chapter),
            verse: Some(verse),
            strong_id: None,
            deleted: false,
        });
    }

    let mut nstmt = workspace.prepare(
        "SELECT DISTINCT snr.note_item_id, si.space_id, COALESCE(si.title, '')
         FROM space_note_refs snr
         JOIN space_items si ON si.id = snr.note_item_id
         WHERE snr.ref_kind = 'verse'
           AND snr.edition_id = ?1 AND snr.osis_id = ?2
           AND snr.chapter = ?3 AND snr.verse = ?4",
    )?;
    for row in nstmt.query_map(params![edition_id, osis_id, chapter, verse], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
    })? {
        let (item_id, space_id, title) = row?;
        if out.iter().any(|x| x.item_id.as_deref() == Some(item_id.as_str())) {
            continue;
        }
        out.push(RelatedStudyItem {
            kind: "note".into(),
            title: if title.is_empty() {
                "Untitled note".into()
            } else {
                title
            },
            space_id: Some(space_id),
            item_id: Some(item_id),
            highlight_id: None,
            edition_id: Some(edition_id.to_string()),
            osis_id: Some(osis_id.to_string()),
            chapter: Some(chapter),
            verse: Some(verse),
            strong_id: None,
            deleted: false,
        });
    }

    let mut hstmt = workspace.prepare(
        "SELECT id FROM verse_highlights
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
    )?;
    for row in hstmt.query_map(params![edition_id, osis_id, chapter, verse], |r| {
        r.get::<_, String>(0)
    })? {
        let hid = row?;
        out.push(RelatedStudyItem {
            kind: "highlight".into(),
            title: format!("{osis_id} {chapter}:{verse}"),
            space_id: None,
            item_id: None,
            highlight_id: Some(hid),
            edition_id: Some(edition_id.to_string()),
            osis_id: Some(osis_id.to_string()),
            chapter: Some(chapter),
            verse: Some(verse),
            strong_id: None,
            deleted: false,
        });
    }

    let mut sstmt = workspace.prepare(
        "SELECT DISTINCT si.space_id, s.name
         FROM space_items si
         JOIN space_item_verses siv ON siv.space_item_id = si.id
         JOIN spaces s ON s.id = si.space_id
         WHERE siv.edition_id = ?1 AND siv.osis_id = ?2 AND siv.chapter = ?3 AND siv.verse = ?4",
    )?;
    for row in sstmt.query_map(params![edition_id, osis_id, chapter, verse], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (space_id, name) = row?;
        if out.iter().any(|x| {
            x.kind == "space" && x.space_id.as_deref() == Some(space_id.as_str())
        }) {
            continue;
        }
        out.push(RelatedStudyItem {
            kind: "space".into(),
            title: name,
            space_id: Some(space_id),
            item_id: None,
            highlight_id: None,
            edition_id: None,
            osis_id: None,
            chapter: None,
            verse: None,
            strong_id: None,
            deleted: false,
        });
    }

    Ok(out)
}

pub fn related_for_strong(workspace: &Connection, strong_id: &str) -> AppResult<Vec<RelatedStudyItem>> {
    let mut out = Vec::new();
    let needle = strong_id.trim();
    let mut stmt = workspace.prepare(
        "SELECT id, space_id, COALESCE(lexical_label, ''), COALESCE(lexical_lemma, ''), lexical_strong
         FROM space_items WHERE item_kind = 'lexical' AND lexical_strong = ?1",
    )?;
    for row in stmt.query_map([needle], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    })? {
        let (id, space_id, label, lemma, strong) = row?;
        let title = if !label.is_empty() {
            label
        } else if !lemma.is_empty() {
            lemma
        } else {
            strong
        };
        out.push(RelatedStudyItem {
            kind: "lexical".into(),
            title,
            space_id: Some(space_id),
            item_id: Some(id),
            highlight_id: None,
            edition_id: None,
            osis_id: None,
            chapter: None,
            verse: None,
            strong_id: Some(needle.to_string()),
            deleted: false,
        });
    }

    let mut nstmt = workspace.prepare(
        "SELECT DISTINCT snr.note_item_id, si.space_id, COALESCE(si.title, '')
         FROM space_note_refs snr
         JOIN space_items si ON si.id = snr.note_item_id
         WHERE snr.strong_id = ?1 OR snr.ref_kind = 'strong' AND snr.strong_id = ?1",
    )?;
    for row in nstmt.query_map([needle, needle], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
    })? {
        let (item_id, space_id, title) = row?;
        out.push(RelatedStudyItem {
            kind: "note".into(),
            title: if title.is_empty() {
                "Untitled note".into()
            } else {
                title
            },
            space_id: Some(space_id),
            item_id: Some(item_id),
            highlight_id: None,
            edition_id: None,
            osis_id: None,
            chapter: None,
            verse: None,
            strong_id: Some(needle.to_string()),
            deleted: false,
        });
    }
    Ok(out)
}

pub fn backlinks_for_note(workspace: &Connection, note_item_id: &str) -> AppResult<Vec<RelatedStudyItem>> {
    let mut out = Vec::new();
    let mut stmt = workspace.prepare(
        "SELECT snr.note_item_id, si.space_id, COALESCE(si.title, ''), snr.ref_kind,
                snr.linked_item_id, snr.strong_id, snr.edition_id, snr.osis_id, snr.chapter, snr.verse
         FROM space_note_refs snr
         JOIN space_items si ON si.id = snr.note_item_id
         WHERE snr.linked_item_id = ?1 AND snr.note_item_id != ?1",
    )?;
    for row in stmt.query_map(params![note_item_id, note_item_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, Option<String>>(4)?,
            r.get::<_, Option<String>>(5)?,
            r.get::<_, Option<String>>(6)?,
            r.get::<_, Option<String>>(7)?,
            r.get::<_, Option<u32>>(8)?,
            r.get::<_, Option<u32>>(9)?,
        ))
    })? {
        let (src_id, space_id, title, _kind, _linked, strong, ed, osis, ch, v) = row?;
        out.push(RelatedStudyItem {
            kind: "note".into(),
            title: if title.is_empty() {
                "Untitled note".into()
            } else {
                title
            },
            space_id: Some(space_id),
            item_id: Some(src_id),
            highlight_id: None,
            edition_id: ed,
            osis_id: osis,
            chapter: ch,
            verse: v,
            strong_id: strong,
            deleted: false,
        });
    }
    Ok(out)
}