//! Startup path: legacy demo app-data DB + resolvable project bundle → full corpus activation.
use versefolio_lib::corpus::activate::{
    development_bundled_corpus_path, prepare_scripture_database_at_paths, resolve_bundled_corpus_path,
};
use versefolio_lib::corpus::manifest::read_corpus_manifest;
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::{is_demo_fixture, migrate_scripture, seed_demo_corpus, validate_full_corpus};

#[test]
fn resolve_bundled_prefers_project_resources_in_tests() {
    let Some(dev) = development_bundled_corpus_path() else {
        return;
    };
    assert_eq!(resolve_bundled_corpus_path(None), Some(dev));
}

#[test]
fn existing_demo_database_upgrades_via_startup_helper() {
    let Some(bundle) = development_bundled_corpus_path() else {
        eprintln!("skip: resources/scripture.sqlite");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let scripture = dir.path().join("scripture.sqlite");
    let workspace = dir.path().join("workspace.sqlite");
    {
        let conn = open_connection(&scripture).unwrap();
        migrate_scripture(&conn).unwrap();
        seed_demo_corpus(&conn).unwrap();
        // Simulate oldest import_manifest without extension columns before migrate upgrades them.
        conn.execute("DELETE FROM import_manifest", []).unwrap();
        conn.execute(
            "INSERT INTO import_manifest (id, label, is_demo_fixture, fixture_sha256, imported_at)
             VALUES (1, 'legacy demo', 1, 'ecb049cf2ea446ed8e647a6e4b9d27d28707404fac1d829f556ec84491b6d458', '2026-01-01')",
            [],
        )
        .unwrap();
    }
    assert!(is_demo_fixture(&open_connection(&scripture).unwrap()).unwrap());

    let report =
        prepare_scripture_database_at_paths(Some(&bundle), &scripture, &workspace).unwrap();
    assert!(report.upgraded, "{}", report.message);

    let after = open_connection(&scripture).unwrap();
    migrate_scripture(&after).unwrap();
    assert!(!is_demo_fixture(&after).unwrap());
    validate_full_corpus(&after).unwrap();
    let expected = read_corpus_manifest(&open_connection(&bundle).unwrap()).unwrap();
    assert_eq!(
        read_corpus_manifest(&after).unwrap().content_fingerprint,
        expected.content_fingerprint
    );
}