use std::io::Write;
use tauri::{AppHandle, Manager, Runtime};

pub fn log_lifecycle_msg<R: Runtime>(app: &AppHandle<R>, phase: &str) {
    if let Some(state) = app.try_state::<crate::state::AppState>() {
        if let Some(dir) = state.workspace_path.parent() {
            append_line(dir, phase, &state.app_version);
        }
    }
}

fn append_line(dir: &std::path::Path, phase: &str, version: &str) {
    let path = dir.join("versefolio-lifecycle.log");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(
            f,
            "{} pid={} {phase} version={version}",
            chrono::Utc::now().to_rfc3339(),
            std::process::id()
        );
    }
}