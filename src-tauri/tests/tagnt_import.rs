use std::path::PathBuf;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture_schema::{ensure_schema_v2, migrate_scripture};
use versefolio_lib::import::osis::CANONICAL_ORDER;
use versefolio_lib::import::stepbible::tokens::{
    import_tagnt_na28_research, register_original_editions,
};
use rusqlite::params;

#[test]
fn tagnt_import_mat_jhn_counts() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/sources/stepbible");
    let path = dir.join("TAGNT-Mat-Jhn.txt");
    if !path.is_file() {
        return;
    }
    let db = tempfile::NamedTempFile::new().unwrap();
    let conn = open_connection(db.path()).unwrap();
    migrate_scripture(&conn).unwrap();
    ensure_schema_v2(&conn).unwrap();
    for osis in CANONICAL_ORDER {
        conn.execute(
            "INSERT OR IGNORE INTO books (osis_id, name_en, name_fr, testament, order_index)
             VALUES (?1, ?1, ?1, 'NT', 1)",
            params![osis],
        )
        .unwrap();
    }
    register_original_editions(&conn).unwrap();
    let n = import_tagnt_na28_research(&conn, &[path]).unwrap();
    assert!(n > 10_000, "expected many Greek tokens, got {n}");
}