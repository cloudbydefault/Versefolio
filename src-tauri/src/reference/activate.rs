use crate::bundled_resources::{
    resolve_bundled_sqlite, MIN_REFERENCE_BYTES, REFERENCE_MANIFEST_PATH,
};
use crate::db::open_connection;
use crate::db::remove_sqlite_sidecars;
use crate::error::{AppError, AppResult};
use crate::reference_data::reference_build::read_reference_fingerprint;
use crate::reference_data::schema::migrate_reference;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{App, Manager};

pub fn development_bundled_reference_path() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/reference.sqlite");
        return p.is_file().then_some(p);
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

pub fn resolve_bundled_reference_path(app: Option<&App>) -> Option<PathBuf> {
    resolve_bundled_sqlite(
        app,
        REFERENCE_MANIFEST_PATH,
        MIN_REFERENCE_BYTES,
        "VERSEFOLIO_BUNDLED_REFERENCE",
        development_bundled_reference_path,
    )
}

pub fn prepare_reference_database(
    app: Option<&App>,
    installed_path: &Path,
) -> AppResult<()> {
    let bundled = resolve_bundled_reference_path(app)
        .ok_or_else(|| AppError::msg("Bundled reference.sqlite not found; run npm run build:reference"))?;
    let bundled_fp = open_connection(&bundled)
        .ok()
        .and_then(|c| read_reference_fingerprint(&c));
    if installed_path.is_file() {
        if let Ok(inst_conn) = open_connection(installed_path) {
            let installed_fp = read_reference_fingerprint(&inst_conn);
            if bundled_fp.is_some() && bundled_fp == installed_fp {
                return Ok(());
            }
        }
        if bundled_fp.is_none() {
            if let (Ok(b), Ok(i)) = (fs::metadata(&bundled), fs::metadata(installed_path)) {
                if b.len() == i.len() && b.modified().ok() == i.modified().ok() {
                    return Ok(());
                }
            }
        }
    }
    if let Some(parent) = installed_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&bundled, installed_path)?;
    remove_sqlite_sidecars(installed_path);
    let conn = open_connection(installed_path)?;
    migrate_reference(&conn)?;
    Ok(())
}