use std::fs;
use std::path::PathBuf;
use versefolio_lib::corpus::activate::upgrade_to_bundle;
use versefolio_lib::corpus::manifest::{manifests_differ, read_corpus_manifest};
use versefolio_lib::db::open_connection;
use versefolio_lib::db::scripture::migrate_scripture;
use versefolio_lib::db::workspace::migrate_workspace;

fn bundled_path() -> Option<PathBuf> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/scripture.sqlite");
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

#[test]
fn full_to_full_upgrade_when_fingerprint_differs() {
    let Some(bundle) = bundled_path() else {
        eprintln!("skip: resources/scripture.sqlite");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let scripture = dir.path().join("scripture.sqlite");
    let workspace = dir.path().join("workspace.sqlite");
    fs::copy(&bundle, &scripture).unwrap();
    let staging = dir.path().join("bundle.sqlite");
    fs::copy(&bundle, &staging).unwrap();

    let installed = open_connection(&scripture).unwrap();
    migrate_scripture(&installed).unwrap();
    installed
        .execute(
            "UPDATE import_manifest SET fixture_sha256='stale-fingerprint-test', parser_version='0.0-test'",
            [],
        )
        .unwrap();
    let from = read_corpus_manifest(&installed).unwrap();
    let bun_conn = open_connection(&staging).unwrap();
    migrate_scripture(&bun_conn).unwrap();
    let to = read_corpus_manifest(&bun_conn).unwrap();
    assert!(manifests_differ(&from, &to));

    migrate_workspace(&open_connection(&workspace).unwrap()).unwrap();
    let report = upgrade_to_bundle(&scripture, &workspace, &staging, &from, &to).unwrap();
    assert!(report.upgraded);
    let after = read_corpus_manifest(&open_connection(&scripture).unwrap()).unwrap();
    assert_eq!(after.content_fingerprint, to.content_fingerprint);
    assert_eq!(after.parser_version, to.parser_version);
}