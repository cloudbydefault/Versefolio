use crate::corpus::activate::atomic_replace_staging;
use crate::corpus::manifest::read_corpus_manifest;
use crate::db::open_connection;
use crate::db::scripture::{migrate_scripture, validate_full_corpus};
use crate::db::sqlite_file_backup;
use crate::error::{AppError, AppResult};
use crate::import::stepbible::stepbible_dir;
use crate::import::stepbible::tokens::overlay_sblgnt_lexical_from_step;
use crate::import::stepbible::versification::{count_tvtms_rows_from_source, import_tvtms};
use crate::import::validate::run_integrity_checks;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, serde::Serialize)]
pub struct CorpusRepairCounts {
    pub versification_before: u64,
    pub versification_after: u64,
    pub tvtms_source_expected: u64,
    pub sblgnt_tokens: u64,
    pub sblgnt_strong_before: u64,
    pub sblgnt_strong_after: u64,
    pub overlay_updates: u64,
    pub alignment_exact: u64,
    pub alignment_normalized: u64,
    pub alignment_ambiguous: u64,
    pub alignment_unmatched: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CorpusRepairReport {
    pub staging_path: String,
    pub counts: CorpusRepairCounts,
    pub integrity_ok: bool,
    pub foreign_keys_ok: bool,
    pub idempotent_second_run: bool,
    pub messages: Vec<String>,
}

pub fn default_main_corpus_path() -> PathBuf {
    PathBuf::from("src-tauri/resources/scripture.sqlite")
}

pub fn create_staging_backup(main: &Path) -> AppResult<PathBuf> {
    if !main.is_file() {
        return Err(AppError::msg(format!("Main corpus missing: {}", main.display())));
    }
    let parent = main
        .parent()
        .ok_or_else(|| AppError::msg("Invalid main corpus path"))?;
    fs::create_dir_all(parent)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let staging = parent.join(format!("scripture-staging-{stamp}.sqlite"));
    if staging.exists() {
        return Err(AppError::msg(format!(
            "Staging path already exists: {}",
            staging.display()
        )));
    }
    sqlite_file_backup(main, &staging).map_err(AppError::from)?;
    Ok(staging)
}

pub fn open_repair_connection(path: &Path) -> AppResult<Connection> {
    let conn = open_connection(path).map_err(AppError::from)?;
    conn.busy_timeout(Duration::from_secs(5))
        .map_err(AppError::from)?;
    migrate_scripture(&conn)?;
    Ok(conn)
}

fn mapping_table_count(conn: &Connection) -> AppResult<u64> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM versification_mappings", [], |r| r.get(0))?;
    Ok(n as u64)
}

fn sblgnt_strong_count(conn: &Connection) -> AppResult<u64> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM ol_tokens WHERE edition_id='SBLGNT' AND strong_extended != ''",
        [],
        |r| r.get(0),
    )?;
    Ok(n as u64)
}

fn sblgnt_token_count(conn: &Connection) -> AppResult<u64> {
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ol_tokens WHERE edition_id='SBLGNT'",
            [],
            |r| r.get(0),
        )?;
    Ok(n as u64)
}

fn alignment_status_counts(conn: &Connection) -> AppResult<(u64, u64, u64, u64)> {
    let mut exact = 0u64;
    let mut norm = 0u64;
    let mut amb = 0u64;
    let mut unmatched = 0u64;
    let mut stmt = conn.prepare(
        "SELECT alignment_status, COUNT(*) FROM ol_tokens
         WHERE edition_id='SBLGNT' GROUP BY alignment_status",
    )?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
    for row in rows {
        let (status, n) = row?;
        let n = n as u64;
        match status.as_str() {
            "exact" => exact = n,
            "normalized" => norm = n,
            "ambiguous" => amb = n,
            "" => unmatched = n,
            _ => {}
        }
    }
    Ok((exact, norm, amb, unmatched))
}

/// TVTMS re-import + Greek overlay on an isolated staging database (single connection).
pub fn repair_post_import_on_connection(conn: &Connection) -> AppResult<CorpusRepairCounts> {
    let tvtms_path = stepbible_dir().join("TVTMS.txt");
    if !tvtms_path.is_file() {
        return Err(AppError::msg(format!(
            "TVTMS source missing at {}",
            tvtms_path.display()
        )));
    }
    let vers_before = mapping_table_count(conn)?;
    let strong_before = sblgnt_strong_count(conn)?;
    let tokens = sblgnt_token_count(conn)?;
    let expected = count_tvtms_rows_from_source(&tvtms_path)?;
    let vers_after = {
        let _ = import_tvtms(conn, &tvtms_path)?;
        mapping_table_count(conn)?
    };
    let overlay_updates = overlay_sblgnt_lexical_from_step(conn)?;
    let strong_after = sblgnt_strong_count(conn)?;
    let (alignment_exact, alignment_normalized, alignment_ambiguous, alignment_unmatched) =
        alignment_status_counts(conn)?;
    Ok(CorpusRepairCounts {
        versification_before: vers_before,
        versification_after: vers_after,
        tvtms_source_expected: expected,
        sblgnt_tokens: tokens,
        sblgnt_strong_before: strong_before,
        sblgnt_strong_after: strong_after,
        overlay_updates,
        alignment_exact,
        alignment_normalized,
        alignment_ambiguous,
        alignment_unmatched,
    })
}

pub fn run_integrity_gates(conn: &Connection) -> AppResult<(bool, bool, Vec<String>)> {
    let mut messages = Vec::new();
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    let integrity_ok = integrity == "ok";
    if !integrity_ok {
        messages.push(format!("integrity_check: {integrity}"));
    }
    let mut fk_stmt = conn.prepare("PRAGMA foreign_key_check")?;
    let fk_rows = fk_stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, i64>(3)?,
        ))
    })?;
    let mut fk_violations = 0u64;
    for row in fk_rows {
        let _ = row?;
        fk_violations += 1;
    }
    let foreign_keys_ok = fk_violations == 0;
    if !foreign_keys_ok {
        messages.push(format!("foreign_key_check violations: {fk_violations}"));
    }
    validate_full_corpus(conn)?;
    for note in run_integrity_checks(conn)? {
        messages.push(note);
    }
    let _manifest = read_corpus_manifest(conn)?;
    Ok((integrity_ok, foreign_keys_ok, messages))
}

pub fn repair_staging_database(staging: &Path, verify_idempotent: bool) -> AppResult<CorpusRepairReport> {
    let conn = open_repair_connection(staging)?;
    let counts = repair_post_import_on_connection(&conn)?;
    let (integrity_ok, foreign_keys_ok, mut messages) = run_integrity_gates(&conn)?;
    let idempotent_second_run = if verify_idempotent {
        let second = repair_post_import_on_connection(&conn)?;
        let same_vers = second.versification_after == counts.versification_after;
        let same_strong = second.sblgnt_strong_after == counts.sblgnt_strong_after;
        if !same_vers {
            messages.push(format!(
                "idempotency failed versification: {} vs {}",
                counts.versification_after, second.versification_after
            ));
        }
        if !same_strong {
            messages.push(format!(
                "idempotency failed Strong count: {} vs {}",
                counts.sblgnt_strong_after, second.sblgnt_strong_after
            ));
        }
        same_vers && same_strong
    } else {
        true
    };
    drop(conn);
    Ok(CorpusRepairReport {
        staging_path: staging.display().to_string(),
        counts,
        integrity_ok,
        foreign_keys_ok,
        idempotent_second_run,
        messages,
    })
}

pub fn activate_validated_staging(main: &Path, staging: &Path) -> AppResult<PathBuf> {
    if !staging.is_file() {
        return Err(AppError::msg(format!("Staging missing: {}", staging.display())));
    }
    let backup = main.with_extension("sqlite.pre-repair");
    if main.exists() {
        sqlite_file_backup(main, &backup).map_err(AppError::from)?;
    }
    atomic_replace_staging(main, staging)?;
    Ok(backup)
}