use rusqlite::Connection;
use std::path::PathBuf;
use versefolio_lib::reference_data::build::{build_reference, BuildReferenceOptions};
use versefolio_lib::reference_data::schema::migrate_reference;
use versefolio_lib::reference_data::theographic_chronology::format_astronomical_year;

#[test]
fn theographic_anchor_years_after_build() {
    let sources = PathBuf::from("../data/sources/reference");
    if !sources.join("theographic/Events.csv").is_file() {
        eprintln!("skip chronology_audit: theographic sources not present");
        return;
    }
    let out = tempfile::NamedTempFile::new().unwrap();
    build_reference(&BuildReferenceOptions {
        sources_dir: sources,
        out_path: out.path().to_path_buf(),
    })
    .expect("build reference");

    let conn = Connection::open(out.path()).unwrap();
    migrate_reference(&conn).unwrap();

    let row_year = |title_like: &str| -> Option<i64> {
        conn.query_row(
            "SELECT start_year FROM biblical_events
             WHERE source_dataset='theographic' AND title LIKE ?1
             ORDER BY title_sort LIMIT 1",
            [title_like],
            |r| r.get(0),
        )
        .ok()
    };

    let creation = row_year("Creation%");
    if let Some(y) = creation {
        assert_eq!(y, -4003);
        assert_eq!(format_astronomical_year(y), "4004 BCE");
    }

    let crucifixion: (Option<i64>, Option<String>) = conn
        .query_row(
            "SELECT start_year, start_date_raw FROM biblical_events
             WHERE source_dataset='theographic' AND title LIKE 'Crucifixion%'
             LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .expect("crucifixion event");
    assert_eq!(crucifixion.0, Some(30));
    assert_eq!(crucifixion.1.as_deref(), Some("0030-04-04"));

    let (total, dated, with_sort): (i64, i64, i64) = conn
        .query_row(
            "SELECT
               (SELECT COUNT(*) FROM biblical_events WHERE source_dataset='theographic'),
               (SELECT COUNT(*) FROM biblical_events WHERE source_dataset='theographic' AND start_year IS NOT NULL),
               (SELECT COUNT(*) FROM biblical_events WHERE source_dataset='theographic' AND sort_key IS NOT NULL)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert!(total > 100, "expected substantial event corpus, got {total}");
    assert!(dated > total / 2);
    assert!(with_sort > total / 2);

    let with_period: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM biblical_events WHERE period_id IS NOT NULL AND period_id != ''",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        with_period, total,
        "every event should have a historical period_id"
    );
    let creation_n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM biblical_events WHERE period_id = 'creation'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(creation_n > 10, "creation period should have events");
    let jesus_n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM biblical_events WHERE period_id = 'jesus'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(jesus_n > 20, "jesus period should have events");

    let aaron_death: Option<i64> = conn
        .query_row(
            "SELECT death_year FROM biblical_people
             WHERE source_dataset='theographic' AND display_name='Aaron'
             LIMIT 1",
            [],
            |r| r.get(0),
        )
        .ok();
    if let Some(y) = aaron_death {
        assert_eq!(format_astronomical_year(y), "1700 BCE");
    }
}