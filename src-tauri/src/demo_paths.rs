//! Demo / isolated app-data path guards (no personal workspace access).

use crate::error::{AppError, AppResult};
use std::path::{Path, PathBuf};

pub const DEMO_MARKER_FILE: &str = ".versefolio-demo-root";
pub const DEMO_SEED_VERSION: &str = "2026.5-demo-prayer-1";

pub fn default_macos_app_data_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("com.cloudbydefault.versefolio"),
    )
}

pub fn paths_equal(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(aa), Ok(bb)) => aa == bb,
        _ => a == b,
    }
}

/// Refuse seeding or demo mode when the target is the default personal app data directory.
pub fn assert_not_personal_app_data(data_dir: &Path) -> AppResult<()> {
    if let Some(default) = default_macos_app_data_dir() {
        if paths_equal(data_dir, &default) {
            return Err(AppError::msg(
                "Refusing demo operation: path matches the default personal Application Support directory",
            ));
        }
    }
    Ok(())
}

pub fn assert_demo_data_dir(data_dir: &Path) -> AppResult<()> {
    assert_not_personal_app_data(data_dir)?;
    let marker = data_dir.join(DEMO_MARKER_FILE);
    if !marker.is_file() {
        return Err(AppError::msg(format!(
            "Refusing demo operation: missing marker file {}",
            marker.display()
        )));
    }
    Ok(())
}

pub fn write_demo_marker(data_dir: &Path) -> AppResult<()> {
    assert_not_personal_app_data(data_dir)?;
    std::fs::create_dir_all(data_dir)?;
    let marker = data_dir.join(DEMO_MARKER_FILE);
    std::fs::write(
        &marker,
        "Versefolio fictional demo workspace — safe to delete. Not personal study data.\n",
    )?;
    Ok(())
}