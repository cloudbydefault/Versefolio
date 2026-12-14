use versefolio_lib::diagnostics_cache::DiagnosticsCache;
use versefolio_lib::models::LibraryDiagnostics;

#[test]
fn diagnostics_cache_invalidates_stored_entry() {
    let cache = DiagnosticsCache::new();
    let diag = LibraryDiagnostics {
        editions: vec![],
        parser_version: None,
        source_zip_note: None,
        content_fingerprint: "fp".into(),
        scripture_schema_version: 6,
        is_demo_fixture: false,
        bundled_corpus_path: None,
        active_corpus_path: "/tmp/s.sqlite".into(),
        bundled_content_fingerprint: None,
        bundled_matches_installed: true,
        hebrew_token_count: 1,
        greek_token_count: 2,
        greek_strong_annotated_tokens: 3,
        translation_annotations: vec![],
    };
    cache.store(diag);
    assert!(cache.get().is_some());
    let rev = cache.revision();
    cache.invalidate();
    assert!(cache.get().is_none());
    assert!(cache.revision() > rev);
}