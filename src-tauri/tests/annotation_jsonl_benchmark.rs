//! Manual benchmark: `cargo test --test annotation_jsonl_benchmark --release -- --ignored --nocapture`
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::translation_annotations_job::{
    activate_staging_replacement, clear_staging, scan_jsonl,
};
use versefolio_lib::db::workspace::migrate_workspace;

fn paths() -> Option<(PathBuf, PathBuf)> {
    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    let jsonl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    (corpus.is_file() && jsonl.is_file()).then_some((corpus, jsonl))
}

#[test]
#[ignore]
fn bench_validate_and_staging_activate_on_temp_copy() {
    let Some((corpus, jsonl)) = paths() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let temp_corpus = dir.path().join("scripture.sqlite");
    fs::copy(&corpus, &temp_corpus).unwrap();
    let ws = dir.path().join("workspace.sqlite");
    let ws_conn = open_connection(&ws).unwrap();
    migrate_workspace(&ws_conn).unwrap();

    let cancel = Arc::new(AtomicBool::new(false));
    let t0 = Instant::now();
    let stats = scan_jsonl(
        &temp_corpus,
        "LSG1910",
        &jsonl,
        "bench",
        "validate",
        true,
        cancel.clone(),
        |_| {},
    )
    .unwrap();
    let validate_ms = t0.elapsed().as_millis();

    let t1 = Instant::now();
    let n = activate_staging_replacement(
        &temp_corpus,
        &ws,
        "LSG1910",
        &jsonl,
        &stats,
        "bench",
        cancel,
        |_| {},
    )
    .unwrap();
    let activate_ms = t1.elapsed().as_millis();

    let conn = open_connection(&temp_corpus).unwrap();
    clear_staging(&conn, "LSG1910").unwrap();

    eprintln!(
        "validate_ms={validate_ms} activate_ms={activate_ms} source_records={} matched_words={} unmatched_words={} staging_rows={} activated={n}",
        stats.corpus_check.source_annotation_records,
        stats.corpus_check.matched_words,
        stats.corpus_check.unmatched_words,
        stats.staging_rows,
    );
    assert!(n > 100_000);
    assert!(stats.validation.valid);
}