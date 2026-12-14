use crate::db::workspace::{get_space_item, list_spaces};
use crate::db::workspace_hierarchy::breadcrumb_path;
use crate::error::AppResult;
use crate::models::KnowledgeSearchHit;
use rusqlite::{params, Connection};

pub fn rebuild_knowledge_index(workspace: &Connection, scripture: &Connection) -> AppResult<()> {
    workspace.execute("DELETE FROM workspace_knowledge_docs", [])?;
    let spaces = list_spaces(workspace)?;
    for sp in &spaces {
        upsert_space_doc(workspace, &sp.id)?;
    }
    let mut stmt = workspace.prepare(
        "SELECT id FROM space_items ORDER BY space_id, sort_order",
    )?;
    let ids: Vec<String> = stmt
        .query_map([], |r| r.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    for id in ids {
        let _ = upsert_item_doc(workspace, scripture, &id);
    }
    let mut hstmt = workspace.prepare(
        "SELECT id FROM verse_highlights ORDER BY updated_at DESC",
    )?;
    let hids: Vec<String> = hstmt
        .query_map([], |r| r.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    for id in hids {
        let _ = upsert_highlight_doc(workspace, &id);
    }
    workspace.execute(
        "INSERT INTO workspace_knowledge_fts(workspace_knowledge_fts) VALUES('rebuild')",
        [],
    )?;
    Ok(())
}

pub fn upsert_space_doc(workspace: &Connection, space_id: &str) -> AppResult<()> {
    let row: Option<(String, String, Option<String>)> = workspace
        .query_row(
            "SELECT name, COALESCE(description, ''), COALESCE(note, '') FROM spaces WHERE id = ?1",
            [space_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2).ok())),
        )
        .ok();
    let Some((name, desc, note)) = row else {
        remove_doc(workspace, &format!("space:{space_id}"))?;
        return Ok(());
    };
    let mut tags = String::new();
    let mut tstmt = workspace.prepare(
        "SELECT t.name FROM tags t JOIN space_tags st ON st.tag_id = t.id WHERE st.space_id = ?1",
    )?;
    for t in tstmt.query_map([space_id], |r| r.get::<_, String>(0))? {
        tags.push(' ');
        tags.push_str(&t?);
    }
    let note = note.unwrap_or_default();
    let body = format!("{desc} {note}");
    let breadcrumb = breadcrumb_label(workspace, space_id)?;
    let title = if breadcrumb.is_empty() {
        name
    } else {
        format!("{breadcrumb} › {name}")
    };
    write_doc(
        workspace,
        &format!("space:{space_id}"),
        "space",
        Some(space_id),
        None,
        &title,
        &body,
        tags.trim(),
        "",
    )
}

pub fn upsert_item_doc(
    workspace: &Connection,
    scripture: &Connection,
    item_id: &str,
) -> AppResult<()> {
    let detail = match get_space_item(scripture, workspace, item_id) {
        Ok(d) => d,
        Err(_) => {
            remove_doc(workspace, &format!("item:{item_id}"))?;
            return Ok(());
        }
    };
    let doc_key = format!("item:{}", detail.id);
    let mut tags = detail.tags.join(" ");
    let mut ref_label = String::new();
    let mut body = String::new();
    let title = match detail.item_kind.as_str() {
        "note" => {
            let t = detail.title.clone().unwrap_or_default();
            if !t.is_empty() {
                body.push_str(&detail.body_markdown.clone().unwrap_or_default());
                body.push(' ');
                body.push_str(&detail.note.clone().unwrap_or_default());
            } else {
                body = format!(
                    "{} {}",
                    detail.body_markdown.clone().unwrap_or_default(),
                    detail.note.clone().unwrap_or_default()
                );
            }
            if t.is_empty() {
                "Untitled note".to_string()
            } else {
                t
            }
        }
        "lexical" => {
            ref_label = detail
                .lexical_strong
                .clone()
                .unwrap_or_default();
            body = format!(
                "{} {} {} {}",
                detail.lexical_lemma.clone().unwrap_or_default(),
                detail.lexical_label.clone().unwrap_or_default(),
                detail.note.clone().unwrap_or_default(),
                ref_label
            );
            if let Some(l) = &detail.lexical_label {
                if !l.is_empty() {
                    l.clone()
                } else {
                    ref_label.clone()
                }
            } else {
                ref_label.clone()
            }
        }
        "person" | "place" | "event" => {
            let t = detail
                .title
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| detail.item_kind.clone());
            ref_label = detail.reference_entity_id.clone().unwrap_or_default();
            body = format!("{} {}", t, detail.note.clone().unwrap_or_default());
            t
        }
        _ => {
            for v in &detail.verses {
                ref_label.push_str(&format!(
                    "{} {}:{} ",
                    v.book_name, v.chapter, v.verse
                ));
                body.push_str(&v.display_text);
                body.push(' ');
            }
            body.push_str(&detail.note.clone().unwrap_or_default());
            "Passage capture".to_string()
        }
    };
    for r in &detail.note_refs {
        if let Some(s) = &r.strong_id {
            body.push(' ');
            body.push_str(s);
        }
        if let (Some(o), Some(ch), Some(v)) = (&r.osis_id, r.chapter, r.verse) {
            body.push(' ');
            body.push_str(&format!("{o} {ch}:{v}"));
        }
    }
    let breadcrumb = breadcrumb_label(workspace, &detail.space_id)?;
    let display_title = if breadcrumb.is_empty() {
        title
    } else {
        format!("{breadcrumb} › {title}")
    };
    write_doc(
        workspace,
        &doc_key,
        &detail.item_kind,
        Some(&detail.space_id),
        Some(&detail.id),
        &display_title,
        &body,
        tags.trim(),
        ref_label.trim(),
    )
}

pub fn upsert_highlight_doc(workspace: &Connection, highlight_id: &str) -> AppResult<()> {
    let row: Option<(String, String, i64, i64, String)> = workspace
        .query_row(
            "SELECT edition_id, osis_id, chapter, verse, color FROM verse_highlights WHERE id = ?1",
            [highlight_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .ok();
    let Some((ed, osis, ch, v, color)) = row else {
        remove_doc(workspace, &format!("highlight:{highlight_id}"))?;
        return Ok(());
    };
    let ref_label = format!("{osis} {ch}:{v} {ed}");
    let title = format!("Highlight · {ref_label}");
    write_doc(
        workspace,
        &format!("highlight:{highlight_id}"),
        "highlight",
        None,
        None,
        &title,
        &color,
        "",
        &ref_label,
    )
}

pub fn remove_doc(workspace: &Connection, doc_key: &str) -> AppResult<()> {
    workspace.execute(
        "DELETE FROM workspace_knowledge_docs WHERE doc_key = ?1",
        [doc_key],
    )?;
    Ok(())
}

fn write_doc(
    workspace: &Connection,
    doc_key: &str,
    doc_type: &str,
    space_id: Option<&str>,
    item_id: Option<&str>,
    title: &str,
    body: &str,
    tags: &str,
    ref_label: &str,
) -> AppResult<()> {
    let updated_at = chrono::Utc::now().to_rfc3339();
    workspace.execute(
        "INSERT INTO workspace_knowledge_docs (doc_key, doc_type, space_id, item_id, title, body, tags, ref_label, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(doc_key) DO UPDATE SET
           doc_type = excluded.doc_type,
           space_id = excluded.space_id,
           item_id = excluded.item_id,
           title = excluded.title,
           body = excluded.body,
           tags = excluded.tags,
           ref_label = excluded.ref_label,
           updated_at = excluded.updated_at",
        params![
            doc_key,
            doc_type,
            space_id,
            item_id,
            title,
            body,
            tags,
            ref_label,
            updated_at
        ],
    )?;
    Ok(())
}

fn breadcrumb_label(workspace: &Connection, space_id: &str) -> AppResult<String> {
    let chain = breadcrumb_path(workspace, space_id)?;
    if chain.is_empty() {
        return Ok(String::new());
    }
    Ok(chain
        .iter()
        .map(|s| s.name.as_str())
        .collect::<Vec<_>>()
        .join(" › "))
}

pub fn search_knowledge(
    workspace: &Connection,
    query: &str,
    space_filter: Option<&str>,
    doc_types: Option<&[String]>,
    sort: &str,
    limit: u32,
) -> AppResult<Vec<KnowledgeSearchHit>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let fts_q = build_fts_query(q);
    let fetch_lim = (limit.max(1).min(200) * 4) as i64;
    let order = if sort == "modified" {
        "ORDER BY d.updated_at DESC"
    } else {
        "ORDER BY rank"
    };
    let sql = format!(
        "SELECT d.doc_key, d.doc_type, d.space_id, d.item_id, d.title, d.body, d.tags, d.ref_label, d.updated_at,
                snippet(workspace_knowledge_fts, 5, char(60), char(60), '…', 24) AS snip,
                bm25(workspace_knowledge_fts) AS rank
         FROM workspace_knowledge_fts f
         JOIN workspace_knowledge_docs d ON d.rowid = f.rowid
         WHERE workspace_knowledge_fts MATCH ?1
         {order}
         LIMIT ?2"
    );
    let mut stmt = workspace.prepare(&sql)?;
    let rows = stmt.query_map(params![fts_q, fetch_lim], map_hit)?;
    let mut out: Vec<KnowledgeSearchHit> = rows.collect::<Result<Vec<_>, _>>()?;

    if let Some(sid) = space_filter {
        let mut filter_space_ids =
            crate::db::workspace_hierarchy::collect_descendant_ids_for_search(workspace, sid)?;
        filter_space_ids.push(sid.to_string());
        out.retain(|h| {
            h.space_id
                .as_ref()
                .map(|s| filter_space_ids.iter().any(|id| id == s))
                .unwrap_or(h.doc_type == "highlight")
        });
    }
    if let Some(types) = doc_types {
        if !types.is_empty() {
            out.retain(|h| types.iter().any(|t| t == &h.doc_type));
        }
    }
    out.truncate(limit.max(1).min(200) as usize);
    Ok(out)
}

fn map_hit(row: &rusqlite::Row<'_>) -> rusqlite::Result<KnowledgeSearchHit> {
    Ok(KnowledgeSearchHit {
        doc_key: row.get(0)?,
        doc_type: row.get(1)?,
        space_id: row.get(2)?,
        item_id: row.get(3)?,
        title: row.get(4)?,
        snippet: row.get(9)?,
        ref_label: row.get(7)?,
        updated_at: row.get(8)?,
        score: row.get::<_, f64>(10)?,
    })
}

fn build_fts_query(raw: &str) -> String {
    if raw.starts_with('"') && raw.ends_with('"') && raw.len() > 2 {
        return raw
            .chars()
            .map(|c| if c == '"' { ' ' } else { c })
            .collect::<String>()
            .split_whitespace()
            .map(escape_fts_token)
            .collect::<Vec<_>>()
            .join(" ");
    }
    raw.split_whitespace()
        .map(|t| format!("{}*", escape_fts_token(t)))
        .collect::<Vec<_>>()
        .join(" AND ")
}

fn escape_fts_token(t: &str) -> String {
    let cleaned: String = t
        .chars()
        .filter(|c| !matches!(c, '"' | '*' | ':' | '(' | ')' | '^'))
        .collect();
    if cleaned.is_empty() {
        "\"\"".to_string()
    } else {
        cleaned
    }
}

pub fn pick_objects(
    workspace: &Connection,
    query: &str,
    limit: u32,
) -> AppResult<Vec<crate::models::KnowledgeObjectPick>> {
    let hits = search_knowledge(workspace, query, None, None, "relevance", limit)?;
    Ok(hits
        .into_iter()
        .map(|h| crate::models::KnowledgeObjectPick {
            doc_key: h.doc_key,
            object_kind: h.doc_type,
            title: h.title,
            space_id: h.space_id,
            item_id: h.item_id,
            ref_label: h.ref_label,
        })
        .collect())
}

pub fn knowledge_index_empty(workspace: &Connection) -> AppResult<bool> {
    let n: i64 = workspace.query_row(
        "SELECT COUNT(*) FROM workspace_knowledge_docs",
        [],
        |r| r.get(0),
    )?;
    Ok(n == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::scripture::{migrate_scripture, seed_demo_corpus};
    use crate::db::workspace::{create_space, migrate_workspace};
    use crate::db::workspace_notes::{create_standalone_note, update_standalone_note};
    use rusqlite::Connection;

    #[test]
    fn knowledge_index_finds_note_body() {
        let scripture = Connection::open_in_memory().unwrap();
        migrate_scripture(&scripture).unwrap();
        seed_demo_corpus(&scripture).unwrap();
        let workspace = Connection::open_in_memory().unwrap();
        migrate_workspace(&workspace).unwrap();
        let sp = create_space(&workspace, "Studies", None).unwrap();
        let note = create_standalone_note(&workspace, &sp.id, "Mémo grâce").unwrap();
        update_standalone_note(
            &workspace,
            &note.id,
            None,
            Some("La grâce abonde pour chaque jour."),
            None,
        )
        .unwrap();
        rebuild_knowledge_index(&workspace, &scripture).unwrap();
        let hits = search_knowledge(&workspace, "grâce", None, None, "relevance", 20).unwrap();
        assert!(hits.iter().any(|h| h.item_id.as_deref() == Some(note.id.as_str())));
        update_after_note(&workspace, &scripture, &note.id).unwrap();
        let hits2 = search_knowledge(&workspace, "abonde", None, None, "relevance", 20).unwrap();
        assert!(!hits2.is_empty());
    }

    fn update_after_note(workspace: &Connection, scripture: &Connection, item_id: &str) -> AppResult<()> {
        upsert_item_doc(workspace, scripture, item_id)
    }
}