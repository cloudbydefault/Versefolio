use crate::db::workspace::backup_workspace_db;
use crate::state::AppState;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct PreUpdateBackupResult {
    pub backup_path: String,
}

/// Workspace safeguard before installing an update (invoked from the UI after save flush).
#[tauri::command]
pub fn updater_prepare_workspace_backup(
    state: State<'_, AppState>,
) -> Result<PreUpdateBackupResult, String> {
    drop(state.workspace.lock().map_err(|e| e.to_string())?);
    let path = backup_workspace_db(&state.workspace_path).map_err(|e| e.to_string())?;
    Ok(PreUpdateBackupResult {
        backup_path: path.display().to_string(),
    })
}