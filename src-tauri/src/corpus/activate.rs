use crate::corpus::manifest::{manifests_differ, read_corpus_manifest, CorpusManifest};
use crate::db::translation_annotations::{
    copy_translation_annotations, prune_translation_annotations_against_corpus,
};
use crate::db::remove_sqlite_sidecars;
use crate::db::{open_connection, open_readonly_connection, sqlite_file_backup};
use crate::db::scripture::{
    is_demo_fixture, migrate_scripture, needs_seed, seed_demo_corpus, validate_full_corpus,
};
use crate::db::workspace::{backup_workspace_db, migrate_workspace};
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

/// Project-bundled corpus used in development when Tauri `resource_dir()` has no copy.
pub fn development_bundled_corpus_path() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
        return p.is_file().then_some(p);
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

pub fn resolve_bundled_corpus_path(app: Option<&App>) -> Option<PathBuf> {
    if let Some(app) = app {
        if let Ok(dir) = app.path().resource_dir() {
            let p = dir.join("scripture.sqlite");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if let Ok(env) = std::env::var("VERSEFOLIO_BUNDLED_CORPUS") {
        let p = PathBuf::from(env);
        if p.is_file() {
            return Some(p);
        }
    }
    development_bundled_corpus_path()
}

pub fn bundled_corpus_path(app: &App) -> Option<PathBuf> {
    resolve_bundled_corpus_path(Some(app))
}

fn bundled_manifest(path: &Path) -> AppResult<CorpusManifest> {
    let conn = open_readonly_connection(path)?;
    migrate_scripture(&conn)?;
    validate_full_corpus(&conn)?;
    read_corpus_manifest(&conn)
}

fn installed_upgrade_from(
    installed: &Connection,
    bundled_m: &CorpusManifest,
) -> AppResult<CorpusManifest> {
    if let Ok(inst) = read_corpus_manifest(installed) {
        if manifests_differ(&inst, bundled_m) {
            return Ok(inst);
        }
        return Err(AppError::msg("installed corpus already matches bundle"));
    }
    let demo = is_demo_fixture(installed)?;
    if demo {
        return Ok(CorpusManifest {
            parser_version: String::new(),
            content_fingerprint: String::new(),
            corpus_generation: 0,
            is_demo: true,
        });
    }
    Err(AppError::msg(
        "installed import_manifest unreadable and corpus is not marked demo",
    ))
}

fn should_upgrade_installed(
    installed: &Connection,
    bundle: &Path,
) -> AppResult<Option<(CorpusManifest, CorpusManifest)>> {
    let bundled_m = bundled_manifest(bundle)?;
    if bundled_m.is_demo {
        return Ok(None);
    }
    let from = match installed_upgrade_from(installed, &bundled_m) {
        Ok(m) => m,
        Err(_) => return Ok(None),
    };
    Ok(Some((from, bundled_m)))
}

pub fn prepare_scripture_database(
    app: &App,
    scripture_path: &Path,
    workspace_path: &Path,
) -> AppResult<CorpusUpgradeReport> {
    prepare_scripture_database_at_paths(
        resolve_bundled_corpus_path(Some(app)).as_deref(),
        scripture_path,
        workspace_path,
    )
}

pub fn prepare_scripture_database_at_paths(
    bundled: Option<&Path>,
    scripture_path: &Path,
    workspace_path: &Path,
) -> AppResult<CorpusUpgradeReport> {
    fs::create_dir_all(
        scripture_path
            .parent()
            .ok_or_else(|| AppError::msg("Invalid scripture path"))?,
    )?;

    let mut report = CorpusUpgradeReport {
        upgraded: false,
        workspace_backed_up: false,
        captures_checked: 0,
        captures_unresolved: 0,
        message: String::new(),
    };

    if scripture_path.exists() {
        {
            let installed_conn = open_connection(scripture_path)?;
            migrate_scripture(&installed_conn)?;

            if let Some(bundle) = bundled {
                if let Some((from, to)) = should_upgrade_installed(&installed_conn, bundle)? {
                    drop(installed_conn);
                    report =
                        upgrade_to_bundle(scripture_path, workspace_path, bundle, &from, &to)?;
                    return Ok(report);
                }
            }
        }

        let installed_demo = is_demo_fixture(&open_connection(scripture_path)?)?;
        if installed_demo {
            if bundled.is_some() {
                return Err(AppError::msg(
                    "Demo fixture is still active after a bundled full corpus was found. \
                     Corpus upgrade did not run — check application logs.",
                ));
            }
            #[cfg(not(debug_assertions))]
            {
                return Err(AppError::msg(
                    "The active library is the demo fixture but no bundled full corpus was found in this build. \
                     Reinstall from a release that includes scripture.sqlite.",
                ));
            }
            #[cfg(debug_assertions)]
            {
                report.message = "Demo fixture remains active: bundled full corpus not found (place scripture.sqlite under src-tauri/resources/).".into();
                return Ok(report);
            }
        }

        if needs_seed(&open_connection(scripture_path)?)? {
            if let Some(bundle) = bundled {
                fs::copy(bundle, scripture_path)?;
                let conn = open_connection(scripture_path)?;
                migrate_scripture(&conn)?;
                validate_full_corpus(&conn)?;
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

    if let Some(bundle) = bundled {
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
    let annotations_backup = if scripture_path.exists() {
        let installed = open_connection(scripture_path)?;
        migrate_scripture(&installed)?;
        copy_translation_annotations(&installed).ok()
    } else {
        None
    };

    let staging = scripture_path.with_extension("sqlite.staging");
    if staging.exists() {
        fs::remove_file(&staging)?;
    }
    fs::copy(bundle, &staging)?;

    let staging_conn = open_connection(&staging)?;
    migrate_scripture(&staging_conn)?;
    validate_full_corpus(&staging_conn)?;
    if let Some(rows) = annotations_backup {
        if !rows.is_empty() {
            crate::db::translation_annotations::restore_translation_annotations(&staging_conn, &rows)?;
            if _from.content_fingerprint != to.content_fingerprint {
                let editions: std::collections::HashSet<String> =
                    rows.iter().map(|r| r.edition_id.clone()).collect();
                for edition_id in editions {
                    let _ =
                        prune_translation_annotations_against_corpus(&staging_conn, &edition_id);
                }
            }
        }
    }
    drop(staging_conn);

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
            remove_sqlite_sidecars(scripture_path);
        }
        return Err(e);
    }

    let scripture = open_connection(scripture_path)?;
    migrate_scripture(&scripture)?;
    let after = read_corpus_manifest(&scripture)?;
    if after.content_fingerprint != to.content_fingerprint {
        return Err(AppError::msg(format!(
            "Corpus activation failed: installed fingerprint {} does not match bundle {}",
            after.content_fingerprint, to.content_fingerprint
        )));
    }

    let workspace = open_connection(workspace_path)?;
    migrate_workspace(&workspace)?;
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
    remove_sqlite_sidecars(dest);
    let tmp = dest.with_extension("sqlite.replacing");
    if tmp.exists() {
        fs::remove_file(&tmp)?;
        remove_sqlite_sidecars(&tmp);
    }
    fs::rename(staging, &tmp)?;
    remove_sqlite_sidecars(staging);
    fs::rename(&tmp, dest)?;
    remove_sqlite_sidecars(&tmp);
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

    #[test]
    fn demo_upgrades_when_project_bundle_present() {
        let Some(bundle) = development_bundled_corpus_path() else {
            eprintln!("skip: no src-tauri/resources/scripture.sqlite");
            return;
        };
        let dir = tempdir().unwrap();
        let scripture_path = dir.path().join("scripture.sqlite");
        let workspace_path = dir.path().join("workspace.sqlite");
        let conn = open_connection(&scripture_path).unwrap();
        migrate_scripture(&conn).unwrap();
        seed_demo_corpus(&conn).unwrap();
        assert!(is_demo_fixture(&conn).unwrap());
        drop(conn);

        let report =
            prepare_scripture_database_at_paths(Some(&bundle), &scripture_path, &workspace_path)
                .unwrap();
        assert!(report.upgraded, "{}", report.message);
        let after = open_connection(&scripture_path).unwrap();
        migrate_scripture(&after).unwrap();
        assert!(!is_demo_fixture(&after).unwrap());
        validate_full_corpus(&after).unwrap();
        let m = read_corpus_manifest(&after).unwrap();
        let expected = bundled_manifest(&bundle).unwrap();
        assert_eq!(m.content_fingerprint, expected.content_fingerprint);
    }
}