use rusqlite::Connection;
use std::path::PathBuf;
use versefolio_lib::db::scripture::{migrate_scripture, search_page, search_text};
use versefolio_lib::search::suggest::suggest;
use versefolio_lib::reference::parser::{load_alias_map, parse_reference};

fn corpus_path() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

#[test]
fn full_corpus_search_samples() {
    let Some(path) = corpus_path() else {
        eprintln!("skip: resources/scripture.sqlite not built");
        return;
    };
    let conn = Connection::open(path).expect("open corpus");
    migrate_scripture(&conn).unwrap();
    let aliases = load_alias_map(&conn).unwrap();
    let ref_fr = parse_reference("2 Rois 6:15", &aliases).expect("2 Rois ref");
    assert_eq!(ref_fr.osis_id, "2Kgs");
    let john = parse_reference("Jean 3:16", &aliases).expect("Jean ref");
    assert_eq!(john.osis_id, "John");

    let hits = search_text(&conn, "foi AND amour", Some("LSG1910"), 20).unwrap();
    assert!(!hits.is_empty(), "foi AND amour");
    let phrase = search_text(&conn, "\"ne crains point\"", Some("LSG1910"), 10).unwrap();
    assert!(!phrase.is_empty(), "phrase search");

    let or_hits = search_text(&conn, "foi OR amour", Some("LSG1910"), 30).unwrap();
    assert!(!or_hits.is_empty(), "OR search");

    let not_page = search_page(&conn, "amour NOT monde", Some("LSG1910"), None, None, 0, 50, false).unwrap();
    assert!(not_page.total_estimate > 0, "NOT search returns hits");

    let cases: &[(&str, &str)] = &[
        ("Melchisedk", "melchisedek"),
        ("Nebucadnetzar", "nebucadnetsar"),
        ("lisedek", "melchisedek"),
        ("Elisee", "elisee"),
        ("Habakuk", "habacuc"),
    ];
    for (typo, expected_substr) in cases {
        let sug = suggest(&conn, typo, Some("LSG1910"), 12).unwrap();
        assert!(
            !sug.is_empty(),
            "suggest empty for {typo}: {:?}",
            sug
        );
        let exp = expected_substr.to_ascii_lowercase();
        assert!(
            sug.iter().any(|s| normalize_suggest(&s.text).contains(&exp)),
            "suggest for {typo}: {:?}",
            sug
        );
    }
}

fn normalize_suggest(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}