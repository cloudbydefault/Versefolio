use crate::db::open_connection;
use crate::error::{AppError, AppResult};
use crate::reference_data::geocoding::import_ancient_places;
use crate::reference_data::manifest::record_source_dataset;
use crate::reference_data::openbible::import_cross_references;
use crate::reference_data::schema::{migrate_reference, read_reference_schema_version, REFERENCE_SCHEMA_VERSION};
use crate::reference_data::theographic::{
    import_theographic, rebuild_reference_fts, seed_historical_periods,
};
use crate::reference_data::reference_build::write_reference_fingerprint;
use crate::reference_data::tipnr::import_tipnr;
use std::path::{Path, PathBuf};

pub struct BuildReferenceOptions {
    pub sources_dir: PathBuf,
    pub out_path: PathBuf,
}

pub struct BuildReferenceReport {
    pub schema_version: i64,
    pub xref_imported: u64,
    pub xref_unresolved: u64,
    pub theographic_people: u64,
    pub theographic_people_groups: u64,
    pub theographic_events: u64,
    pub theographic_places: u64,
    pub person_verse_refs: u64,
    pub tipnr_people: u64,
    pub tipnr_places: u64,
    pub tipnr_rejected: u64,
    pub places_geo: u64,
}

pub fn build_reference(opts: &BuildReferenceOptions) -> AppResult<BuildReferenceReport> {
    if let Some(parent) = opts.out_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    if opts.out_path.exists() {
        std::fs::remove_file(&opts.out_path).ok();
    }
    let conn = open_connection(&opts.out_path)?;
    migrate_reference(&conn)?;

    let xref_path = opts.sources_dir.join("cross_references.txt");
    if !xref_path.is_file() {
        return Err(AppError::msg(format!(
            "Missing {}; acquire per data/sources/reference/SOURCE_MANIFEST.json",
            xref_path.display()
        )));
    }
    let xref = import_cross_references(&conn, &xref_path)?;
    record_source_dataset(
        &conn,
        "openbible-crossrefs",
        "https://www.openbible.info/labs/cross-references/",
        "2026-12-14",
        None,
        "CC-BY-4.0",
        "Cross-reference data courtesy of OpenBible.info",
        Some("cross_references.txt"),
        None,
        Some(xref.rows_read as i64),
        Some(xref.rows_imported as i64),
        Some("Negative votes omitted; KJV/OSIS-style refs with versification caveats"),
    )?;

    let theo_dir = opts
        .sources_dir
        .join("theographic-bible-metadata-master/CSV");
    let theo = if theo_dir.is_dir() {
        import_theographic(&conn, &theo_dir)?
    } else {
        return Err(AppError::msg(format!(
            "Missing Theographic CSV dir {}; unzip theographic.zip in sources/reference",
            theo_dir.display()
        )));
    };
    let theo_limitations = format!(
        "Unique people {}; people groups {}; places {}; events {}; person–verse associations {}",
        theo.people,
        theo.people_groups,
        theo.places,
        theo.events,
        theo.person_verse_refs
    );
    record_source_dataset(
        &conn,
        "theographic",
        "https://github.com/robertrouse/theographic-bible-metadata",
        "master",
        None,
        "CC-BY-SA-4.0",
        "Theographic Bible Metadata",
        Some("CSV/People,Places,Events,PeopleGroups"),
        Some("Chronology years are Theographic model"),
        None,
        Some(theo.people as i64),
        Some(&theo_limitations),
    )?;

    let tipnr_path = opts.sources_dir.join("tipnr.txt");
    let tipnr = if tipnr_path.is_file() {
        let t = import_tipnr(&conn, &tipnr_path)?;
        let tipnr_limitations = format!(
            "People {}; places {}; aliases {}; scripture associations {}+{}; no automatic Theographic merge",
            t.people, t.places, t.aliases, t.person_refs, t.place_refs
        );
        record_source_dataset(
            &conn,
            "stepbible-tipnr",
            "https://github.com/STEPBible/STEPBible-Data",
            "master",
            None,
            "CC-BY-4.0",
            "STEPBible.org / Tyndale House Cambridge (TIPNR)",
            Some("tipnr.txt"),
            Some("English ESV/KJV/NIV name forms; French aliases not in source"),
            None,
            Some(t.people as i64 + t.places as i64),
            Some(&tipnr_limitations),
        )?;
        t
    } else {
        return Err(AppError::msg(format!(
            "Missing {}; acquire per SOURCE_MANIFEST.json",
            tipnr_path.display()
        )));
    };

    let ancient = opts
        .sources_dir
        .join("Bible-Geocoding-Data-main/data/ancient.jsonl");
    let places_geo = if ancient.is_file() {
        let n = import_ancient_places(&conn, &ancient)?;
        record_source_dataset(
            &conn,
            "openbible-geocoding",
            "https://github.com/openbibleinfo/Bible-Geocoding-Data",
            "main",
            None,
            "CC-BY-4.0",
            "OpenBible.info Bible Geocoding Data",
            Some("ancient.jsonl"),
            None,
            None,
            Some(n as i64),
            None,
        )?;
        n
    } else {
        0
    };

    seed_historical_periods(&conn)?;
    crate::reference_data::event_period::backfill_event_periods(&conn)?;
    rebuild_reference_fts(&conn)?;
    write_reference_fingerprint(&conn)?;

    conn.execute(
        "INSERT OR REPLACE INTO import_stats (key, value) VALUES ('built_at', ?1)",
        [chrono::Utc::now().to_rfc3339()],
    )?;

    Ok(BuildReferenceReport {
        schema_version: read_reference_schema_version(&conn),
        xref_imported: xref.rows_imported,
        xref_unresolved: xref.unresolved,
        theographic_people: theo.people,
        theographic_people_groups: theo.people_groups,
        theographic_events: theo.events,
        theographic_places: theo.places,
        person_verse_refs: theo.person_verse_refs,
        tipnr_people: tipnr.people,
        tipnr_places: tipnr.places,
        tipnr_rejected: tipnr.rejected_master_rows,
        places_geo,
    })
}

pub fn verify_reference_db(path: &Path) -> AppResult<()> {
    let conn = open_connection(path)?;
    migrate_reference(&conn)?;
    let ver = read_reference_schema_version(&conn);
    if ver < REFERENCE_SCHEMA_VERSION {
        return Err(AppError::msg("reference schema too old"));
    }
    let xref: i64 = conn.query_row("SELECT COUNT(*) FROM cross_reference_edges", [], |r| r.get(0))?;
    if xref < 100_000 {
        return Err(AppError::msg(format!(
            "cross_reference_edges count too low: {xref}"
        )));
    }
    let people: i64 = conn.query_row("SELECT COUNT(*) FROM biblical_people", [], |r| r.get(0))?;
    if people < 100 {
        return Err(AppError::msg("biblical_people count too low"));
    }
    let tipnr: i64 = conn.query_row(
        "SELECT COUNT(*) FROM biblical_people WHERE source_dataset='stepbible-tipnr'",
        [],
        |r| r.get(0),
    )?;
    if tipnr < 500 {
        return Err(AppError::msg(format!("stepbible-tipnr people too low: {tipnr}")));
    }
    let bad: i64 = conn.query_row(
        "SELECT COUNT(*) FROM biblical_people WHERE display_name = '*' OR display_name LIKE '%(PERSON|PLACE%' OR display_name LIKE '%EXTRACT data%'",
        [],
        |r| r.get(0),
    )?;
    if bad > 0 {
        return Err(AppError::msg(format!(
            "TIPNR contamination check failed: {bad} invalid people rows"
        )));
    }
    Ok(())
}