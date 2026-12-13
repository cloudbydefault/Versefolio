use std::path::PathBuf;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture_schema::{ensure_schema_v2, migrate_scripture};
use versefolio_lib::db::translation_annotations::{edition_has_annotations, import_jsonl};
use versefolio_lib::import::osis::CANONICAL_ORDER;

#[test]
fn import_lsg_jsonl_when_present() {
    let jsonl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    if !jsonl.is_file() {
        return;
    }
    let db = tempfile::NamedTempFile::new().unwrap();
    let conn = open_connection(db.path()).unwrap();
    migrate_scripture(&conn).unwrap();
    ensure_schema_v2(&conn).unwrap();
    for osis in CANONICAL_ORDER {
        conn.execute(
            "INSERT OR IGNORE INTO books (osis_id, name_en, name_fr, testament, order_index)
             VALUES (?1, ?1, ?1, 'OT', 1)",
            rusqlite::params![osis],
        )
        .unwrap();
    }
    conn.execute(
        "INSERT OR REPLACE INTO editions (id, label, language, versification, license_note, source_url)
         VALUES ('LSG1910', 'LSG', 'fr', 'osis', 'pd', '')",
        [],
    )
    .unwrap();
    let n = import_jsonl(&conn, "LSG1910", &jsonl).unwrap();
    assert!(n > 1000, "expected annotated words, got {n}");
    assert!(edition_has_annotations(&conn, "LSG1910").unwrap());
}