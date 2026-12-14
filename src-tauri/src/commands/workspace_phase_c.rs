use crate::db::workspace_export::{export_preview, export_workspace_markdown};
use crate::db::workspace_highlights::{
    highlights_for_chapter, list_highlights, remove_highlights, set_highlight_color,
    upsert_highlights,
};
use crate::db::workspace_knowledge::{
    knowledge_index_empty, pick_objects, rebuild_knowledge_index, search_knowledge, upsert_highlight_doc,
    upsert_item_doc, upsert_space_doc,
};
use crate::db::workspace_links::{backlinks_for_note, related_for_strong, related_for_verse};
use crate::models::{
    KnowledgeObjectPick, KnowledgeSearchHit, RelatedStudyItem, VerseHighlight, WorkspaceExportPreview,
    WorkspaceExportResult,
};
use crate::state::AppState;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub fn highlights_upsert(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    verses: Vec<u32>,
    color: String,
    state: State<'_, AppState>,
) -> Result<Vec<VerseHighlight>, String> {
    let workspace = state.workspace.lock().unwrap();
    let out = upsert_highlights(&workspace, &edition_id, &osis_id, chapter, &verses, &color)
        .map_err(|e| e.to_string())?;
    for h in &out {
        let _ = upsert_highlight_doc(&workspace, &h.id);
    }
    Ok(out)
}

#[tauri::command]
pub fn highlights_remove(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    verses: Vec<u32>,
    state: State<'_, AppState>,
) -> Result<u32, String> {
    let workspace = state.workspace.lock().unwrap();
    let mut keys = Vec::new();
    for v in &verses {
        if let Ok(id) = workspace.query_row(
            "SELECT id FROM verse_highlights WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
            (
                &edition_id,
                &osis_id,
                chapter,
                *v,
            ),
            |r| r.get::<_, String>(0),
        ) {
            keys.push(id);
        }
    }
    let n = remove_highlights(&workspace, &edition_id, &osis_id, chapter, &verses)
        .map_err(|e| e.to_string())?;
    for id in keys {
        let _ = crate::db::workspace_knowledge::remove_doc(&workspace, &format!("highlight:{id}"));
    }
    Ok(n)
}

#[tauri::command]
pub fn highlights_list(
    edition_id: Option<String>,
    color: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<VerseHighlight>, String> {
    let workspace = state.workspace.lock().unwrap();
    list_highlights(
        &workspace,
        edition_id.as_deref(),
        color.as_deref(),
        limit.unwrap_or(200),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn highlights_for_chapter_cmd(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    state: State<'_, AppState>,
) -> Result<Vec<VerseHighlight>, String> {
    let workspace = state.workspace.lock().unwrap();
    highlights_for_chapter(&workspace, &edition_id, &osis_id, chapter).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn highlights_set_color(
    highlight_id: String,
    color: String,
    state: State<'_, AppState>,
) -> Result<VerseHighlight, String> {
    let workspace = state.workspace.lock().unwrap();
    let h = set_highlight_color(&workspace, &highlight_id, &color).map_err(|e| e.to_string())?;
    let _ = upsert_highlight_doc(&workspace, &h.id);
    Ok(h)
}

#[tauri::command]
pub fn knowledge_search(
    query: String,
    space_id: Option<String>,
    doc_types: Option<Vec<String>>,
    sort: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<KnowledgeSearchHit>, String> {
    let workspace = state.workspace.lock().unwrap();
    search_knowledge(
        &workspace,
        &query,
        space_id.as_deref(),
        doc_types.as_deref(),
        sort.as_deref().unwrap_or("relevance"),
        limit.unwrap_or(50),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn knowledge_pick_objects(
    query: String,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<KnowledgeObjectPick>, String> {
    let workspace = state.workspace.lock().unwrap();
    pick_objects(&workspace, &query, limit.unwrap_or(30)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn knowledge_touch_item(item_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    upsert_item_doc(&workspace, &scripture, &item_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn knowledge_touch_space(space_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let workspace = state.workspace.lock().unwrap();
    upsert_space_doc(&workspace, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn knowledge_rebuild_index(state: State<'_, AppState>) -> Result<(), String> {
    let scripture_path = state.scripture_path.clone();
    let workspace_path = state.workspace_path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let scripture = crate::db::open_connection(&scripture_path).map_err(|e| e.to_string())?;
        let workspace = crate::db::open_connection(&workspace_path).map_err(|e| e.to_string())?;
        crate::db::workspace::migrate_workspace(&workspace).map_err(|e| e.to_string())?;
        rebuild_knowledge_index(&workspace, &scripture).map_err(|e| e.to_string())
    })
    .await
    .map_err(|_| "Knowledge rebuild failed".to_string())?
}

#[tauri::command]
pub fn related_studies_verse(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    verse: u32,
    state: State<'_, AppState>,
) -> Result<Vec<RelatedStudyItem>, String> {
    let workspace = state.workspace.lock().unwrap();
    related_for_verse(&workspace, &edition_id, &osis_id, chapter, verse).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn related_studies_strong(
    strong_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<RelatedStudyItem>, String> {
    let workspace = state.workspace.lock().unwrap();
    related_for_strong(&workspace, &strong_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn backlinks_for_note_cmd(
    note_item_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<RelatedStudyItem>, String> {
    let workspace = state.workspace.lock().unwrap();
    backlinks_for_note(&workspace, &note_item_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn workspace_export_preview_cmd(
    destination: String,
    space_id: Option<String>,
    include_descendants: Option<bool>,
    state: State<'_, AppState>,
) -> Result<WorkspaceExportPreview, String> {
    let workspace = state.workspace.lock().unwrap();
    export_preview(
        &workspace,
        &PathBuf::from(destination),
        space_id.as_deref(),
        include_descendants.unwrap_or(true),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn workspace_export_run(
    destination: String,
    space_id: Option<String>,
    include_descendants: Option<bool>,
    state: State<'_, AppState>,
) -> Result<WorkspaceExportResult, String> {
    let scripture_path = state.scripture_path.clone();
    let workspace_path = state.workspace_path.clone();
    let dest = PathBuf::from(destination);
    let sid = space_id;
    let inc = include_descendants.unwrap_or(true);
    tauri::async_runtime::spawn_blocking(move || {
        let scripture = crate::db::open_connection(&scripture_path).map_err(|e| e.to_string())?;
        let workspace = crate::db::open_connection(&workspace_path).map_err(|e| e.to_string())?;
        crate::db::workspace::migrate_workspace(&workspace).map_err(|e| e.to_string())?;
        export_workspace_markdown(
            &workspace,
            &scripture,
            &dest,
            sid.as_deref(),
            inc,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|_| "Export failed".to_string())?
}

pub fn maybe_rebuild_knowledge(state: &AppState) -> Result<(), String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    if knowledge_index_empty(&workspace).map_err(|e| e.to_string())? {
        rebuild_knowledge_index(&workspace, &scripture).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn rebuild_knowledge_after_restore(state: &AppState) -> Result<(), String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    rebuild_knowledge_index(&workspace, &scripture).map_err(|e| e.to_string())
}