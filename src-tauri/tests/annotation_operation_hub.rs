use std::sync::atomic::Ordering;
use versefolio_lib::annotation_operation::{AnnotationOpKind, AnnotationOperationHub};
use versefolio_lib::db::translation_annotations_job::JsonlScanStats;
use versefolio_lib::models::{
    TranslationAnnotationCorpusCheck, TranslationAnnotationValidation,
};

fn empty_stats() -> JsonlScanStats {
    JsonlScanStats {
        validation: TranslationAnnotationValidation {
            path: "/tmp/x.jsonl".into(),
            edition_id: "LSG1910".into(),
            lines_ok: 1,
            lines_skipped_edition: 0,
            annotated_word_count: 1,
            annotated_verse_count: 1,
            errors: vec![],
            valid: true,
            corpus_check: None,
        },
        corpus_check: TranslationAnnotationCorpusCheck {
            compatible: true,
            matched_verses: 1,
            unmatched_verses: 0,
            source_annotation_records: 1,
            matched_words: 1,
            unmatched_words: 0,
            ambiguous_words: 0,
            errors: vec![],
        },
        staging_rows: 1,
        digest: "abc".into(),
    }
}

#[test]
fn hub_rejects_duplicate_operations() {
    let hub = AnnotationOperationHub::new();
    let _ = hub.try_begin("op-1", AnnotationOpKind::Validate).unwrap();
    assert!(hub.try_begin("op-2", AnnotationOpKind::Replace).is_err());
    hub.finish();
    assert!(hub.try_begin("op-3", AnnotationOpKind::Remove).is_ok());
}

#[test]
fn hub_pending_replace_requires_matching_digest() {
    let hub = AnnotationOperationHub::new();
    hub.set_pending_replace("/a.jsonl".into(), "digest-a".into(), empty_stats());
    assert!(hub.take_pending_replace("/a.jsonl", "digest-a").is_some());
    assert!(hub.take_pending_replace("/a.jsonl", "digest-a").is_none());
    hub.set_pending_replace("/b.jsonl".into(), "digest-b".into(), empty_stats());
    assert!(hub.take_pending_replace("/a.jsonl", "digest-a").is_none());
}

#[test]
fn hub_cancel_flag_is_observable() {
    let hub = AnnotationOperationHub::new();
    let cancel = hub.try_begin("op", AnnotationOpKind::Validate).unwrap();
    assert!(!cancel.load(Ordering::SeqCst));
    hub.request_cancel();
    assert!(cancel.load(Ordering::SeqCst));
    hub.finish();
}