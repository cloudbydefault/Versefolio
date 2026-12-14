use crate::db::workspace_backup::{
    create_workspace_backup, preview_workspace_restore, restore_workspace_from_backup,
    WorkspaceBackupManifest, WorkspaceRestorePreview,
};
use crate::db::workspace_hierarchy::{
    breadcrumb_path, create_child_space, delete_space_with_strategy, load_space_summary,
    move_space, reorder_sibling_spaces, set_space_expanded, space_delete_plan, update_space_meta,
};
use crate::db::workspace_items_ext::{bulk_set_item_tags, move_items_to_space, reorder_space_items};
use crate::db::workspace_notes::{create_standalone_note, update_standalone_note};
use crate::db::workspace_passage::{
    extend_passage_item, merge_passage_items, replace_passage_verses, undo_passage_mutation,
};
use crate::db::workspace_search::search_space;
use crate::models::{
    PassageMutationResult, PassageMutationUndo, SpaceDeletePlan, SpaceItemDetail, SpaceNoteRef,
    SpaceSearchHit, SpaceSummary, VerseRef,
};
use crate::state::AppState;
use serde_json::Value;
use std::path::PathBuf;
use tauri::State;

#[tauri::command]
pub fn spaces_create_child(
    parent_id: String,
    name: String,
    description: Option<String>,
    state: State<'_, AppState>,
) -> Result<SpaceSummary, String> {
    let conn = state.workspace.lock().unwrap();
    create_child_space(&conn, &parent_id, &name, description.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_move(
    space_id: String,
    parent_id: Option<String>,
    sort_order: Option<i32>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    move_space(
        &conn,
        &space_id,
        parent_id.as_deref(),
        sort_order,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_reorder(
    ordered_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    reorder_sibling_spaces(&conn, &ordered_ids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_set_expanded(
    space_id: String,
    expanded: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    set_space_expanded(&conn, &space_id, expanded).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_update_meta(
    space_id: String,
    name: Option<String>,
    note: Option<String>,
    description: Option<String>,
    icon: Option<String>,
    color: Option<String>,
    state: State<'_, AppState>,
) -> Result<SpaceSummary, String> {
    let conn = state.workspace.lock().unwrap();
    update_space_meta(
        &conn,
        &space_id,
        name.as_deref(),
        note.as_ref().map(|n| Some(n.as_str())),
        description.as_ref().map(|d| Some(d.as_str())),
        icon.as_ref().map(|i| Some(i.as_str())),
        color.as_ref().map(|c| Some(c.as_str())),
    )
    .map_err(|e| e.to_string())?;
    load_space_summary(&conn, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_delete_plan(
    space_id: String,
    state: State<'_, AppState>,
) -> Result<SpaceDeletePlan, String> {
    let conn = state.workspace.lock().unwrap();
    space_delete_plan(&conn, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_delete_with_strategy(
    space_id: String,
    strategy: String,
    move_items_to: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    delete_space_with_strategy(
        &conn,
        &space_id,
        &strategy,
        move_items_to.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_breadcrumb(
    space_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<SpaceSummary>, String> {
    let conn = state.workspace.lock().unwrap();
    breadcrumb_path(&conn, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_items_reorder(
    space_id: String,
    ordered_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    reorder_space_items(&conn, &space_id, &ordered_ids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_items_move(
    item_ids: Vec<String>,
    dest_space_id: String,
    mode: String,
    state: State<'_, AppState>,
) -> Result<Vec<SpaceItemDetail>, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    move_items_to_space(&scripture, &workspace, &item_ids, &dest_space_id, &mode)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_items_bulk_tags(
    item_ids: Vec<String>,
    tags: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    bulk_set_item_tags(&conn, &item_ids, &tags).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_note_create(
    space_id: String,
    title: String,
    state: State<'_, AppState>,
) -> Result<SpaceItemDetail, String> {
    let conn = state.workspace.lock().unwrap();
    create_standalone_note(&conn, &space_id, &title).map_err(|e| e.to_string())
}

#[derive(serde::Deserialize)]
pub struct NoteUpdatePayload {
    pub item_id: String,
    pub title: Option<String>,
    #[serde(alias = "bodyMarkdown")]
    pub body_markdown: Option<String>,
    pub refs: Option<Vec<SpaceNoteRef>>,
}

#[tauri::command]
pub fn spaces_note_update(
    payload: NoteUpdatePayload,
    state: State<'_, AppState>,
) -> Result<SpaceItemDetail, String> {
    let conn = state.workspace.lock().unwrap();
    update_standalone_note(
        &conn,
        &payload.item_id,
        payload.title.as_deref(),
        payload.body_markdown.as_deref(),
        payload.refs.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_search(
    space_id: String,
    query: String,
    include_descendants: bool,
    state: State<'_, AppState>,
) -> Result<Vec<SpaceSearchHit>, String> {
    let conn = state.workspace.lock().unwrap();
    search_space(&conn, &space_id, &query, include_descendants).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_passage_extend(
    item_id: String,
    verses: Vec<VerseRef>,
    state: State<'_, AppState>,
) -> Result<PassageMutationResult, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    let (item, undo) =
        extend_passage_item(&scripture, &workspace, &item_id, &verses).map_err(|e| e.to_string())?;
    Ok(PassageMutationResult { item, undo })
}

#[tauri::command]
pub fn spaces_passage_set_verses(
    item_id: String,
    verses: Vec<VerseRef>,
    state: State<'_, AppState>,
) -> Result<PassageMutationResult, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    let before = crate::db::workspace::get_space_item(&scripture, &workspace, &item_id)
        .map_err(|e| e.to_string())?;
    let undo = PassageMutationUndo {
        space_id: before.space_id.clone(),
        items_before: vec![before],
    };
    let item = replace_passage_verses(&scripture, &workspace, &item_id, &verses)
        .map_err(|e| e.to_string())?;
    Ok(PassageMutationResult { item, undo })
}

#[tauri::command]
pub fn spaces_passage_merge(
    primary_id: String,
    other_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<PassageMutationResult, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    let (item, undo) = merge_passage_items(&scripture, &workspace, &primary_id, &other_ids)
        .map_err(|e| e.to_string())?;
    Ok(PassageMutationResult { item, undo })
}

#[tauri::command]
pub fn spaces_passage_undo(
    undo: PassageMutationUndo,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    undo_passage_mutation(&scripture, &workspace, &undo).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn workspace_create_backup(
    dest_path: String,
    ui_prefs: Option<Value>,
    state: State<'_, AppState>,
) -> Result<WorkspaceBackupManifest, String> {
    let conn = state.workspace.lock().unwrap();
    create_workspace_backup(
        &conn,
        &state.workspace_path,
        PathBuf::from(&dest_path).as_path(),
        Some(&state.app_version),
        ui_prefs.as_ref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn workspace_restore_preview(backup_path: String) -> Result<WorkspaceRestorePreview, String> {
    preview_workspace_restore(PathBuf::from(&backup_path).as_path()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn workspace_restore(
    backup_path: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let safety_dir = state
        .workspace_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| state.workspace_path.clone());
    drop(state.workspace.lock().unwrap());
    let safety = restore_workspace_from_backup(
        PathBuf::from(&backup_path).as_path(),
        &state.workspace_path,
        &safety_dir,
    )
    .map_err(|e| e.to_string())?;
    state.reload_workspace_connection().map_err(|e| e.to_string())?;
    Ok(safety.display().to_string())
}