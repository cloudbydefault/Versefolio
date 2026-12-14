use crate::db::workspace_hierarchy::collect_descendant_ids_for_search;
use crate::error::AppResult;
use crate::models::SpaceSearchHit;
use rusqlite::Connection;

pub fn search_space(
    conn: &Connection,
    space_id: &str,
    query: &str,
    include_descendants: bool,
) -> AppResult<Vec<SpaceSearchHit>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let needle = q.to_lowercase();
    let space_ids: Vec<String> = if include_descendants {
        let mut ids = collect_descendant_ids_for_search(conn, space_id)?;
        ids.push(space_id.to_string());
        ids
    } else {
        vec![space_id.to_string()]
    };
    let mut hits = Vec::new();
    for sid in &space_ids {
        let mut stmt = conn.prepare(
            "SELECT si.id, si.space_id, s.name, si.item_kind, COALESCE(si.title, ''), COALESCE(si.note, ''),
                    COALESCE(si.body_markdown, ''), COALESCE(si.lexical_strong, ''), COALESCE(si.lexical_lemma, ''),
                    COALESCE(si.lexical_label, '')
             FROM space_items si
             JOIN spaces s ON s.id = si.space_id
             WHERE si.space_id = ?1",
        )?;
        let rows = stmt.query_map([sid], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
            ))
        })?;
        for row in rows {
            let (id, sp_id, sname, kind, title, note, body, strong, lemma, label) = row?;
            let mut tag_blob = String::new();
            let mut tstmt = conn.prepare(
                "SELECT t.name FROM tags t JOIN space_item_tags sit ON sit.tag_id = t.id WHERE sit.space_item_id = ?1",
            )?;
            for t in tstmt.query_map([&id], |r| r.get::<_, String>(0))? {
                tag_blob.push(' ');
                tag_blob.push_str(&t?);
            }
            let hay = format!("{title} {note} {body} {strong} {lemma} {label} {tag_blob}").to_lowercase();
            if !hay.contains(&needle) {
                continue;
            }
            let display_title = if kind == "note" {
                if title.is_empty() { "Untitled note".into() } else { title }
            } else if kind == "lexical" {
                if !label.is_empty() {
                    label
                } else if !lemma.is_empty() {
                    lemma
                } else {
                    strong
                }
            } else {
                "Passage capture".into()
            };
            hits.push(SpaceSearchHit {
                space_id: sp_id,
                space_name: sname,
                item_id: Some(id),
                item_kind: kind,
                title: display_title,
                snippet: snippet_from(&note, &body, &needle),
                score: 1,
            });
        }
    }
    Ok(hits)
}

fn snippet_from(note: &str, body: &str, q: &str) -> String {
    let src = if !body.is_empty() { body } else { note };
    if src.is_empty() {
        return String::new();
    }
    let lower = src.to_lowercase();
    if let Some(pos) = lower.find(q) {
        let start = pos.saturating_sub(40);
        let end = (pos + q.len() + 40).min(src.len());
        return src[start..end].to_string();
    }
    src.chars().take(120).collect()
}