//! Resolve SQLite corpora bundled via `tauri.conf.json` `bundle.resources`.

use std::path::{Path, PathBuf};
use tauri::path::BaseDirectory;
use tauri::{App, Manager};

/// Manifest paths as listed in `tauri.conf.json` `bundle.resources`.
pub const SCRIPTURE_MANIFEST_PATH: &str = "resources/scripture.sqlite";
pub const REFERENCE_MANIFEST_PATH: &str = "resources/reference.sqlite";

/// Smallest plausible on-disk sizes (empty `sqlite3 VACUUM` placeholders are ~4 KiB).
pub const MIN_SCRIPTURE_BYTES: u64 = 1_000_000;
pub const MIN_REFERENCE_BYTES: u64 = 1_000_000;

pub fn sqlite_meets_minimum(path: &Path, min_bytes: u64) -> bool {
    std::fs::metadata(path)
        .map(|m| m.len() >= min_bytes)
        .unwrap_or(false)
}

fn file_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(path)
}

/// Resolve a bundled resource file in production (`.app` / installer layout).
pub fn resolve_bundled_sqlite(
    app: Option<&App>,
    manifest_path: &str,
    min_bytes: u64,
    env_var: &str,
    development_fallback: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    let name = file_name(manifest_path);
    if let Some(app) = app {
        if let Ok(p) = app.path().resolve(manifest_path, BaseDirectory::Resource) {
            if sqlite_meets_minimum(&p, min_bytes) {
                return Some(p);
            }
        }
        if let Ok(dir) = app.path().resource_dir() {
            for candidate in [
                dir.join("resources").join(name),
                dir.join(name),
                dir.join(manifest_path),
            ] {
                if sqlite_meets_minimum(&candidate, min_bytes) {
                    return Some(candidate);
                }
            }
        }
    }
    if let Ok(env) = std::env::var(env_var) {
        let p = PathBuf::from(env);
        if sqlite_meets_minimum(&p, min_bytes) {
            return Some(p);
        }
    }
    development_fallback().filter(|p| sqlite_meets_minimum(p, min_bytes))
}