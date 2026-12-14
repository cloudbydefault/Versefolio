use rusqlite::Connection;
use std::path::PathBuf;
use versefolio_lib::reference_data::build::{build_reference, BuildReferenceOptions};
use versefolio_lib::reference_data::queries::reference_search;
use versefolio_lib::reference_data::schema::migrate_reference;

#[test]
fn theographic_counts_and_name_disambiguation() {
    let sources = PathBuf::from("../data/sources/reference");
    if !sources.join("tipnr.txt").is_file() {
        eprintln!("skip: reference sources not present");
        return;
    }
    let out = tempfile::NamedTempFile::new().unwrap();
    let report = build_reference(&BuildReferenceOptions {
        sources_dir: sources,
        out_path: out.path().to_path_buf(),
    })
    .expect("build reference");

    assert!(report.theographic_people >= 3000);
    assert!(report.theographic_people < 4000);
    assert_eq!(report.theographic_people_groups, 23);
    assert!(report.person_verse_refs > 20_000);
    assert!(report.tipnr_people > 500);

    let conn = Connection::open(out.path()).unwrap();
    migrate_reference(&conn).unwrap();

    let mary: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM biblical_people
             WHERE source_dataset='theographic' AND name_sort='mary' AND entity_kind IN ('person','ambiguous')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        mary >= 5,
        "expected multiple distinct Mary records, got {mary}"
    );

    let distinct_mary_ids: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT source_person_id) FROM biblical_people
             WHERE source_dataset='theographic' AND name_sort='mary'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(mary, distinct_mary_ids);

  for name in ["joseph", "james", "simon"] {
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT source_person_id) FROM biblical_people
                 WHERE source_dataset='theographic' AND name_sort=?1 AND entity_kind IN ('person','ambiguous')",
                [name],
                |r| r.get(0),
            )
            .unwrap();
        assert!(n >= 3, "expected multiple {name}, got {n}");
    }

    let hits = reference_search(&conn, "mary", Some(&["person".to_string()]), 50).unwrap();
    let theo_mary = hits
        .iter()
        .filter(|h| h.entity_id.starts_with("theo_person:"))
        .count();
    assert!(theo_mary >= 5);
}