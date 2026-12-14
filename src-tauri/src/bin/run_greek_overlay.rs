use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;
use versefolio_lib::db::open_connection;
use versefolio_lib::error::AppError;
use versefolio_lib::import::stepbible::tokens::overlay_sblgnt_lexical_from_step;

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("run_greek_overlay failed: {}", AppError::describe_sqlite_if(&e));
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run() -> Result<(), AppError> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("src-tauri/resources/scripture.sqlite"));
    let conn = open_connection(&path)?;
    conn.busy_timeout(Duration::from_secs(5))?;
    let u = overlay_sblgnt_lexical_from_step(&conn)?;
    println!("Greek overlay updates: {u}");
    Ok(())
}