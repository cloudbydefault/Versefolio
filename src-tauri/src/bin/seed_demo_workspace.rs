//! Seed the fictional demo workspace (dev-tools only; never targets personal app data).

use std::path::PathBuf;
use versefolio_lib::demo_paths::{assert_not_personal_app_data, write_demo_marker};
use versefolio_lib::demo_seed::seed_demo_workspace;
use versefolio_lib::error::AppResult;

fn main() -> AppResult<()> {
    let mut args = std::env::args().skip(1);
    let mut data_dir: Option<PathBuf> = None;
    let mut resources_dir: Option<PathBuf> = None;
    let mut force = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--data-dir" => {
                data_dir = Some(PathBuf::from(args.next().ok_or_else(|| {
                    versefolio_lib::error::AppError::msg("--data-dir requires a path")
                })?));
            }
            "--resources-dir" => {
                resources_dir = Some(PathBuf::from(args.next().ok_or_else(|| {
                    versefolio_lib::error::AppError::msg("--resources-dir requires a path")
                })?));
            }
            "--force" => force = true,
            "--help" | "-h" => {
                eprintln!(
                    "Usage: seed_demo_workspace --data-dir DIR [--resources-dir src-tauri/resources] [--force]"
                );
                return Ok(());
            }
            other => {
                return Err(versefolio_lib::error::AppError::msg(format!(
                    "Unknown argument: {other}"
                )));
            }
        }
    }
    let data_dir = data_dir.ok_or_else(|| {
        versefolio_lib::error::AppError::msg("--data-dir is required")
    })?;
    assert_not_personal_app_data(&data_dir)?;
    write_demo_marker(&data_dir)?;
    let resources = resources_dir.unwrap_or_else(|| PathBuf::from("src-tauri/resources"));
    seed_demo_workspace(&data_dir, &resources, force)?;
    Ok(())
}