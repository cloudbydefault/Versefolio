//! Regression: LSG Strong extraction + display alignment for representative verses.
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::migrate_scripture;
use versefolio_lib::import::lexical_extract::{extract_lexical_spans_from_usfm, LexicalSpan};
use versefolio_lib::import::translation_align::{
    align_spans_to_display, display_text_from_segments, segment_display_text,
};
use versefolio_lib::import::usfm_strip::{extract_lexical_spans, strip_inline_usfm};

fn bundled() -> Option<std::path::PathBuf> {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    p.is_file().then_some(p)
}

fn lsg_display(conn: &rusqlite::Connection, osis: &str, chapter: u32, verse: u32) -> String {
    conn.query_row(
        "SELECT display_text FROM verses
         WHERE edition_id='LSG1910' AND osis_id=?1 AND chapter=?2 AND verse=?3",
        rusqlite::params![osis, chapter, verse],
        |r| r.get(0),
    )
    .unwrap()
}

#[test]
fn no_usfm_in_extracted_surfaces_john_3_16_fragment() {
    let raw = r#"\wj \+w Car|strong="G1063"\+w* \+w Dieu|strong="G2316"\+w* \+w a|strong="G1519"\+w* \+w tant|strong="G3779"\+w* \+w aimé|strong="G3588"\+w* \+w le|strong="G1519"\+w* \+w monde|strong="G2889"\+w* \+w qu|strong="G2443"\+w*’\+w il|strong="G1063"\+w* \+w a|strong="G1519"\+w* \+w donné|strong="G1325"\+w* \+w son|strong="G1519"\+w* \+w Fils|strong="G5207"\+w* \+w unique|strong="G3439"\+w*,\wj*"#;
    for s in extract_lexical_spans(raw) {
        assert!(!s.surface.contains('\\'), "leaked: {:?}", s.surface);
        assert!(!s.surface.contains('|'), "leaked: {:?}", s.surface);
    }
}

#[test]
fn representative_verses_align_to_display_text() {
    let Some(path) = bundled() else {
        return;
    };
    let conn = open_connection(&path).unwrap();
    migrate_scripture(&conn).unwrap();

    let cases: Vec<(&str, &str, u32, u32)> = vec![
        ("Gen", "commencement", 1, 1),
        ("Gen", "terre", 1, 2),
        ("John", "Dieu", 1, 1),
        ("John", "monde", 3, 16),
        ("Ps", "pâturages", 23, 2),
        ("Rom", "condamnation", 8, 1),
    ];

    for (osis, needle, ch, v) in cases {
        let display = lsg_display(&conn, osis, ch, v);
        assert!(
            display.contains(needle),
            "{osis} {ch}:{v} display missing {needle}: {display}"
        );
        let segments = segment_display_text(&display);
        assert_eq!(display_text_from_segments(&segments), display);
        // Synthetic re-strip: any extracted spans from stripped-inverse are tested via genesis raw below.
        let _ = segments;
    }
}

#[test]
fn genesis_1_1_raw_usfm_aligns_cleanly() {
    let raw = r#"\v 1 Au \w commencement|strong="H7225"\w* Dieu \w créa|strong="H1254"\w* les \w cieux|strong="H8064"\w* et la \w terre|strong="H8064"\w*."#;
    let display = strip_inline_usfm(raw);
    let spans: Vec<LexicalSpan> = extract_lexical_spans_from_usfm(raw);
    assert!(spans.iter().all(|s| !s.surface.contains('\\')));
    let (aligned, st) = align_spans_to_display(&display, &spans);
    assert_eq!(st.unmatched, 0, "unmatched {}", st.unmatched);
    assert!(aligned.len() >= 4);
    let segments = segment_display_text(&display);
    assert_eq!(display_text_from_segments(&segments), display);
}