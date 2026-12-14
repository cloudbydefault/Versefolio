use std::io::Write;
use tauri::{App, AppHandle, Manager, Runtime};

pub fn log_lifecycle_msg<R: Runtime>(app: &AppHandle<R>, phase: &str) {
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    append_line(&dir, phase);
}

pub fn log_lifecycle(app: &App, phase: &str) {
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    append_line(&dir, phase);
}

fn append_line(dir: &std::path::Path, phase: &str) {
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join("versefolio-lifecycle.log");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(
            f,
            "{} pid={} {phase}",
            chrono::Utc::now().to_rfc3339(),
            std::process::id()
        );
    }
}