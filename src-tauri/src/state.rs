use crate::corpus::activate::{prepare_scripture_database, resolve_bundled_corpus_path};
use crate::demo_paths::{default_macos_app_data_dir, paths_equal, DEMO_MARKER_FILE};
use crate::reference::activate::prepare_reference_database;
use crate::reference_data::schema::migrate_reference;
use crate::corpus::manifest::read_corpus_manifest;
use crate::db::{open_bundled_connection, open_connection, open_readonly_connection};
use crate::db::scripture::{corpus_label, fts5_available, is_demo_fixture, migrate_scripture};
use crate::db::workspace::{
    backup_workspace_db, get_setting, migrate_workspace, read_workspace_schema_version,
    set_setting, WORKSPACE_SCHEMA_VERSION,
};
use crate::diagnostics_cache::DiagnosticsCache;
use crate::error::AppResult;
use crate::models::AppInitStatus;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;

pub struct AppState {
    pub scripture: Mutex<Connection>,
    pub workspace: Mutex<Connection>,
    pub reference: Mutex<Connection>,
    pub scripture_path: PathBuf,
    pub workspace_path: PathBuf,
    pub reference_path: PathBuf,
    pub isolated_app_data: bool,
    pub demo_workspace: bool,
    pub bundled_corpus_path: Option<PathBuf>,
    pub fts5_available: bool,
    pub corpus_upgrade_message: Option<String>,
    pub bundled_content_fingerprint: Option<String>,
    pub app_version: String,
    pub diagnostics_cache: Arc<DiagnosticsCache>,
}

impl AppState {
    pub fn initialize(app: &tauri::App) -> AppResult<Self> {
        let isolated_app_data = std::env::var("VERSEFOLIO_APP_DATA_DIR").is_ok();
        let data_dir = if let Ok(dir) = std::env::var("VERSEFOLIO_APP_DATA_DIR") {
            if dir.trim().is_empty() {
                return Err(crate::error::AppError::msg(
                    "VERSEFOLIO_APP_DATA_DIR is set but empty; refusing to fall back to personal data",
                ));
            }
            std::env::current_dir()?.join(dir)
        } else {
            app.path()
                .app_data_dir()
                .map_err(|e| crate::error::AppError::msg(e.to_string()))?
        };
        if isolated_app_data {
            if let Some(default) = default_macos_app_data_dir() {
                if paths_equal(&data_dir, &default) {
                    return Err(crate::error::AppError::msg(
                        "VERSEFOLIO_APP_DATA_DIR matches the default personal Application Support directory; use a separate demo path",
                    ));
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            let exe = std::env::current_exe()?.canonicalize()?;
            if let Some(bundle) = exe
                .ancestors()
                .find(|p| p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("app")))
            {
                let resolved_parent = data_dir.ancestors().find_map(|p| p.canonicalize().ok());
                if resolved_parent.is_some_and(|p| p.starts_with(bundle)) {
                    return Err(crate::error::AppError::msg(
                        "App data must be outside the application bundle",
                    ));
                }
            }
        }
        std::fs::create_dir_all(&data_dir)?;
        let demo_workspace = isolated_app_data || data_dir.join(DEMO_MARKER_FILE).is_file();
        let scripture_path = data_dir.join("scripture.sqlite");
        let workspace_path = data_dir.join("workspace.sqlite");
        let reference_path = data_dir.join("reference.sqlite");
        // A data-directory override can relocate the whole workspace, but a
        // SQLite file or sidecar must not redirect writes out of that directory.
        for db in ["scripture.sqlite", "workspace.sqlite", "reference.sqlite"] {
            for suffix in ["", "-wal", "-shm", "-journal"] {
                let path = data_dir.join(format!("{db}{suffix}"));
                match std::fs::symlink_metadata(&path) {
                    Ok(metadata) if metadata.is_symlink() => {
                        return Err(crate::error::AppError::msg(format!(
                            "SQLite paths must not be symlinks: {}",
                            path.display()
                        )));
                    }
                    Ok(_) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }
        eprintln!("[versefolio] data_dir={}", data_dir.display());
        eprintln!("[versefolio] scripture={}", scripture_path.display());
        eprintln!("[versefolio] workspace={}", workspace_path.display());
        eprintln!("[versefolio] reference={}", reference_path.display());
        if demo_workspace {
            eprintln!("[versefolio] demo workspace mode (isolated={isolated_app_data})");
        }
        prepare_reference_database(Some(app), &reference_path)?;

        let bundled_corpus_path = resolve_bundled_corpus_path(Some(app));
        let bundled_content_fingerprint = bundled_corpus_path
            .as_ref()
            .map(|path| read_corpus_manifest(&open_bundled_connection(path)?).map(|m| m.content_fingerprint))
            .transpose()?;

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

        if workspace_path.is_file() {
            let pre = open_connection(&workspace_path)?;
            if read_workspace_schema_version(&pre) < WORKSPACE_SCHEMA_VERSION {
                drop(pre);
                backup_workspace_db(&workspace_path)?;
            }
        }
        let workspace = open_connection(&workspace_path)?;
        migrate_workspace(&workspace)?;
        let reference = open_readonly_connection(&reference_path)?;
        if get_setting(&workspace, "default_edition_id")?.is_none() {
            set_setting(&workspace, "default_edition_id", "BSB")?;
        }
        let app_version = app.package_info().version.to_string();

        let state = Self {
            scripture: Mutex::new(scripture),
            workspace: Mutex::new(workspace),
            reference: Mutex::new(reference),
            scripture_path,
            workspace_path,
            reference_path,
            bundled_corpus_path,
            fts5_available: fts,
            corpus_upgrade_message: upgrade_message,
            bundled_content_fingerprint,
            app_version,
            diagnostics_cache: Arc::new(DiagnosticsCache::new()),
            isolated_app_data,
            demo_workspace,
        };
        let _ = crate::commands::workspace_phase_c::maybe_rebuild_knowledge(&state);
        Ok(state)
    }

    /// After worker-thread annotation DB mutations, refresh the UI connection and caches.
    pub fn reload_workspace_connection(&self) -> AppResult<()> {
        self.diagnostics_cache.invalidate();
        let mut guard = self.workspace.lock().map_err(|e| crate::error::AppError::msg(e.to_string()))?;
        *guard = open_connection(&self.workspace_path)?;
        migrate_workspace(&guard)?;
        Ok(())
    }

    pub fn after_annotation_mutation(&self) -> Result<(), String> {
        self.diagnostics_cache.invalidate();
        let conn = self.scripture.lock().map_err(|e| e.to_string())?;
        migrate_scripture(&conn).map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA wal_checkpoint(PASSIVE);")
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn init_status(&self) -> AppResult<AppInitStatus> {
        let scripture = self.scripture.lock().unwrap();
        let workspace = self.workspace.lock().unwrap();
        let default_edition_id = get_setting(&workspace, "default_edition_id")?
            .unwrap_or_else(|| "BSB".into());
        let provenance = crate::build_provenance::embedded_build_provenance();
        let executable_path = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "unknown".into());
        let workspace_schema_version = read_workspace_schema_version(&workspace);
        Ok(AppInitStatus {
            app_version: self.app_version.clone(),
            scripture_path: self.scripture_path.display().to_string(),
            workspace_path: self.workspace_path.display().to_string(),
            reference_path: self.reference_path.display().to_string(),
            isolated_app_data: self.isolated_app_data,
            demo_workspace: self.demo_workspace,
            bundled_corpus_path: self
                .bundled_corpus_path
                .as_ref()
                .map(|p| p.display().to_string()),
            fts5_available: self.fts5_available,
            corpus_label: corpus_label(&scripture)?,
            is_demo_fixture: is_demo_fixture(&scripture)?,
            default_edition_id,
            corpus_upgrade_message: self.corpus_upgrade_message.clone(),
            executable_path,
            build_git_commit: provenance.git_commit,
            build_timestamp_utc: provenance.build_timestamp_utc,
            frontend_main_sha256: provenance.frontend_main_sha256,
            frontend_ui_marker: provenance.frontend_ui_marker,
            workspace_schema_version,
            workspace_schema_target: WORKSPACE_SCHEMA_VERSION,
        })
    }

}