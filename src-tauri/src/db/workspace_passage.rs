use crate::db::workspace::{
    capture_key, get_space_item, load_item_tags, restore_space_item,
};
use crate::error::{AppError, AppResult};
use crate::models::{PassageMutationUndo, SpaceItemDetail, VerseRef};
use chrono::Utc;
use rusqlite::{params, Connection};

pub fn verse_refs_from_item(item: &SpaceItemDetail) -> Vec<VerseRef> {
    item.verses
        .iter()
        .map(|v| VerseRef {
            edition_id: v.edition_id.clone(),
            osis_id: v.osis_id.clone(),
            chapter: v.chapter,
            verse: v.verse,
        })
        .collect()
}

pub fn merge_verse_refs(existing: &[VerseRef], adding: &[VerseRef]) -> AppResult<Vec<VerseRef>> {
    if adding.is_empty() {
        return Err(AppError::msg("No verses to add"));
    }
    let edition = adding[0].edition_id.clone();
    if adding.iter().any(|r| r.edition_id != edition) {
        return Err(AppError::msg(
            "All verses must share the same Bible edition",
        ));
    }
    if !existing.is_empty() {
        let base = &existing[0];
        if existing.iter().any(|r| r.edition_id != edition) {
            return Err(AppError::msg("Edition mismatch"));
        }
        if adding.iter().any(|r| r.osis_id != base.osis_id || r.chapter != base.chapter) {
            return Err(AppError::msg(
                "Passage verses must stay within the same book chapter",
            ));
        }
        if existing.iter().any(|r| r.osis_id != base.osis_id || r.chapter != base.chapter) {
            return Err(AppError::msg(
                "Existing passage spans multiple chapters; cannot extend automatically",
            ));
        }
    }
    let mut merged: Vec<VerseRef> = existing.to_vec();
    merged.extend_from_slice(adding);
    dedupe_sort_refs(&mut merged);
    Ok(merged)
}

fn dedupe_sort_refs(refs: &mut Vec<VerseRef>) {
    refs.sort_by(|a, b| {
        (
            &a.osis_id,
            a.chapter,
            a.verse,
            &a.edition_id,
        )
            .cmp(&(&b.osis_id, b.chapter, b.verse, &b.edition_id))
    });
    refs.dedup_by(|a, b| {
        a.osis_id == b.osis_id
            && a.chapter == b.chapter
            && a.verse == b.verse
            && a.edition_id == b.edition_id
    });
}

pub fn refs_adjacent_or_overlapping(existing: &[VerseRef], adding: &[VerseRef]) -> bool {
    if existing.is_empty() || adding.is_empty() {
        return false;
    }
    if existing[0].edition_id != adding[0].edition_id {
        return false;
    }
    if existing[0].osis_id != adding[0].osis_id || existing[0].chapter != adding[0].chapter {
        return false;
    }
    let ex: Vec<u32> = existing.iter().map(|r| r.verse).collect();
    let ad: Vec<u32> = adding.iter().map(|r| r.verse).collect();
    let ex_min = *ex.iter().min().unwrap();
    let ex_max = *ex.iter().max().unwrap();
    let ad_min = *ad.iter().min().unwrap();
    let ad_max = *ad.iter().max().unwrap();
    if ad_min <= ex_max && ad_max >= ex_min {
        return true;
    }
    ad_min == ex_max + 1 || ex_min == ad_max + 1
}

fn snapshot_passage_item(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
) -> AppResult<SpaceItemDetail> {
    get_space_item(scripture, workspace, item_id)
}

fn delete_item_row(workspace: &Connection, item_id: &str) -> AppResult<()> {
    workspace.execute("DELETE FROM space_items WHERE id = ?1", params![item_id])?;
    Ok(())
}

fn repoint_note_links(workspace: &Connection, from_ids: &[String], to_id: &str) -> AppResult<()> {
    for old in from_ids {
        workspace.execute(
            "UPDATE space_note_refs SET linked_item_id = ?1 WHERE linked_item_id = ?2",
            params![to_id, old],
        )?;
    }
    Ok(())
}

fn union_tags(workspace: &Connection, dest_id: &str, sources: &[&SpaceItemDetail]) -> AppResult<()> {
    let mut tags = load_item_tags(workspace, dest_id)?;
    for s in sources {
        for t in &s.tags {
            if !tags.contains(t) {
                tags.push(t.clone());
            }
        }
    }
    crate::db::workspace::set_item_tags(workspace, dest_id, &tags)?;
    Ok(())
}

fn merge_notes(primary: &Option<String>, others: &[Option<String>]) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(p) = primary {
        if !p.trim().is_empty() {
            parts.push(p.trim().to_string());
        }
    }
    for o in others {
        if let Some(t) = o {
            if !t.trim().is_empty() && !parts.iter().any(|x| x == t.trim()) {
                parts.push(t.trim().to_string());
            }
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n\n"))
    }
}

pub fn replace_passage_verses(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
    refs: &[VerseRef],
) -> AppResult<SpaceItemDetail> {
    if refs.is_empty() {
        return Err(AppError::msg("A passage must include at least one verse"));
    }
    let before = snapshot_passage_item(scripture, workspace, item_id)?;
    if before.item_kind != "passage" {
        return Err(AppError::msg("Item is not a Scripture passage"));
    }
    let edition = refs[0].edition_id.clone();
    if refs.iter().any(|r| r.edition_id != edition) {
        return Err(AppError::msg(
            "All verses in a capture must share the same edition",
        ));
    }
    if refs.iter().any(|r| r.edition_id != before.edition_id) {
        return Err(AppError::msg(
            "Cannot change the Bible edition of an existing passage",
        ));
    }
    let key = capture_key(refs);
    let dup: i64 = workspace.query_row(
        "SELECT COUNT(*) FROM space_items WHERE space_id = ?1 AND capture_key = ?2 AND id != ?3",
        params![before.space_id, key, item_id],
        |r| r.get(0),
    )?;
    if dup > 0 {
        return Err(AppError::msg(
            "An identical passage capture already exists in this Space",
        ));
    }
    let now = Utc::now().to_rfc3339();
    let tx = workspace.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM space_item_verses WHERE space_item_id = ?1",
        params![item_id],
    )?;
    for (idx, r) in refs.iter().enumerate() {
        tx.execute(
            "INSERT INTO space_item_verses (space_item_id, sort_order, edition_id, osis_id, chapter, verse)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                item_id,
                idx as i32,
                r.edition_id,
                r.osis_id,
                r.chapter,
                r.verse
            ],
        )?;
    }
    tx.execute(
        "UPDATE space_items SET capture_key = ?1, updated_at = ?2 WHERE id = ?3",
        params![key, now, item_id],
    )?;
    tx.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, before.space_id],
    )?;
    tx.commit()?;
    get_space_item(scripture, workspace, item_id)
}

pub fn extend_passage_item(
    scripture: &Connection,
    workspace: &Connection,
    item_id: &str,
    add_refs: &[VerseRef],
) -> AppResult<(SpaceItemDetail, PassageMutationUndo)> {
    let before = snapshot_passage_item(scripture, workspace, item_id)?;
    if before.item_kind != "passage" {
        return Err(AppError::msg("Item is not a Scripture passage"));
    }
    let existing = verse_refs_from_item(&before);
    let merged = merge_verse_refs(&existing, add_refs)?;
    let undo = PassageMutationUndo {
        space_id: before.space_id.clone(),
        items_before: vec![before.clone()],
    };
    let updated = replace_passage_verses(scripture, workspace, item_id, &merged)?;
    Ok((updated, undo))
}

pub fn merge_passage_items(
    scripture: &Connection,
    workspace: &Connection,
    primary_id: &str,
    other_ids: &[String],
) -> AppResult<(SpaceItemDetail, PassageMutationUndo)> {
    if other_ids.is_empty() {
        return Err(AppError::msg("Select passages to merge"));
    }
    let primary = snapshot_passage_item(scripture, workspace, primary_id)?;
    if primary.item_kind != "passage" {
        return Err(AppError::msg("Primary item is not a Scripture passage"));
    }
    let mut snapshots = vec![primary.clone()];
    let mut merged_refs = verse_refs_from_item(&primary);
    let mut note_sources: Vec<Option<String>> = vec![primary.note.clone()];

    for oid in other_ids {
        if oid == primary_id {
            continue;
        }
        let other = snapshot_passage_item(scripture, workspace, oid)?;
        if other.item_kind != "passage" {
            return Err(AppError::msg("Only Scripture passages can be merged"));
        }
        if other.edition_id != primary.edition_id {
            return Err(AppError::msg(
                "Cannot merge passages from different Bible editions",
            ));
        }
        if other.space_id != primary.space_id {
            return Err(AppError::msg("Passages must be in the same Space"));
        }
        let orefs = verse_refs_from_item(&other);
        if !oref_same_chapter(&merged_refs, &orefs) {
            return Err(AppError::msg(
                "Merged passages must be in the same book chapter for this release",
            ));
        }
        merged_refs = merge_verse_refs(&merged_refs, &orefs)?;
        note_sources.push(other.note.clone());
        snapshots.push(other);
    }

    let undo = PassageMutationUndo {
        space_id: primary.space_id.clone(),
        items_before: snapshots.clone(),
    };

    let merged_note = merge_notes(&primary.note, &note_sources[1..]);
    let now = Utc::now().to_rfc3339();
    let tx = workspace.unchecked_transaction()?;
    if let Some(n) = &merged_note {
        tx.execute(
            "UPDATE space_items SET note = ?1, updated_at = ?2 WHERE id = ?3",
            params![n, now, primary_id],
        )?;
    }
    tx.commit()?;

    replace_passage_verses(scripture, workspace, primary_id, &merged_refs)?;

    for oid in other_ids {
        if oid == primary_id {
            continue;
        }
        repoint_note_links(workspace, &[oid.clone()], primary_id)?;
        delete_item_row(workspace, oid)?;
    }
    for snap in snapshots.iter().filter(|s| s.id != primary_id) {
        union_tags(workspace, primary_id, &[snap])?;
    }

    let item = get_space_item(scripture, workspace, primary_id)?;
    Ok((item, undo))
}

fn oref_same_chapter(a: &[VerseRef], b: &[VerseRef]) -> bool {
    if a.is_empty() {
        return !b.is_empty();
    }
    if b.is_empty() {
        return true;
    }
    a[0].osis_id == b[0].osis_id && a[0].chapter == b[0].chapter
}

pub fn undo_passage_mutation(
    scripture: &Connection,
    workspace: &Connection,
    undo: &PassageMutationUndo,
) -> AppResult<()> {
    let tx = workspace.unchecked_transaction()?;
    for item in &undo.items_before {
        let _ = tx.execute("DELETE FROM space_items WHERE id = ?1", params![item.id]);
    }
    tx.commit()?;
    for item in &undo.items_before {
        restore_space_item(scripture, workspace, item)?;
    }
    Ok(())
}

pub fn load_passage_snapshots_for_undo(
    scripture: &Connection,
    workspace: &Connection,
    item_ids: &[String],
) -> AppResult<Vec<SpaceItemDetail>> {
    let mut out = Vec::new();
    for id in item_ids {
        out.push(snapshot_passage_item(scripture, workspace, id)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_keeps_gaps() {
        let a = vec![VerseRef {
            edition_id: "LSG1910".into(),
            osis_id: "2Kgs".into(),
            chapter: 6,
            verse: 8,
        }];
        let b = vec![
            VerseRef {
                edition_id: "LSG1910".into(),
                osis_id: "2Kgs".into(),
                chapter: 6,
                verse: 16,
            },
            VerseRef {
                edition_id: "LSG1910".into(),
                osis_id: "2Kgs".into(),
                chapter: 6,
                verse: 17,
            },
        ];
        let merged = merge_verse_refs(&a, &b).unwrap();
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0].verse, 8);
        assert_eq!(merged[2].verse, 17);
    }

    #[test]
    fn adjacent_detection() {
        let ex = vec![VerseRef {
            edition_id: "LSG".into(),
            osis_id: "2Kgs".into(),
            chapter: 6,
            verse: 8,
        }];
        let add = vec![VerseRef {
            edition_id: "LSG".into(),
            osis_id: "2Kgs".into(),
            chapter: 6,
            verse: 9,
        }];
        assert!(refs_adjacent_or_overlapping(&ex, &add));
    }
}