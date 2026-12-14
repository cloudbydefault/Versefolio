use crate::db::workspace::{delete_space, new_id, SpaceRow};
use crate::error::{AppError, AppResult};
use crate::models::{SpaceDeletePlan, SpaceSummary};
use chrono::Utc;
use rusqlite::{params, Connection};
use std::collections::HashSet;

pub fn create_child_space(
    conn: &Connection,
    parent_id: &str,
    name: &str,
    description: Option<&str>,
) -> AppResult<SpaceSummary> {
    if !space_exists(conn, parent_id)? {
        return Err(AppError::msg("Parent Space not found"));
    }
    let id = new_id("sp");
    let now = Utc::now().to_rfc3339();
    let sort_order = next_sibling_order(conn, Some(parent_id))?;
    conn.execute(
        "INSERT INTO spaces (id, name, note, description, parent_id, sort_order, is_expanded, created_at, updated_at)
         VALUES (?1, ?2, NULL, ?3, ?4, ?5, 1, ?6, ?6)",
        params![id, name, description, parent_id, sort_order, now],
    )?;
    load_space_summary(conn, &id)
}

pub fn space_exists(conn: &Connection, id: &str) -> AppResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM spaces WHERE id = ?1",
        params![id],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

fn next_sibling_order(conn: &Connection, parent_id: Option<&str>) -> AppResult<i32> {
    let max: i32 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM spaces WHERE
         (parent_id IS NULL AND ?1 IS NULL) OR parent_id = ?1",
        params![parent_id],
        |r| r.get(0),
    )?;
    Ok(max + 1)
}

pub fn load_space_summary(conn: &Connection, id: &str) -> AppResult<SpaceSummary> {
    let row = conn.query_row(
        "SELECT id, name, note, description, parent_id, icon, color, sort_order, is_expanded,
                created_at, updated_at
         FROM spaces WHERE id = ?1",
        params![id],
        SpaceRow::from_row,
    )?;
    row.into_summary(conn)
}

pub fn move_space(
    conn: &Connection,
    space_id: &str,
    new_parent: Option<&str>,
    new_sort_order: Option<i32>,
) -> AppResult<()> {
    if let Some(pid) = new_parent {
        if pid == space_id {
            return Err(AppError::msg("A Space cannot be its own parent"));
        }
        if !space_exists(conn, pid)? {
            return Err(AppError::msg("Parent Space not found"));
        }
        if is_descendant(conn, space_id, pid)? {
            return Err(AppError::msg("Cannot move a Space into its descendant"));
        }
    }
    let sort_order = match new_sort_order {
        Some(o) => o,
        None => next_sibling_order(conn, new_parent)?,
    };
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE spaces SET parent_id = ?1, sort_order = ?2, updated_at = ?3 WHERE id = ?4",
        params![new_parent, sort_order, now, space_id],
    )?;
    Ok(())
}

pub fn is_descendant(conn: &Connection, ancestor_id: &str, candidate_id: &str) -> AppResult<bool> {
    let mut current = Some(candidate_id.to_string());
    let mut seen = HashSet::new();
    while let Some(id) = current {
        if id == ancestor_id {
            return Ok(true);
        }
        if !seen.insert(id.clone()) {
            return Err(AppError::msg("Space hierarchy cycle detected"));
        }
        current = conn
            .query_row(
                "SELECT parent_id FROM spaces WHERE id = ?1",
                params![id],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
    }
    Ok(false)
}

pub fn reorder_sibling_spaces(conn: &Connection, ordered_ids: &[String]) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    for (idx, id) in ordered_ids.iter().enumerate() {
        tx.execute(
            "UPDATE spaces SET sort_order = ?1, updated_at = ?2 WHERE id = ?3",
            params![idx as i32, Utc::now().to_rfc3339(), id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn set_space_expanded(conn: &Connection, space_id: &str, expanded: bool) -> AppResult<()> {
    conn.execute(
        "UPDATE spaces SET is_expanded = ?1 WHERE id = ?2",
        params![if expanded { 1 } else { 0 }, space_id],
    )?;
    Ok(())
}

pub fn update_space_meta(
    conn: &Connection,
    space_id: &str,
    name: Option<&str>,
    note: Option<Option<&str>>,
    description: Option<Option<&str>>,
    icon: Option<Option<&str>>,
    color: Option<Option<&str>>,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    if let Some(n) = name {
        conn.execute(
            "UPDATE spaces SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![n, now, space_id],
        )?;
    }
    if let Some(n) = note {
        conn.execute(
            "UPDATE spaces SET note = ?1, updated_at = ?2 WHERE id = ?3",
            params![n, now, space_id],
        )?;
    }
    if let Some(d) = description {
        conn.execute(
            "UPDATE spaces SET description = ?1, updated_at = ?2 WHERE id = ?3",
            params![d, now, space_id],
        )?;
    }
    if let Some(i) = icon {
        conn.execute(
            "UPDATE spaces SET icon = ?1, updated_at = ?2 WHERE id = ?3",
            params![i, now, space_id],
        )?;
    }
    if let Some(c) = color {
        conn.execute(
            "UPDATE spaces SET color = ?1, updated_at = ?2 WHERE id = ?3",
            params![c, now, space_id],
        )?;
    }
    Ok(())
}

pub fn space_delete_plan(conn: &Connection, space_id: &str) -> AppResult<SpaceDeletePlan> {
    let child_count: u64 = conn.query_row(
        "SELECT COUNT(*) FROM spaces WHERE parent_id = ?1",
        params![space_id],
        |r| r.get(0),
    )?;
    let item_count: u64 = conn.query_row(
        "SELECT COUNT(*) FROM space_items WHERE space_id = ?1",
        params![space_id],
        |r| r.get(0),
    )?;
    let descendants = collect_descendant_ids(conn, space_id)?;
    let descendant_space_count = descendants.len() as u64;
    let mut descendant_item_count = item_count;
    for id in &descendants {
        let n: u64 = conn.query_row(
            "SELECT COUNT(*) FROM space_items WHERE space_id = ?1",
            params![id],
            |r| r.get(0),
        )?;
        descendant_item_count += n;
    }
    Ok(SpaceDeletePlan {
        space_id: space_id.to_string(),
        child_count,
        item_count,
        descendant_space_count,
        descendant_item_count,
    })
}

pub fn delete_space_with_strategy(
    conn: &Connection,
    space_id: &str,
    strategy: &str,
    move_items_to: Option<&str>,
) -> AppResult<()> {
    let plan = space_delete_plan(conn, space_id)?;
    match strategy {
        "promote_children" => {
            let parent: Option<String> = conn.query_row(
                "SELECT parent_id FROM spaces WHERE id = ?1",
                params![space_id],
                |r| r.get(0),
            )?;
            let tx = conn.unchecked_transaction()?;
            tx.execute(
                "UPDATE spaces SET parent_id = ?1 WHERE parent_id = ?2",
                params![parent, space_id],
            )?;
            if plan.item_count > 0 {
                let dest = move_items_to.ok_or_else(|| {
                    AppError::msg("Destination Space required to preserve captures")
                })?;
                if !space_exists(&tx, dest)? || dest == space_id {
                    return Err(AppError::msg("Invalid destination Space"));
                }
                tx.execute(
                    "UPDATE space_items SET space_id = ?1 WHERE space_id = ?2",
                    params![dest, space_id],
                )?;
            }
            tx.execute("DELETE FROM spaces WHERE id = ?1", params![space_id])?;
            tx.commit()?;
        }
        "require_empty" => {
            if plan.child_count > 0 || plan.item_count > 0 {
                return Err(AppError::msg(
                    "Space is not empty; move contents or choose another delete strategy",
                ));
            }
            delete_space(conn, space_id)?;
        }
        "delete_cascade" => {
            let descendants = collect_descendant_ids(conn, space_id)?;
            let tx = conn.unchecked_transaction()?;
            for id in descendants.into_iter().rev() {
                tx.execute("DELETE FROM spaces WHERE id = ?1", params![id])?;
            }
            tx.execute("DELETE FROM spaces WHERE id = ?1", params![space_id])?;
            tx.commit()?;
        }
        other => return Err(AppError::msg(format!("Unknown delete strategy: {other}"))),
    }
    Ok(())
}

pub fn collect_descendant_ids_for_search(conn: &Connection, root: &str) -> AppResult<Vec<String>> {
    collect_descendant_ids(conn, root)
}

fn collect_descendant_ids(conn: &Connection, root: &str) -> AppResult<Vec<String>> {
    let mut all = Vec::new();
    let mut stack = vec![root.to_string()];
    while let Some(id) = stack.pop() {
        let mut stmt = conn.prepare("SELECT id FROM spaces WHERE parent_id = ?1")?;
        let kids: Vec<String> = stmt
            .query_map(params![id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        for k in &kids {
            all.push(k.clone());
            stack.push(k.clone());
        }
    }
    Ok(all)
}

pub fn list_child_spaces(conn: &Connection, parent_id: Option<&str>) -> AppResult<Vec<SpaceSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, note, description, parent_id, icon, color, sort_order, is_expanded,
                created_at, updated_at
         FROM spaces
         WHERE (parent_id IS NULL AND ?1 IS NULL) OR parent_id = ?1
         ORDER BY sort_order, name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map(params![parent_id], SpaceRow::from_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?.into_summary(conn)?);
    }
    Ok(out)
}

pub fn breadcrumb_path(conn: &Connection, space_id: &str) -> AppResult<Vec<SpaceSummary>> {
    let mut chain = Vec::new();
    let mut current = Some(space_id.to_string());
    let mut seen = HashSet::new();
    while let Some(id) = current {
        if !seen.insert(id.clone()) {
            break;
        }
        let summary = load_space_summary(conn, &id)?;
        current = summary.parent_id.clone();
        chain.push(summary);
    }
    chain.reverse();
    Ok(chain)
}

use rusqlite::OptionalExtension;