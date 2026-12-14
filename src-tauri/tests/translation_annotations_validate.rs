use std::fs;
use std::path::PathBuf;
use versefolio_lib::db::scripture::{migrate_scripture, seed_demo_corpus};
use versefolio_lib::db::translation_annotations::{
    clear_edition, import_jsonl, validate_jsonl, validate_jsonl_with_corpus,
};

fn bundled_corpus() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    p.is_file().then_some(p)
}

#[test]
fn import_blocked_on_demo_fixture() {
    let jsonl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    if !jsonl.is_file() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("scripture.sqlite");
    let conn = versefolio_lib::db::open_connection(&db_path).unwrap();
    migrate_scripture(&conn).unwrap();
    seed_demo_corpus(&conn).unwrap();
    assert!(import_jsonl(&conn, "LSG1910", &jsonl).is_err());
    let v = validate_jsonl_with_corpus(&conn, &jsonl, "LSG1910").unwrap();
    assert!(!v.valid);
}

#[test]
fn validate_and_roundtrip_jsonl_when_present() {
    let Some(bundle) = bundled_corpus() else {
        return;
    };
    let jsonl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    if !jsonl.is_file() {
        return;
    }
    let report = validate_jsonl(&jsonl, "LSG1910").unwrap();
    assert!(report.valid, "{:?}", report.errors);
    assert!(report.annotated_word_count > 1000);
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("scripture.sqlite");
    fs::copy(bundle, &db_path).unwrap();
    let conn = versefolio_lib::db::open_connection(&db_path).unwrap();
    migrate_scripture(&conn).unwrap();
    let full = validate_jsonl_with_corpus(&conn, &jsonl, "LSG1910").unwrap();
    let n = import_jsonl(&conn, "LSG1910", &jsonl).unwrap();
    assert!(n > 10_000);
    assert!(n <= report.annotated_word_count);
    if let Some(c) = full.corpus_check {
        assert_eq!(n, c.matched_words);
    }
    let cleared = clear_edition(&conn, "LSG1910").unwrap();
    assert_eq!(cleared, n);
}