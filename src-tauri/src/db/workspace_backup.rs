use crate::db::sqlite_file_backup;
use crate::db::workspace::{get_setting, read_workspace_schema_version, WORKSPACE_SCHEMA_VERSION};
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceBackupManifest {
    pub versefolio_backup: String,
    pub created_at: String,
    pub app_version: Option<String>,
    pub workspace_schema_version: i64,
    pub scripture_included: bool,
    pub space_count: u64,
    pub space_item_count: u64,
    pub note_count: u64,
    #[serde(default)]
    pub prayer_card_count: u64,
    pub preferences_included: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceRestorePreview {
    pub manifest: WorkspaceBackupManifest,
    pub compatible: bool,
    pub current_schema_version: i64,
    pub warnings: Vec<String>,
}

fn count_table(conn: &Connection, sql: &str) -> u64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0)
}

fn table_exists(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
        rusqlite::params![name],
        |_| Ok(()),
    )
    .is_ok()
}

pub fn merge_ui_preferences(conn: &Connection, prefs: &serde_json::Value) -> AppResult<()> {
    use crate::db::workspace::set_setting;
    if let Some(h) = prefs.get("search_history") {
        set_setting(conn, "ui_search_history", &h.to_string())?;
    }
    if let Some(t) = prefs.get("theme") {
        set_setting(conn, "ui_theme", t.as_str().unwrap_or("system"))?;
    }
    if let Some(r) = prefs.get("reading_settings") {
        set_setting(conn, "ui_reading_settings", &r.to_string())?;
    }
    if let Some(c) = prefs.get("inspector_collapsed") {
        set_setting(conn, "ui_inspector_collapsed", if c.as_bool().unwrap_or(false) { "1" } else { "0" })?;
    }
    Ok(())
}

pub fn build_manifest(conn: &Connection, app_version: Option<&str>) -> AppResult<WorkspaceBackupManifest> {
    let schema = read_workspace_schema_version(conn);
    let prefs = get_setting(conn, "ui_search_history")?.is_some();
    Ok(WorkspaceBackupManifest {
        versefolio_backup: "workspace".into(),
        created_at: chrono::Utc::now().to_rfc3339(),
        app_version: app_version.map(str::to_string),
        workspace_schema_version: schema,
        scripture_included: false,
        space_count: count_table(conn, "SELECT COUNT(*) FROM spaces"),
        space_item_count: count_table(conn, "SELECT COUNT(*) FROM space_items"),
        note_count: count_table(
            conn,
            "SELECT COUNT(*) FROM space_items WHERE item_kind = 'note'",
        ),
        prayer_card_count: if table_exists(conn, "prayer_cards") {
            count_table(conn, "SELECT COUNT(*) FROM prayer_cards")
        } else {
            0
        },
        preferences_included: prefs,
    })
}

pub fn create_workspace_backup(
    conn: &Connection,
    workspace_path: &Path,
    dest: &Path,
    app_version: Option<&str>,
    ui_prefs: Option<&serde_json::Value>,
) -> AppResult<WorkspaceBackupManifest> {
    if let Some(prefs) = ui_prefs {
        merge_ui_preferences(conn, prefs)?;
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(AppError::Io)?;
    }
    crate::db::sqlite_file_backup_verified(workspace_path, dest)?;
    let verify = Connection::open(dest)?;
    let manifest = build_manifest(&verify, app_version)?;
    let sidecar = dest.with_extension("versefolio-backup.json");
    std::fs::write(&sidecar, serde_json::to_string_pretty(&manifest).map_err(AppError::SerdeJson)?)
        .map_err(AppError::Io)?;
    Ok(manifest)
}

pub fn preview_workspace_restore(backup_path: &Path) -> AppResult<WorkspaceRestorePreview> {
    let conn = Connection::open(backup_path)?;
    let schema = read_workspace_schema_version(&conn);
    let mut warnings = Vec::new();
    let sidecar = backup_path.with_extension("versefolio-backup.json");
    let manifest = if sidecar.is_file() {
        let raw = std::fs::read_to_string(&sidecar).map_err(AppError::Io)?;
        serde_json::from_str(&raw).unwrap_or_else(|_| WorkspaceBackupManifest {
            versefolio_backup: "workspace".into(),
            created_at: String::new(),
            app_version: None,
            workspace_schema_version: schema,
            scripture_included: false,
            space_count: count_table(&conn, "SELECT COUNT(*) FROM spaces"),
            space_item_count: count_table(&conn, "SELECT COUNT(*) FROM space_items"),
            note_count: 0,
            prayer_card_count: 0,
            preferences_included: false,
        })
    } else {
        warnings.push("Backup sidecar metadata missing; integrity verified via SQLite open only.".into());
        build_manifest(&conn, None)?
    };
    let compatible = schema <= WORKSPACE_SCHEMA_VERSION;
    if schema > WORKSPACE_SCHEMA_VERSION {
        warnings.push(format!(
            "Backup schema v{schema} is newer than this app (v{WORKSPACE_SCHEMA_VERSION})."
        ));
    }
    Ok(WorkspaceRestorePreview {
        manifest,
        compatible,
        current_schema_version: schema,
        warnings,
    })
}

pub fn restore_workspace_from_backup(
    backup_path: &Path,
    workspace_path: &Path,
    safety_dir: &Path,
) -> AppResult<PathBuf> {
    let preview = preview_workspace_restore(backup_path)?;
    if !preview.compatible {
        return Err(AppError::msg("Backup is not compatible with this application version"));
    }
    std::fs::create_dir_all(safety_dir).map_err(AppError::Io)?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let safety = safety_dir.join(format!("workspace.pre-restore-{stamp}.sqlite"));
    if workspace_path.is_file() {
        sqlite_file_backup(workspace_path, &safety).map_err(AppError::from)?;
    }
    sqlite_file_backup(backup_path, workspace_path).map_err(AppError::from)?;
    Ok(safety)
}