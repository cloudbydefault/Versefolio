use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use versefolio_lib::corpus::activate::upgrade_to_bundle;
use versefolio_lib::corpus::manifest::{manifests_differ, read_corpus_manifest};
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::migrate_scripture;
use versefolio_lib::db::translation_annotations::{
    copy_translation_annotations, edition_has_annotations, import_jsonl,
    prune_translation_annotations_against_corpus, restore_translation_annotations,
    TranslationAnnotationRow,
};
use std::path::Path;
use versefolio_lib::db::translation_annotations_job::{
    activate_staging_replacement, JsonlScanStats,
};
use versefolio_lib::db::workspace::migrate_workspace;
use versefolio_lib::models::{
    TranslationAnnotationCorpusCheck, TranslationAnnotationValidation,
};

fn bundled_path() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    p.is_file().then_some(p)
}

#[test]
fn full_upgrade_preserves_aligned_annotations_when_text_unchanged() {
    let Some(bundle) = bundled_path() else {
        return;
    };
    let jsonl =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/generated/lsg_strong_markup.jsonl");
    if !jsonl.is_file() {
        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let scripture = dir.path().join("scripture.sqlite");
    let workspace = dir.path().join("workspace.sqlite");
    fs::copy(&bundle, &scripture).unwrap();
    let conn = open_connection(&scripture).unwrap();
    migrate_scripture(&conn).unwrap();
    let n_import = import_jsonl(&conn, "LSG1910", &jsonl).unwrap();
    assert!(n_import > 10_000);
    drop(conn);

    let installed = open_connection(&scripture).unwrap();
    installed
        .execute(
            "UPDATE import_manifest SET fixture_sha256='stale-fp', parser_version='0.0-test'",
            [],
        )
        .unwrap();
    let from = read_corpus_manifest(&installed).unwrap();
    drop(installed);

    let staging_bundle = dir.path().join("bundle.sqlite");
    fs::copy(&bundle, &staging_bundle).unwrap();
    let to = read_corpus_manifest(&open_connection(&staging_bundle).unwrap()).unwrap();
    assert!(manifests_differ(&from, &to));

    migrate_workspace(&open_connection(&workspace).unwrap()).unwrap();
    let report =
        upgrade_to_bundle(&scripture, &workspace, &staging_bundle, &from, &to).unwrap();
    assert!(report.upgraded);

    let after = open_connection(&scripture).unwrap();
    let count: i64 = after
        .query_row(
            "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id='LSG1910'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count as u64, n_import);
    assert!(edition_has_annotations(&after, "LSG1910").unwrap());
}

#[test]
fn prune_removes_annotations_when_display_text_no_longer_matches() {
    let Some(bundle) = bundled_path() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("scripture.sqlite");
    fs::copy(&bundle, &db).unwrap();
    let conn = open_connection(&db).unwrap();
    migrate_scripture(&conn).unwrap();

    let row = TranslationAnnotationRow {
        annotation_key: "LSG1910:Gen.1:1:1:0".into(),
        edition_id: "LSG1910".into(),
        osis_id: "Gen".into(),
        chapter: 1,
        verse_label: "1".into(),
        word_index: 0,
        surface: "Au".into(),
        strong_ids: "H1234".into(),
        source_ref: "test".into(),
    };
    restore_translation_annotations(&conn, std::slice::from_ref(&row)).unwrap();

    conn.execute(
        "UPDATE verses SET display_text = 'Completely different opening words.'
         WHERE edition_id='LSG1910' AND osis_id='Gen' AND chapter=1 AND verse_label='1'",
        [],
    )
    .unwrap();

    let removed = prune_translation_annotations_against_corpus(&conn, "LSG1910").unwrap();
    assert_eq!(removed, 1);
    assert!(!edition_has_annotations(&conn, "LSG1910").unwrap());
}

#[test]
fn staging_replace_failure_keeps_live_annotation_rows() {
    let Some(bundle) = bundled_path() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let scripture = dir.path().join("scripture.sqlite");
    let workspace = dir.path().join("workspace.sqlite");
    fs::copy(&bundle, &scripture).unwrap();
    let conn = open_connection(&scripture).unwrap();
    migrate_scripture(&conn).unwrap();
    restore_translation_annotations(
        &conn,
        &[TranslationAnnotationRow {
            annotation_key: "LSG1910:Gen.1:1:1:0".into(),
            edition_id: "LSG1910".into(),
            osis_id: "Gen".into(),
            chapter: 1,
            verse_label: "1".into(),
            word_index: 0,
            surface: "Au".into(),
            strong_ids: "H1".into(),
            source_ref: "test".into(),
        }],
    )
    .unwrap();
    drop(conn);

    let stats = JsonlScanStats {
        validation: TranslationAnnotationValidation {
            path: "/tmp/none.jsonl".into(),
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
        staging_rows: 0,
        digest: "test".into(),
    };

    migrate_workspace(&open_connection(&workspace).unwrap()).unwrap();
    let err = activate_staging_replacement(
        &scripture,
        &workspace,
        "LSG1910",
        Path::new("/tmp/none.jsonl"),
        &stats,
        "test-op",
        Arc::new(AtomicBool::new(false)),
        |_| {},
    )
    .unwrap_err();
    assert!(err.to_string().contains("staging"));

    let after = open_connection(&scripture).unwrap();
    let n: i64 = after
        .query_row(
            "SELECT COUNT(*) FROM translation_word_annotations WHERE edition_id='LSG1910'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn copy_restore_roundtrip_matches_row_count() {
    let Some(bundle) = bundled_path() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("scripture.sqlite");
    fs::copy(&bundle, &db).unwrap();
    let conn = open_connection(&db).unwrap();
    migrate_scripture(&conn).unwrap();
    restore_translation_annotations(
        &conn,
        &[TranslationAnnotationRow {
            annotation_key: "k1".into(),
            edition_id: "LSG1910".into(),
            osis_id: "Gen".into(),
            chapter: 1,
            verse_label: "1".into(),
            word_index: 0,
            surface: "Au".into(),
            strong_ids: "H1".into(),
            source_ref: "t".into(),
        }],
    )
    .unwrap();
    let rows = copy_translation_annotations(&conn).unwrap();
    assert_eq!(rows.len(), 1);
    conn.execute("DELETE FROM translation_word_annotations", [])
        .unwrap();
    restore_translation_annotations(&conn, &rows).unwrap();
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM translation_word_annotations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
}