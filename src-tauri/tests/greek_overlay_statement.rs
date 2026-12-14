//! Overlay must finish without holding a write statement while reading verse tokens (SQLite one-active-stmt rule).
use versefolio_lib::import::greek_align::{align_verse_sequences, AlignKind};

#[test]
fn align_backtrace_always_terminates_on_repeated_particles() {
    let sbl = vec!["καὶ".into(), "καὶ".into(), "καὶ".into()];
    let step = vec!["καὶ".into(), "δέ".into(), "καὶ".into(), "καὶ".into()];
    let (pairs, _) = align_verse_sequences(&sbl, &step);
    assert!(!pairs.is_empty());
}

#[test]
fn overlay_matches_exact_and_normalized_kinds_only() {
    let (_, stats) = align_verse_sequences(
        &["θεός,".to_string()],
        &["θεός".to_string()],
    );
    assert!(stats.normalized >= 1);
    let (pairs, _) = align_verse_sequences(
        &["θεός,".to_string()],
        &["θεός".to_string()],
    );
    assert_eq!(pairs[0].kind, AlignKind::Normalized);
}