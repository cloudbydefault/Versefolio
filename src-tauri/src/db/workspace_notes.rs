use crate::db::workspace::{load_note_refs, new_id};
use crate::error::{AppError, AppResult};
use crate::models::{SpaceItemDetail, SpaceNoteRef};
use chrono::Utc;
use rusqlite::{params, Connection};

pub fn create_standalone_note(
    conn: &Connection,
    space_id: &str,
    title: &str,
) -> AppResult<SpaceItemDetail> {
    let item_id = new_id("si");
    let now = Utc::now().to_rfc3339();
    let max_order: i32 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM space_items WHERE space_id = ?1",
        params![space_id],
        |r| r.get(0),
    )?;
    let key = format!("note:{item_id}");
    conn.execute(
        "INSERT INTO space_items (
            id, space_id, sort_order, edition_id, note, created_at, capture_key,
            item_kind, title, body_markdown, updated_at
         ) VALUES (?1, ?2, ?3, 'note', NULL, ?4, ?5, 'note', ?6, '', ?4)",
        params![item_id, space_id, max_order + 1, now, key, title],
    )?;
    conn.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, space_id],
    )?;
    Ok(SpaceItemDetail {
        id: item_id,
        space_id: space_id.to_string(),
        sort_order: max_order + 1,
        edition_id: "note".into(),
        note: None,
        verses: vec![],
        tags: vec![],
        item_kind: "note".into(),
        lexical_strong: None,
        lexical_lemma: None,
        lexical_language: None,
        lexical_label: None,
        title: Some(title.to_string()),
        body_markdown: Some(String::new()),
        updated_at: Some(now),
        note_refs: vec![],
        reference_kind: None,
        reference_entity_id: None,
    })
}

pub fn update_standalone_note(
    conn: &Connection,
    item_id: &str,
    title: Option<&str>,
    body_markdown: Option<&str>,
    refs: Option<&[SpaceNoteRef]>,
) -> AppResult<SpaceItemDetail> {
    let kind: String = conn.query_row(
        "SELECT item_kind FROM space_items WHERE id = ?1",
        params![item_id],
        |r| r.get(0),
    )?;
    if kind != "note" {
        return Err(AppError::msg("Item is not a standalone note"));
    }
    let now = Utc::now().to_rfc3339();
    if let Some(t) = title {
        conn.execute(
            "UPDATE space_items SET title = ?1, updated_at = ?2 WHERE id = ?3",
            params![t, now, item_id],
        )?;
    }
    if let Some(body) = body_markdown {
        conn.execute(
            "UPDATE space_items SET body_markdown = ?1, updated_at = ?2 WHERE id = ?3",
            params![body, now, item_id],
        )?;
    }
    if let Some(rlist) = refs {
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM space_note_refs WHERE note_item_id = ?1",
            params![item_id],
        )?;
        for (idx, r) in rlist.iter().enumerate() {
            tx.execute(
                "INSERT INTO space_note_refs (
                    note_item_id, ref_kind, edition_id, osis_id, chapter, verse, strong_id, linked_item_id, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    item_id,
                    r.ref_kind,
                    r.edition_id,
                    r.osis_id,
                    r.chapter,
                    r.verse,
                    r.strong_id,
                    r.linked_item_id,
                    idx as i32
                ],
            )?;
        }
        tx.commit()?;
    }
    load_note_item(conn, item_id)
}

fn load_note_item(conn: &Connection, item_id: &str) -> AppResult<SpaceItemDetail> {
    let mut d = conn.query_row(
        "SELECT id, space_id, sort_order, edition_id, note, title, body_markdown, updated_at
         FROM space_items WHERE id = ?1 AND item_kind = 'note'",
        params![item_id],
        |row| {
            Ok(SpaceItemDetail {
                id: row.get(0)?,
                space_id: row.get(1)?,
                sort_order: row.get(2)?,
                edition_id: row.get(3)?,
                note: row.get(4)?,
                verses: vec![],
                tags: vec![],
                item_kind: "note".into(),
                lexical_strong: None,
                lexical_lemma: None,
                lexical_language: None,
                lexical_label: None,
                title: row.get(5)?,
                body_markdown: row.get(6)?,
                updated_at: row.get(7)?,
                note_refs: vec![],
                reference_kind: None,
                reference_entity_id: None,
            })
        },
    )?;
    d.tags = crate::db::workspace::load_item_tags(conn, item_id)?;
    d.note_refs = load_note_refs(conn, item_id)?;
    Ok(d)
}