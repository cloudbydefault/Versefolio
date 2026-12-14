use crate::corpus::manifest::{manifests_differ, read_corpus_manifest, CorpusManifest};
use crate::db::{open_connection, sqlite_file_backup};
use crate::db::scripture::{migrate_scripture, needs_seed, seed_demo_corpus, validate_full_corpus};
use crate::db::workspace::backup_workspace_db;
use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{App, Manager};

#[derive(Debug, Clone, serde::Serialize)]
pub struct CorpusUpgradeReport {
    pub upgraded: bool,
    pub workspace_backed_up: bool,
    pub captures_checked: u32,
    pub captures_unresolved: u32,
    pub message: String,
}

pub fn bundled_corpus_path(app: &App) -> Option<PathBuf> {
    app.path()
        .resource_dir()
        .ok()
        .map(|d| d.join("scripture.sqlite"))
        .filter(|p| p.is_file())
}

pub fn prepare_scripture_database(
    app: &App,
    scripture_path: &Path,
    workspace_path: &Path,
) -> AppResult<CorpusUpgradeReport> {
    fs::create_dir_all(
        scripture_path
            .parent()
            .ok_or_else(|| AppError::msg("Invalid scripture path"))?,
    )?;

    let bundled = bundled_corpus_path(app);
    let mut report = CorpusUpgradeReport {
        upgraded: false,
        workspace_backed_up: false,
        captures_checked: 0,
        captures_unresolved: 0,
        message: String::new(),
    };

    if scripture_path.exists() {
        let installed_conn = open_connection(scripture_path)?;
        migrate_scripture(&installed_conn)?;
        if let Some(ref bundle) = bundled {
            let installed_m = read_corpus_manifest(&installed_conn).ok();
            let bundle_conn = open_connection(bundle)?;
            migrate_scripture(&bundle_conn)?;
            if let (Some(inst), Ok(bun)) = (installed_m, read_corpus_manifest(&bundle_conn)) {
                if manifests_differ(&inst, &bun) {
                    report = upgrade_to_bundle(scripture_path, workspace_path, bundle, &inst, &bun)?;
                    return Ok(report);
                }
            }
        }
        if needs_seed(&open_connection(scripture_path)?)? {
            if let Some(ref bundle) = bundled {
                fs::copy(bundle, scripture_path)?;
                report.upgraded = true;
                report.message = "Installed bundled full corpus.".into();
            } else {
                seed_demo_corpus(&open_connection(scripture_path)?)?;
                report.message = "Seeded demo fixture (no bundled corpus).".into();
            }
        } else {
            report.message = "Using existing scripture database.".into();
        }
        return Ok(report);
    }

    if let Some(ref bundle) = bundled {
        fs::copy(bundle, scripture_path)?;
        let conn = open_connection(scripture_path)?;
        migrate_scripture(&conn)?;
        validate_full_corpus(&conn)?;
        report.upgraded = true;
        report.message = "Installed bundled full corpus.".into();
    } else {
        let conn = open_connection(scripture_path)?;
        migrate_scripture(&conn)?;
        seed_demo_corpus(&conn)?;
        report.message = "Seeded demo fixture (development build).".into();
    }
    Ok(report)
}

pub fn upgrade_to_bundle(
    scripture_path: &Path,
    workspace_path: &Path,
    bundle: &Path,
    _from: &CorpusManifest,
    to: &CorpusManifest,
) -> AppResult<CorpusUpgradeReport> {
    let staging = scripture_path.with_extension("sqlite.staging");
    if staging.exists() {
        fs::remove_file(&staging)?;
    }
    fs::copy(bundle, &staging)?;

    let staging_conn = open_connection(&staging)?;
    migrate_scripture(&staging_conn)?;
    validate_full_corpus(&staging_conn)?;

    if workspace_path.exists() {
        backup_workspace_db(workspace_path)?;
    }

    let backup_path = scripture_path.with_extension("sqlite.pre-upgrade");
    if scripture_path.exists() {
        sqlite_file_backup(scripture_path, &backup_path).map_err(AppError::from)?;
    }

    if let Err(e) = atomic_replace_staging(scripture_path, &staging) {
        if backup_path.exists() {
            let _ = fs::copy(&backup_path, scripture_path);
        }
        return Err(e);
    }

    let scripture = open_connection(scripture_path)?;
    let workspace = open_connection(workspace_path)?;
    let (checked, unresolved) = verify_captures(&scripture, &workspace)?;

    let from_label = if _from.is_demo {
        "demo corpus"
    } else {
        "previous full corpus"
    };
    Ok(CorpusUpgradeReport {
        upgraded: true,
        workspace_backed_up: workspace_path.exists(),
        captures_checked: checked,
        captures_unresolved: unresolved,
        message: format!(
            "Upgraded {from_label} to parser {} / fingerprint {}… (gen {}). {unresolved} of {checked} captured verse(s) unresolved.",
            to.parser_version,
            &to.content_fingerprint[..to.content_fingerprint.len().min(12)],
            to.corpus_generation
        ),
    })
}

pub fn atomic_replace_staging(dest: &Path, staging: &Path) -> AppResult<()> {
    let tmp = dest.with_extension("sqlite.replacing");
    if tmp.exists() {
        fs::remove_file(&tmp)?;
    }
    fs::rename(staging, &tmp)?;
    fs::rename(&tmp, dest)?;
    Ok(())
}

fn verse_exists(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM verses
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
        rusqlite::params![edition_id, osis_id, chapter, verse],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub fn verify_captures(scripture: &Connection, workspace: &Connection) -> AppResult<(u32, u32)> {
    let mut stmt = workspace.prepare(
        "SELECT edition_id, osis_id, chapter, verse FROM space_item_verses",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, u32>(2)?,
            row.get::<_, u32>(3)?,
        ))
    })?;
    let mut checked = 0u32;
    let mut unresolved = 0u32;
    for row in rows {
        let (ed, osis, ch, v) = row?;
        checked += 1;
        if !verse_exists(scripture, &ed, &osis, ch, v)? {
            unresolved += 1;
        }
    }
    workspace.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('last_corpus_upgrade_verified', datetime('now'))",
        [],
    )?;
    workspace.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('capture_unresolved_count', ?1)",
        rusqlite::params![unresolved.to_string()],
    )?;
    Ok((checked, unresolved))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::scripture::seed_demo_corpus;
    use crate::db::workspace::migrate_workspace;
    use tempfile::tempdir;

    #[test]
    fn verifies_captures_against_scripture() {
        let dir = tempdir().unwrap();
        let scripture_path = dir.path().join("scripture.sqlite");
        let workspace_path = dir.path().join("workspace.sqlite");
        let scripture = open_connection(&scripture_path).unwrap();
        migrate_scripture(&scripture).unwrap();
        seed_demo_corpus(&scripture).unwrap();
        let workspace = open_connection(&workspace_path).unwrap();
        migrate_workspace(&workspace).unwrap();
        let (checked, unresolved) = verify_captures(&scripture, &workspace).unwrap();
        assert_eq!(checked, 0);
        assert_eq!(unresolved, 0);
    }
}