use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::migrate_scripture;
use versefolio_lib::db::translation_annotations_job::{
    activate_staging_replacement, scan_jsonl, staging_row_count,
};

fn bundled_and_jsonl() -> Option<(PathBuf, PathBuf)> {
    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    let jsonl =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    (corpus.is_file() && jsonl.is_file()).then_some((corpus, jsonl))
}

#[test]
fn replace_uses_staging_without_rescan_when_pending_stats_match() {
    let Some((corpus, jsonl)) = bundled_and_jsonl() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let scripture = dir.path().join("scripture.sqlite");
    let workspace = dir.path().join("workspace.sqlite");
    fs::copy(&corpus, &scripture).unwrap();
    versefolio_lib::db::workspace::migrate_workspace(&open_connection(&workspace).unwrap()).unwrap();

    let cancel = Arc::new(AtomicBool::new(false));
    let stats = scan_jsonl(
        &scripture,
        "LSG1910",
        &jsonl,
        "test",
        "validate",
        true,
        cancel.clone(),
        |_| {},
    )
    .unwrap();
    assert!(stats.staging_rows > 100_000);

    let t0 = Instant::now();
    let n = activate_staging_replacement(
        &scripture,
        &workspace,
        "LSG1910",
        &jsonl,
        &stats,
        "activate",
        cancel,
        |_| {},
    )
    .unwrap();
    let ms = t0.elapsed().as_millis();
    eprintln!("activate_staging_replacement_ms={ms} rows={n}");
    assert_eq!(n, stats.staging_rows);
    assert!(
        ms < 15_000,
        "table swap activate should complete in under 15s debug, was {ms}ms"
    );

    let conn = open_connection(&scripture).unwrap();
    let live: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id='LSG1910'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(live as u64, n);
    assert_eq!(staging_row_count(&conn, "LSG1910").unwrap(), 0);
}

#[test]
fn remove_then_validate_staging_populates_again() {
    let Some((corpus, jsonl)) = bundled_and_jsonl() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let scripture = dir.path().join("scripture.sqlite");
    let workspace = dir.path().join("workspace.sqlite");
    fs::copy(&corpus, &scripture).unwrap();
    migrate_scripture(&open_connection(&scripture).unwrap()).unwrap();
    versefolio_lib::db::workspace::migrate_workspace(&open_connection(&workspace).unwrap()).unwrap();

    let cancel = Arc::new(AtomicBool::new(false));
    let stats = scan_jsonl(
        &scripture,
        "LSG1910",
        &jsonl,
        "v",
        "validate",
        true,
        cancel.clone(),
        |_| {},
    )
    .unwrap();
    activate_staging_replacement(
        &scripture,
        &workspace,
        "LSG1910",
        &jsonl,
        &stats,
        "a",
        cancel.clone(),
        |_| {},
    )
    .unwrap();

    versefolio_lib::db::translation_annotations_job::remove_edition_job(
        &scripture,
        &workspace,
        "LSG1910",
        "rm",
        |_| {},
    )
    .unwrap();

    let stats2 = scan_jsonl(
        &scripture,
        "LSG1910",
        &jsonl,
        "v2",
        "validate",
        true,
        cancel,
        |_| {},
    )
    .unwrap();
    assert!(stats2.staging_rows > 100_000);
}