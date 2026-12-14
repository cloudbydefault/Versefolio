//! Strong id normalization via the same DB functions the app invokes (not raw SQL).
use std::path::PathBuf;
use versefolio_lib::db::lexical::{lexicon_lookup, lexicon_occurrences, search_strong_occurrences};
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::migrate_scripture;

fn corpus() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    p.is_file().then_some(p)
}

fn count_occurrences(conn: &rusqlite::Connection, strong: &str) -> u32 {
    search_strong_occurrences(conn, strong, Some("SBLGNT"), 0, u32::MAX)
        .unwrap()
        .len() as u32
}

#[test]
fn g25_g0025_and_lowercase_equivalent_occurrences() {
    let Some(path) = corpus() else {
        return;
    };
    let conn = open_connection(&path).unwrap();
    migrate_scripture(&conn).unwrap();
    let a = count_occurrences(&conn, "G0025");
    let b = count_occurrences(&conn, "G25");
    let c = count_occurrences(&conn, "g25");
    assert!(a > 0, "G0025 should have SBLGNT hits");
    assert_eq!(a, b);
    assert_eq!(b, c);
}

#[test]
fn g26_and_g3056_lexicon_and_occurrence_counts() {
    let Some(path) = corpus() else {
        return;
    };
    let conn = open_connection(&path).unwrap();
    migrate_scripture(&conn).unwrap();
    for id in ["G26", "G0026", "G3056"] {
        assert!(
            lexicon_lookup(&conn, id).unwrap().is_some(),
            "lexicon lookup {id}"
        );
    }
    assert_eq!(count_occurrences(&conn, "G26"), count_occurrences(&conn, "G0026"));
    let occ = lexicon_occurrences(&conn, "G3056").unwrap();
    let sum: u64 = occ.iter().map(|o| o.word_count).sum();
    assert!(sum >= count_occurrences(&conn, "G3056") as u64);
}

#[test]
fn hebrew_strong_forms() {
    let Some(path) = corpus() else {
        return;
    };
    let conn = open_connection(&path).unwrap();
    migrate_scripture(&conn).unwrap();
    assert!(lexicon_lookup(&conn, "H7225").unwrap().is_some());
    assert!(lexicon_lookup(&conn, "h1254").unwrap().is_some());
}