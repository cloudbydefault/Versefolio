use rusqlite::Connection;
use std::io::Write;
use tempfile::NamedTempFile;
use versefolio_lib::reference_data::schema::migrate_reference;
use versefolio_lib::reference_data::tipnr::import_tipnr;

#[test]
fn tipnr_rejects_documentation_rows_and_imports_valid_masters() {
    let mut tip = NamedTempFile::new().unwrap();
    writeln!(
        tip,
        r"$==========PERSON(s)
*	Include any part of this data
EXTRACT data for Lexicon:^\$=+ (PERSON|PLACE|OTHER).*
@Briefest= From Tribe
a_wife_of_Ezekiel@Ezk.24.18=H3168I	Woman living at the time of Divided Monarchy	 + 		Ezekiel@Ezk.1.3-		>	#unnamed wife.	Female
Aaron@Exo.4.14-Heb=H0175	High Priest								Male
$==========PLACE
Dothan@Gen.37.17-2Ki=H1886	Ancient town								Place
"
    )
    .unwrap();

    let conn = Connection::open_in_memory().unwrap();
    migrate_reference(&conn).unwrap();
    let stats = import_tipnr(&conn, tip.path()).unwrap();
    assert!(stats.rejected_master_rows >= 1);
    assert_eq!(stats.people, 2);
    assert_eq!(stats.places, 1);
    let wife: String = conn
        .query_row(
            "SELECT display_name FROM biblical_people WHERE tipnr_unique_name LIKE 'a_wife_of_Ezekiel%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(wife, "Wife of Ezekiel");
    let bad: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM biblical_people WHERE display_name = '*' OR display_name LIKE '%PERSON|PLACE%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(bad, 0);
}