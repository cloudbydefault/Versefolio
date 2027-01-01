use crate::db::workspace::list_spaces;
use crate::db::workspace_hierarchy::{collect_descendant_ids_for_search, load_space_summary};
use crate::db::workspace_highlights::list_highlights;
use crate::db::workspace_prayer::{get_prayer_card, list_prayer_cards, prayer_card_count};
use crate::db::workspace_prayer_themes::list_prayer_custom_themes;
use crate::models::PrayerCardFilter;
use crate::error::{AppError, AppResult};
use crate::models::{WorkspaceExportPreview, WorkspaceExportResult};
use rusqlite::Connection;
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub fn export_preview(
    workspace: &Connection,
    destination: &Path,
    root_space_id: Option<&str>,
    include_descendants: bool,
) -> AppResult<WorkspaceExportPreview> {
    let spaces = spaces_for_export(workspace, root_space_id, include_descendants)?;
    let mut note_count = 0u32;
    let mut passage_count = 0u32;
    let mut lexical_count = 0u32;
    for sp in &spaces {
        let mut stmt = workspace.prepare(
            "SELECT item_kind, COUNT(*) FROM space_items WHERE space_id = ?1 GROUP BY item_kind",
        )?;
        for row in stmt.query_map([&sp.id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?))
        })? {
            let (kind, n) = row?;
            match kind.as_str() {
                "note" => note_count += n,
                "lexical" => lexical_count += n,
                _ => passage_count += n,
            }
        }
    }
    let highlight_count = list_highlights(workspace, None, None, 10_000)?.len() as u32;
    let prayer_card_count = prayer_card_count(workspace) as u32;
    let expected =
        spaces.len() as u32 + note_count + passage_count + lexical_count + prayer_card_count + 3;
    Ok(WorkspaceExportPreview {
        destination: destination.display().to_string(),
        space_count: spaces.len() as u32,
        note_count,
        passage_count,
        lexical_count,
        highlight_count,
        expected_files: expected,
        prayer_card_count,
    })
}

pub fn export_workspace_markdown(
    workspace: &Connection,
    scripture: &Connection,
    destination: &Path,
    root_space_id: Option<&str>,
    include_descendants: bool,
) -> AppResult<WorkspaceExportResult> {
    if destination.exists() {
        let non_empty = fs::read_dir(destination)
            .map_err(|e| AppError::msg(e.to_string()))?
            .next()
            .is_some();
        if non_empty {
            return Err(AppError::msg(
                "Destination folder already exists and is not empty. Choose a new folder.",
            ));
        }
    }
    fs::create_dir_all(destination).map_err(|e| AppError::msg(e.to_string()))?;
    validate_path(destination)?;

    let spaces = spaces_for_export(workspace, root_space_id, include_descendants)?;
    let mut files_written = 0u32;
    let mut warnings = Vec::new();
    let mut used_names: HashMap<String, u32> = HashMap::new();

    for sp in &spaces {
        let dir = destination.join(safe_segment(&sp.name));
        let dir = uniquify_path(&dir, &mut used_names);
        fs::create_dir_all(&dir).map_err(|e| AppError::msg(e.to_string()))?;
        let index_path = dir.join("_space.md");
        let body = format!(
            "---\nversefolio_id: {id}\nversefolio_type: space\ntitle: {title}\nupdated_at: {updated}\n---\n\n# {title}\n\n{desc}\n",
            id = sp.id,
            title = yaml_escape(&sp.name),
            updated = sp.updated_at,
            desc = sp.description.clone().unwrap_or_default()
        );
        fs::write(&index_path, body).map_err(|e| AppError::msg(e.to_string()))?;
        files_written += 1;

        let items = crate::db::workspace::list_space_items(scripture, workspace, &sp.id)?;
        for item in items {
            let fname = export_item_file(&dir, &item, &mut used_names)?;
            files_written += 1;
            let _ = fname;
        }
    }

    let highlights = list_highlights(workspace, None, None, 5000)?;
  let hl_path = destination.join("_highlights.md");
    if !highlights.is_empty() {
        let mut md = String::from("---\nversefolio_type: highlights\n---\n\n# Highlights\n\n");
        for h in &highlights {
            md.push_str(&format!(
                "- {} {}:{}:{} ({}) — color `{}`\n",
                h.edition_id, h.osis_id, h.chapter, h.verse, h.id, h.color
            ));
        }
        fs::write(&hl_path, md).map_err(|e| AppError::msg(e.to_string()))?;
        files_written += 1;
    }

    fs::write(
        destination.join("README.md"),
        "# Versefolio export\n\nPersonal study materials exported from Versefolio. Scripture text is excerpted from captures only.\n",
    )
    .map_err(|e| AppError::msg(e.to_string()))?;
    files_written += 1;

    let prayer_dir = destination.join("prayer-journal");
    let themes = list_prayer_custom_themes(workspace)?;
    let cards = list_prayer_cards(workspace, PrayerCardFilter::All, None)?;
    if !themes.is_empty() || !cards.is_empty() {
        fs::create_dir_all(&prayer_dir).map_err(|e| AppError::msg(e.to_string()))?;
        if !themes.is_empty() {
            let mut theme_md = String::from("# Prayer card themes\n\n| Name | Default color |\n| --- | --- |\n");
            for t in &themes {
                theme_md.push_str(&format!(
                    "| {} | {} |\n",
                    t.name,
                    t.default_color.as_deref().unwrap_or("—")
                ));
            }
            fs::write(prayer_dir.join("_custom-themes.md"), theme_md)
                .map_err(|e| AppError::msg(e.to_string()))?;
            files_written += 1;
        }
        for summary in &cards {
            let detail = get_prayer_card(workspace, &summary.id)?;
            let path = prayer_dir.join(format!("{}.md", safe_segment(&detail.summary.title)));
            let path = uniquify_path(&path, &mut used_names);
            let mut body = format!(
                "---\nversefolio_type: prayer_card\nid: {}\ntheme: {}\nstatus: {}\n---\n\n# {}\n\n{}\n\n",
                detail.summary.id,
                yaml_escape(&detail.summary.theme),
                detail.summary.status,
                detail.summary.title,
                detail.summary.purpose,
            );
            if !detail.prayers.is_empty() {
                body.push_str("## Prayers\n\n");
                for p in &detail.prayers {
                    body.push_str(&format!(
                        "### {}{}\n\n{}\n\n",
                        if p.is_answered { "[answered] " } else { "" },
                        p.title,
                        p.body
                    ));
                }
            }
            if !detail.journal.is_empty() {
                body.push_str("## Journal\n\n");
                for e in &detail.journal {
                    body.push_str(&format!(
                        "### {} ({}) — {}\n\n{}\n\n",
                        e.entry_kind,
                        e.entry_date,
                        [e.country.as_deref(), e.city.as_deref()]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(", "),
                        e.body
                    ));
                }
            }
            fs::write(&path, body).map_err(|e| AppError::msg(e.to_string()))?;
            files_written += 1;
        }
    }

    if files_written == 0 {
        warnings.push("No personal items were exported.".into());
    }

    Ok(WorkspaceExportResult {
        destination: destination.display().to_string(),
        files_written,
        warnings,
    })
}

fn export_item_file(
    dir: &Path,
    item: &crate::models::SpaceItemDetail,
    used: &mut HashMap<String, u32>,
) -> AppResult<PathBuf> {
    let base = match item.item_kind.as_str() {
        "note" => item
            .title
            .clone()
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "untitled-note".into()),
        "lexical" => item
            .lexical_strong
            .clone()
            .unwrap_or_else(|| "lexical".into()),
        _ => "passage".into(),
    };
    let path = dir.join(format!("{}.md", safe_segment(&base)));
    let path = uniquify_path(&path, used);
    let tags = item.tags.join(", ");
    let front = format!(
        "---\nversefolio_id: {}\nversefolio_type: {}\nspace_id: {}\ntags: [{}]\n---\n\n",
        item.id,
        item.item_kind,
        item.space_id,
        tags
    );
    let mut body = front;
    match item.item_kind.as_str() {
        "note" => {
            body.push_str(&item.body_markdown.clone().unwrap_or_default());
        }
        "lexical" => {
            body.push_str(&format!(
                "# {}\n\n{}\n",
                item.lexical_label.clone().unwrap_or_default(),
                item.note.clone().unwrap_or_default()
            ));
        }
        _ => {
            for v in &item.verses {
                body.push_str(&format!(
                    "> **{} {}:{}** — {}\n\n",
                    v.book_name, v.chapter, v.verse, v.display_text
                ));
            }
            if let Some(n) = &item.note {
                body.push_str(&format!("\n{n}\n"));
            }
        }
    }
    fs::write(&path, body).map_err(|e| AppError::msg(e.to_string()))?;
    Ok(path)
}

fn spaces_for_export(
    workspace: &Connection,
    root_space_id: Option<&str>,
    include_descendants: bool,
) -> AppResult<Vec<crate::models::SpaceSummary>> {
    if let Some(root) = root_space_id {
        let mut ids = vec![root.to_string()];
        if include_descendants {
            let mut kids = collect_descendant_ids_for_search(workspace, root)?;
            ids.append(&mut kids);
        }
        let mut out = Vec::new();
        for id in ids {
            out.push(load_space_summary(workspace, &id)?);
        }
        Ok(out)
    } else {
        list_spaces(workspace)
    }
}

fn safe_segment(name: &str) -> String {
    let mut s = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    if s.is_empty() {
        s = "item".into();
    }
    if s.len() > 80 {
        s.truncate(80);
    }
    s
}

fn uniquify_path(path: &Path, used: &mut HashMap<String, u32>) -> PathBuf {
    let key = path.to_string_lossy().to_string();
    let count = used.entry(key.clone()).or_insert(0);
    if *count == 0 {
        *count = 1;
        return path.to_path_buf();
    }
    *count += 1;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let new_name = if ext.is_empty() {
        format!("{stem}-{}", *count - 1)
    } else {
        format!("{stem}-{}.{}", *count - 1, ext)
    };
    parent.join(new_name)
}

fn validate_path(path: &Path) -> AppResult<()> {
    for c in path.components() {
        if matches!(c, Component::ParentDir) {
            return Err(AppError::msg("Invalid export path"));
        }
    }
    Ok(())
}

fn yaml_escape(s: &str) -> String {
    s.replace('\'', "''")
}