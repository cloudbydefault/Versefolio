use std::fs;
use std::path::PathBuf;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::migrate_scripture;
use versefolio_lib::db::translation_annotations::{edition_has_annotations, import_jsonl};

fn bundled_corpus() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    p.is_file().then_some(p)
}

#[test]
fn import_lsg_jsonl_when_present() {
    let Some(bundle) = bundled_corpus() else {
        return;
    };
    let jsonl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    if !jsonl.is_file() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("scripture.sqlite");
    fs::copy(bundle, &db_path).unwrap();
    let conn = open_connection(&db_path).unwrap();
    migrate_scripture(&conn).unwrap();
    let n = import_jsonl(&conn, "LSG1910", &jsonl).unwrap();
    assert!(n > 1000, "expected annotated words, got {n}");
    assert!(edition_has_annotations(&conn, "LSG1910").unwrap());
}