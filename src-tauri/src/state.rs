use crate::corpus::activate::{bundled_corpus_path, prepare_scripture_database};
use crate::corpus::manifest::read_corpus_manifest;
use crate::db::open_connection;
use crate::db::scripture::{
    corpus_label, fts5_available, is_demo_fixture, migrate_scripture,
};
use crate::db::workspace::{get_setting, migrate_workspace, set_setting};
use crate::error::AppResult;
use crate::models::AppInitStatus;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub scripture: Mutex<Connection>,
    pub workspace: Mutex<Connection>,
    pub scripture_path: PathBuf,
    pub workspace_path: PathBuf,
    pub fts5_available: bool,
    pub corpus_upgrade_message: Option<String>,
    pub bundled_content_fingerprint: Option<String>,
}

impl AppState {
    pub fn initialize(app: &tauri::App) -> AppResult<Self> {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| crate::error::AppError::msg(e.to_string()))?;
        std::fs::create_dir_all(&data_dir)?;
        let scripture_path = data_dir.join("scripture.sqlite");
        let workspace_path = data_dir.join("workspace.sqlite");

        let bundled_content_fingerprint = bundled_corpus_path(app).and_then(|p| {
            open_connection(&p)
                .ok()
                .and_then(|c| read_corpus_manifest(&c).ok())
                .map(|m| m.content_fingerprint)
        });
        let upgrade = prepare_scripture_database(app, &scripture_path, &workspace_path)?;
        let upgrade_message = if upgrade.upgraded {
            Some(upgrade.message)
        } else if !upgrade.message.is_empty() {
            Some(upgrade.message)
        } else {
            None
        };

        let scripture = open_connection(&scripture_path)?;
        migrate_scripture(&scripture)?;
        let fts = fts5_available(&scripture)?;

        let workspace = open_connection(&workspace_path)?;
        migrate_workspace(&workspace)?;
        if get_setting(&workspace, "default_edition_id")?.is_none() {
            set_setting(&workspace, "default_edition_id", "BSB")?;
        }

        Ok(Self {
            scripture: Mutex::new(scripture),
            workspace: Mutex::new(workspace),
            scripture_path,
            workspace_path,
            fts5_available: fts,
            corpus_upgrade_message: upgrade_message,
            bundled_content_fingerprint,
        })
    }

    pub fn init_status(&self) -> AppResult<AppInitStatus> {
        let scripture = self.scripture.lock().unwrap();
        let workspace = self.workspace.lock().unwrap();
        let default_edition_id = get_setting(&workspace, "default_edition_id")?
            .unwrap_or_else(|| "BSB".into());
        Ok(AppInitStatus {
            scripture_path: self.scripture_path.display().to_string(),
            workspace_path: self.workspace_path.display().to_string(),
            fts5_available: self.fts5_available,
            corpus_label: corpus_label(&scripture)?,
            is_demo_fixture: is_demo_fixture(&scripture)?,
            default_edition_id,
            corpus_upgrade_message: self.corpus_upgrade_message.clone(),
        })
    }
}