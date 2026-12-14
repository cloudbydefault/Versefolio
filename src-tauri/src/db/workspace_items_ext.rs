use crate::db::workspace::{
    add_space_item, capture_key, load_note_refs, new_id, restore_space_item,
};
use crate::error::{AppError, AppResult};
use crate::models::{SpaceItemDetail, VerseRef};
use chrono::Utc;
use rusqlite::{params, Connection};

pub fn reorder_space_items(conn: &Connection, space_id: &str, ordered_ids: &[String]) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    for (idx, id) in ordered_ids.iter().enumerate() {
        let n: i64 = tx.query_row(
            "SELECT COUNT(*) FROM space_items WHERE id = ?1 AND space_id = ?2",
            params![id, space_id],
            |r| r.get(0),
        )?;
        if n == 0 {
            return Err(AppError::msg("Item does not belong to this Space"));
        }
        tx.execute(
            "UPDATE space_items SET sort_order = ?1 WHERE id = ?2",
            params![idx as i32, id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn move_items_to_space(
    scripture: &Connection,
    workspace: &Connection,
    item_ids: &[String],
    dest_space_id: &str,
    mode: &str,
) -> AppResult<Vec<SpaceItemDetail>> {
    let mut out = Vec::new();
    for id in item_ids {
        out.push(match mode {
            "copy" => copy_item_to_space(scripture, workspace, id, dest_space_id)?,
            _ => move_item_to_space(workspace, id, dest_space_id)?,
        });
    }
    Ok(out)
}

fn move_item_to_space(
    workspace: &Connection,
    item_id: &str,
    dest_space_id: &str,
) -> AppResult<SpaceItemDetail> {
    let (space_id, kind): (String, String) = workspace.query_row(
        "SELECT space_id, item_kind FROM space_items WHERE id = ?1",
        params![item_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if space_id == dest_space_id {
        return Err(AppError::msg("Item is already in this Space"));
    }
  if kind != "note" {
        let key: String = workspace.query_row(
            "SELECT capture_key FROM space_items WHERE id = ?1",
            params![item_id],
            |r| r.get(0),
        )?;
        if duplicate_capture(workspace, dest_space_id, &key)? {
            return Err(AppError::msg(
                "An equivalent capture already exists in the destination Space",
            ));
        }
    }
    let max_order: i32 = workspace.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM space_items WHERE space_id = ?1",
        params![dest_space_id],
        |r| r.get(0),
    )?;
    let now = Utc::now().to_rfc3339();
    workspace.execute(
        "UPDATE space_items SET space_id = ?1, sort_order = ?2, updated_at = ?3 WHERE id = ?4",
        params![dest_space_id, max_order + 1, now, item_id],
    )?;
    workspace.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, dest_space_id],
    )?;
    load_item_brief(workspace, item_id)
}

fn duplicate_capture(conn: &Connection, space_id: &str, key: &str) -> AppResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM space_items WHERE space_id = ?1 AND capture_key = ?2",
        params![space_id, key],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

fn copy_item_to_space(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
    dest_space_id: &str,
) -> AppResult<SpaceItemDetail> {
    let detail = crate::db::workspace::get_space_item(scripture, workspace, item_id)?;
    if detail.item_kind == "passage" {
        let refs: Vec<VerseRef> = detail
            .verses
            .iter()
            .map(|v| VerseRef {
                edition_id: v.edition_id.clone(),
                osis_id: v.osis_id.clone(),
                chapter: v.chapter,
                verse: v.verse,
            })
            .collect();
        let mut copied = add_space_item(scripture, workspace, dest_space_id, &refs, detail.note.as_deref())?;
        if !detail.tags.is_empty() {
            crate::db::workspace::set_item_tags(workspace, &copied.id, &detail.tags)?;
        }
        copied.tags = detail.tags;
        return Ok(copied);
    }
    if detail.item_kind == "lexical" {
        let strong = detail.lexical_strong.clone().unwrap_or_default();
        let mut copied = crate::db::workspace::add_space_lexical_item(
            workspace,
            dest_space_id,
            &strong,
            detail.lexical_lemma.as_deref(),
            detail.lexical_language.as_deref(),
            detail.lexical_label.as_deref(),
            detail.note.as_deref(),
        )?;
        if !detail.tags.is_empty() {
            crate::db::workspace::set_item_tags(workspace, &copied.id, &detail.tags)?;
        }
        copied.tags = detail.tags;
        return Ok(copied);
    }
    if detail.item_kind == "note" {
        let title = detail.title.clone().unwrap_or_else(|| "Note".into());
        let body = detail.body_markdown.clone().unwrap_or_default();
        let new_id = new_id("si");
        let now = Utc::now().to_rfc3339();
        let max_order: i32 = workspace.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM space_items WHERE space_id = ?1",
            params![dest_space_id],
            |r| r.get(0),
        )?;
        let key = format!("note:{new_id}");
        workspace.execute(
            "INSERT INTO space_items (
                id, space_id, sort_order, edition_id, note, created_at, capture_key,
                item_kind, title, body_markdown, updated_at
             ) VALUES (?1, ?2, ?3, 'note', NULL, ?4, ?5, 'note', ?6, ?7, ?4)",
            params![new_id, dest_space_id, max_order + 1, now, key, title, body],
        )?;
        for (idx, r) in detail.note_refs.iter().enumerate() {
            workspace.execute(
                "INSERT INTO space_note_refs (
                    note_item_id, ref_kind, edition_id, osis_id, chapter, verse, strong_id, linked_item_id, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    new_id,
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
        if !detail.tags.is_empty() {
            crate::db::workspace::set_item_tags(workspace, &new_id, &detail.tags)?;
        }
        return load_item_brief(workspace, &new_id);
    }
    Err(AppError::msg("Unsupported item kind for copy"))
}

fn load_item_brief(conn: &Connection, item_id: &str) -> AppResult<SpaceItemDetail> {
    let mut detail = conn.query_row(
        "SELECT id, space_id, sort_order, edition_id, note, item_kind, lexical_strong, lexical_lemma,
                lexical_language, lexical_label, title, body_markdown, updated_at
         FROM space_items WHERE id = ?1",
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
                item_kind: row.get(5)?,
                lexical_strong: row.get(6)?,
                lexical_lemma: row.get(7)?,
                lexical_language: row.get(8)?,
                lexical_label: row.get(9)?,
                title: row.get(10)?,
                body_markdown: row.get(11)?,
                updated_at: row.get(12)?,
                note_refs: vec![],
            })
        },
    )?;
    detail.tags = crate::db::workspace::load_item_tags(conn, item_id)?;
    if detail.item_kind == "note" {
        detail.note_refs = load_note_refs(conn, item_id)?;
    }
    Ok(detail)
}

pub fn bulk_set_item_tags(conn: &Connection, item_ids: &[String], tags: &[String]) -> AppResult<()> {
    for id in item_ids {
        crate::db::workspace::set_item_tags(conn, id, tags)?;
    }
    Ok(())
}

pub fn item_capture_key_from_detail(item: &SpaceItemDetail) -> String {
    if item.item_kind == "lexical" {
        format!("lexical:{}", item.lexical_strong.clone().unwrap_or_default())
    } else if item.item_kind == "note" {
        format!("note:{}", item.id)
    } else {
        let refs: Vec<VerseRef> = item
            .verses
            .iter()
            .map(|v| VerseRef {
                edition_id: v.edition_id.clone(),
                osis_id: v.osis_id.clone(),
                chapter: v.chapter,
                verse: v.verse,
            })
            .collect();
        capture_key(&refs)
    }
}

pub fn restore_copied_item(
    scripture: &Connection,
    workspace: &Connection,
    item: &SpaceItemDetail,
) -> AppResult<()> {
    restore_space_item(scripture, workspace, item)
}