use crate::db::open_connection;
use crate::error::{AppError, AppResult};
use crate::reference_data::geocoding::import_ancient_places;
use crate::reference_data::manifest::record_source_dataset;
use crate::reference_data::openbible::import_cross_references;
use crate::reference_data::schema::{migrate_reference, read_reference_schema_version, REFERENCE_SCHEMA_VERSION};
use crate::reference_data::theographic::{
    import_theographic, rebuild_reference_fts, seed_historical_periods,
};
use std::path::{Path, PathBuf};

pub struct BuildReferenceOptions {
    pub sources_dir: PathBuf,
    pub out_path: PathBuf,
}

pub struct BuildReferenceReport {
    pub schema_version: i64,
    pub xref_imported: u64,
    pub xref_unresolved: u64,
    pub people: u64,
    pub places_geo: u64,
    pub events: u64,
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
    record_source_dataset(
        &conn,
        "theographic",
        "https://github.com/robertrouse/theographic-bible-metadata",
        "master",
        None,
        "CC-BY-SA-4.0",
        "Theographic Bible Metadata",
        Some("CSV/People,Places,Events"),
        Some("Chronology years are Theographic model"),
        None,
        Some(theo.people as i64),
        Some("Verify upstream bibliography; ShareAlike applies to adaptations"),
    )?;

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
    rebuild_reference_fts(&conn)?;

    conn.execute(
        "INSERT OR REPLACE INTO import_stats (key, value) VALUES ('built_at', ?1)",
        [chrono::Utc::now().to_rfc3339()],
    )?;

  Ok(BuildReferenceReport {
        schema_version: read_reference_schema_version(&conn),
        xref_imported: xref.rows_imported,
        xref_unresolved: xref.unresolved,
        people: theo.people,
        places_geo,
        events: theo.events,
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
    Ok(())
}