use std::path::PathBuf;
use versefolio_lib::db::translation_annotations::{clear_edition, import_jsonl, validate_jsonl};
use versefolio_lib::import::osis::CANONICAL_ORDER;

#[test]
fn validate_and_roundtrip_jsonl_when_present() {
    let jsonl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    if !jsonl.is_file() {
        return;
    }
    let report = validate_jsonl(&jsonl, "LSG1910").unwrap();
    assert!(report.valid, "{:?}", report.errors);
    assert!(report.annotated_word_count > 1000);
    let db = tempfile::NamedTempFile::new().unwrap();
    let conn = versefolio_lib::db::open_connection(db.path()).unwrap();
    versefolio_lib::db::scripture_schema::ensure_schema_v2(&conn).unwrap();
    versefolio_lib::db::scripture::migrate_scripture(&conn).unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES ('LSG1910', 'LSG', 'fr', 'osis', 'pd', '')",
        [],
    )
    .unwrap();
    for osis in CANONICAL_ORDER {
        conn.execute(
            "INSERT OR IGNORE INTO books (osis_id, name_en, name_fr, testament, order_index)
             VALUES (?1, ?1, ?1, 'OT', 1)",
            rusqlite::params![osis],
        )
        .unwrap();
    }
    let n = import_jsonl(&conn, "LSG1910", &jsonl).unwrap();
    assert_eq!(n, report.annotated_word_count);
    let cleared = clear_edition(&conn, "LSG1910").unwrap();
    assert_eq!(cleared, n);
}