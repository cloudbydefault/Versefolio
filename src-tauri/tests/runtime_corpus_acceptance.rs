//! Engineering acceptance checks for the activated full corpus (not manual GUI).
use std::path::PathBuf;
use versefolio_lib::corpus::manifest::read_corpus_manifest;
use versefolio_lib::db::lexical::{lexicon_lookup, search_strong_occurrences};
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::{library_diagnostics, migrate_scripture, search_page};

/// Pinned at Milestone 0.2.2 activation — update only when the bundled corpus is intentionally replaced.
const EXPECTED_FINGERPRINT: &str =
    "942147dbdce69ac9d552f63e29c20543cbb5b685df9530c87e67f296181df1aa";
const EXPECTED_PARSER: &str = "0.1.2-usfm-2";

fn bundled_corpus() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    p.is_file().then_some(p)
}

#[test]
fn activated_corpus_fingerprint_and_schema() {
    let Some(path) = bundled_corpus() else {
        return;
    };
    let conn = open_connection(&path).unwrap();
    migrate_scripture(&conn).unwrap();
    let manifest = read_corpus_manifest(&conn).unwrap();
    assert_eq!(manifest.content_fingerprint, EXPECTED_FINGERPRINT);
    assert_eq!(manifest.parser_version, EXPECTED_PARSER);
    let path_str = path.display().to_string();
    let diag = library_diagnostics(
        &conn,
        versefolio_lib::db::scripture::LibraryDiagnosticsContext {
            active_corpus_path: &path_str,
            bundled_corpus_path: Some(path_str.as_str()),
            bundled_fingerprint: Some(EXPECTED_FINGERPRINT),
        },
    )
    .unwrap();
    assert_eq!(diag.scripture_schema_version, 6);
    assert!(diag.bundled_matches_installed);
    assert!(diag.greek_strong_annotated_tokens > 130_000);
}

#[test]
fn search_and_strong_occurrence_commands_match_corpus() {
    let Some(path) = bundled_corpus() else {
        return;
    };
    let conn = open_connection(&path).unwrap();
    migrate_scripture(&conn).unwrap();
    let page = search_page(&conn, "foi", Some("LSG1910"), None, None, 0, 10, false).unwrap();
    assert!(!page.hits.is_empty());
    assert!(lexicon_lookup(&conn, "g25").unwrap().is_some());
    let g25 = search_strong_occurrences(&conn, "G25", Some("SBLGNT"), 0, u32::MAX).unwrap();
    let g0025 = search_strong_occurrences(&conn, "G0025", Some("SBLGNT"), 0, u32::MAX).unwrap();
    assert_eq!(g25.len(), g0025.len());
    assert!(!g25.is_empty());
}