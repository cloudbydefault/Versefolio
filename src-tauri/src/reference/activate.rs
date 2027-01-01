use crate::bundled_resources::{
    resolve_bundled_sqlite, MIN_REFERENCE_BYTES, REFERENCE_MANIFEST_PATH,
};
use crate::corpus::activate::atomic_replace_staging;
use crate::db::{open_bundled_connection, open_connection, remove_sqlite_sidecars};
use crate::error::{AppError, AppResult};
use crate::reference_data::reference_build::read_reference_fingerprint;
use crate::reference_data::schema::{read_reference_schema_version, REFERENCE_SCHEMA_VERSION};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::App;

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
    let source = open_bundled_connection(&bundled)?;
    if read_reference_schema_version(&source) < REFERENCE_SCHEMA_VERSION {
        return Err(AppError::msg("Bundled reference.sqlite schema is too old"));
    }
    let bundled_fp = read_reference_fingerprint(&source)
        .ok_or_else(|| AppError::msg("Bundled reference.sqlite has no content fingerprint"))?;
    if installed_path.is_file() {
        if let Ok(inst_conn) = open_connection(installed_path) {
            if read_reference_fingerprint(&inst_conn).as_deref() == Some(&bundled_fp)
                && read_reference_schema_version(&inst_conn) >= REFERENCE_SCHEMA_VERSION
            {
                return Ok(());
            }
        }
    }
    if let Some(parent) = installed_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let staging = installed_path.with_extension("sqlite.staging");
    match fs::remove_file(&staging) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    remove_sqlite_sidecars(&staging);
    fs::copy(&bundled, &staging)?;
    atomic_replace_staging(installed_path, &staging)
}