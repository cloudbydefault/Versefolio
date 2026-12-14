//! Re-import TVTMS and re-run Greek overlay on a **staging** copy of the corpus.
//!
//! Never runs against the bundled main `scripture.sqlite` unless `--allow-main` is passed
//! (close Versefolio and any other reader first).
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use versefolio_lib::corpus::repair::{
    activate_validated_staging, create_staging_backup, default_main_corpus_path,
    repair_staging_database,
};
use versefolio_lib::error::AppError;

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("repair_corpus_post failed: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run() -> Result<(), AppError> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mut allow_main = false;
    let mut activate = false;
    let mut from_main = false;
    let mut skip_idempotency = false;
    args.retain(|a| {
        match a.as_str() {
            "--allow-main" => {
                allow_main = true;
                false
            }
            "--activate" => {
                activate = true;
                false
            }
            "--from-main" => {
                from_main = true;
                false
            }
            "--no-idempotency-check" => {
                skip_idempotency = true;
                false
            }
            _ => true,
        }
    });

    let main_path = default_main_corpus_path();
    let staging = if from_main || args.is_empty() {
        let staging = create_staging_backup(&main_path)?;
        eprintln!("Created staging backup: {}", staging.display());
        staging
    } else {
        PathBuf::from(&args[0])
    };

    if !allow_main && staging == main_path {
        return Err(AppError::msg(
            "Refusing to repair main corpus directly; pass --from-main to backup first, \
             or use an explicit staging path. Use --allow-main only if no other process holds the DB.",
        ));
    }

    let report = repair_staging_database(&staging, !skip_idempotency)?;
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());

    if !report.integrity_ok || !report.foreign_keys_ok || !report.idempotent_second_run {
        return Err(AppError::msg(
            "Repair completed but validation gates failed; not activating.",
        ));
    }

    if activate {
        let backup = activate_validated_staging(&main_path, &staging)?;
        eprintln!(
            "Activated staging corpus at {} (pre-repair backup: {})",
            main_path.display(),
            backup.display()
        );
    } else {
        eprintln!(
            "Staging repair OK. Activate with: repair_corpus_post --activate {}",
            staging.display()
        );
    }
    Ok(())
}