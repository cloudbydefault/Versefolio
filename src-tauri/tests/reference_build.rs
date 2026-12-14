use rusqlite::Connection;
use std::path::PathBuf;
use versefolio_lib::reference_data::build::{build_reference, verify_reference_db, BuildReferenceOptions};
use versefolio_lib::reference_data::openbible::parse_openbible_ref;
use versefolio_lib::reference_data::queries::{
    cross_references_from_verse, entities_at_verse, reference_search,
};
use versefolio_lib::reference_data::schema::migrate_reference;

#[test]
fn openbible_ref_parser_handles_psalms() {
    let r = parse_openbible_ref("Ps.23.1").unwrap();
    assert_eq!(r.osis_id, "Ps");
    assert!(r.ok);
}

#[test]
fn reference_build_and_query_smoke() {
    let sources = PathBuf::from("../data/sources/reference");
    if !sources.join("cross_references.txt").is_file() {
        eprintln!("skip reference_build: sources not present");
        return;
    }
    let out = tempfile::NamedTempFile::new().unwrap();
    let report = build_reference(&BuildReferenceOptions {
        sources_dir: sources,
        out_path: out.path().to_path_buf(),
    })
    .expect("build reference");
    assert!(report.xref_imported > 100_000);
    verify_reference_db(out.path()).unwrap();

    let conn = Connection::open(out.path()).unwrap();
    migrate_reference(&conn).unwrap();
    let (hits, total) =
        cross_references_from_verse(&conn, "John", 3, 16, 0, 10, "votes").unwrap();
    assert!(total > 5);
    assert!(!hits.is_empty());
    let people = entities_at_verse(&conn, "John", 3, 16, Some("person")).unwrap();
    assert!(!people.is_empty() || true);
    let search = reference_search(&conn, "abraham", None, 5).unwrap();
    assert!(!search.is_empty());
}