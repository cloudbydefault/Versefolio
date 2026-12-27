use crate::error::AppResult;
use rusqlite::Connection;

pub const REFERENCE_SCHEMA_VERSION: i64 = 4;

pub fn migrate_reference(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
        INSERT OR IGNORE INTO schema_meta (key, value) VALUES ('reference_schema_version', '0');

        CREATE TABLE IF NOT EXISTS source_datasets (
            id TEXT PRIMARY KEY,
            upstream_url TEXT NOT NULL,
            pinned_ref TEXT,
            acquired_at TEXT NOT NULL,
            sha256 TEXT,
            license TEXT NOT NULL,
            attribution TEXT NOT NULL,
            imported_files TEXT,
            normalization_notes TEXT,
            source_row_count INTEGER,
            imported_row_count INTEGER,
            limitations TEXT
        );

        CREATE TABLE IF NOT EXISTS cross_reference_edges (
            id INTEGER PRIMARY KEY,
            from_ref TEXT NOT NULL,
            to_ref TEXT NOT NULL,
            votes INTEGER NOT NULL,
            from_osis_id TEXT,
            from_chapter INTEGER,
            from_verse INTEGER,
            from_verse_end INTEGER,
            to_osis_id TEXT,
            to_chapter INTEGER,
            to_verse INTEGER,
            to_verse_end INTEGER,
            resolve_status TEXT NOT NULL DEFAULT 'pending'
        );
        CREATE INDEX IF NOT EXISTS idx_xref_from
            ON cross_reference_edges(from_osis_id, from_chapter, from_verse);
        CREATE INDEX IF NOT EXISTS idx_xref_to
            ON cross_reference_edges(to_osis_id, to_chapter, to_verse);
        CREATE INDEX IF NOT EXISTS idx_xref_votes ON cross_reference_edges(votes DESC);

        CREATE TABLE IF NOT EXISTS biblical_people (
            id TEXT PRIMARY KEY,
            source_dataset TEXT NOT NULL,
            source_person_id TEXT NOT NULL,
            display_name TEXT NOT NULL,
            name_sort TEXT NOT NULL,
            entity_kind TEXT NOT NULL DEFAULT 'person',
            gender TEXT,
            birth_year INTEGER,
            death_year INTEGER,
            birth_precision TEXT,
            death_precision TEXT,
            description TEXT,
            UNIQUE (source_dataset, source_person_id)
        );
        CREATE INDEX IF NOT EXISTS idx_people_name ON biblical_people(name_sort);

        CREATE TABLE IF NOT EXISTS person_aliases (
            person_id TEXT NOT NULL REFERENCES biblical_people(id) ON DELETE CASCADE,
            alias TEXT NOT NULL,
            alias_norm TEXT NOT NULL,
            PRIMARY KEY (person_id, alias_norm)
        );
        CREATE INDEX IF NOT EXISTS idx_person_alias ON person_aliases(alias_norm);

        CREATE TABLE IF NOT EXISTS biblical_places (
            id TEXT PRIMARY KEY,
            source_dataset TEXT NOT NULL,
            source_place_id TEXT NOT NULL,
            display_name TEXT NOT NULL,
            name_sort TEXT NOT NULL,
            place_type TEXT,
            latitude REAL,
            longitude REAL,
            coord_precision TEXT,
            confidence REAL,
            description TEXT,
            UNIQUE (source_dataset, source_place_id)
        );
        CREATE INDEX IF NOT EXISTS idx_places_name ON biblical_places(name_sort);
        CREATE INDEX IF NOT EXISTS idx_places_geo ON biblical_places(latitude, longitude);

        CREATE TABLE IF NOT EXISTS place_aliases (
            place_id TEXT NOT NULL REFERENCES biblical_places(id) ON DELETE CASCADE,
            alias TEXT NOT NULL,
            alias_norm TEXT NOT NULL,
            PRIMARY KEY (place_id, alias_norm)
        );
        CREATE INDEX IF NOT EXISTS idx_place_alias ON place_aliases(alias_norm);

        CREATE TABLE IF NOT EXISTS place_identifications (
            id INTEGER PRIMARY KEY,
            place_id TEXT NOT NULL REFERENCES biblical_places(id) ON DELETE CASCADE,
            modern_name TEXT NOT NULL,
            confidence REAL,
            source_note TEXT
        );

        CREATE TABLE IF NOT EXISTS biblical_events (
            id TEXT PRIMARY KEY,
            source_dataset TEXT NOT NULL,
            source_event_id TEXT NOT NULL,
            title TEXT NOT NULL,
            title_sort TEXT NOT NULL,
            start_year INTEGER,
            end_year INTEGER,
            date_precision TEXT,
            duration_label TEXT,
            period_id TEXT,
            description TEXT,
            chronology_note TEXT,
            UNIQUE (source_dataset, source_event_id)
        );
        CREATE INDEX IF NOT EXISTS idx_events_year ON biblical_events(start_year);
        CREATE INDEX IF NOT EXISTS idx_events_title ON biblical_events(title_sort);

        CREATE TABLE IF NOT EXISTS historical_periods (
            id TEXT PRIMARY KEY,
            label TEXT NOT NULL,
            sort_order INTEGER NOT NULL,
            description TEXT
        );

        CREATE TABLE IF NOT EXISTS scripture_entity_refs (
            id INTEGER PRIMARY KEY,
            entity_kind TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            verse INTEGER NOT NULL,
            verse_end INTEGER,
            source_ref TEXT,
            resolve_status TEXT NOT NULL DEFAULT 'ok'
        );
        CREATE INDEX IF NOT EXISTS idx_entity_refs_verse
            ON scripture_entity_refs(osis_id, chapter, verse, entity_kind);
        CREATE INDEX IF NOT EXISTS idx_entity_refs_entity
            ON scripture_entity_refs(entity_kind, entity_id);

        CREATE TABLE IF NOT EXISTS entity_relationships (
            id INTEGER PRIMARY KEY,
            from_kind TEXT NOT NULL,
            from_id TEXT NOT NULL,
            rel_type TEXT NOT NULL,
            to_kind TEXT NOT NULL,
            to_id TEXT NOT NULL,
            source_dataset TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_entity_rel_from ON entity_relationships(from_kind, from_id);

        CREATE VIRTUAL TABLE IF NOT EXISTS reference_search_fts USING fts5(
            entity_kind UNINDEXED,
            entity_id UNINDEXED,
            title,
            body,
            aliases,
            tokenize='unicode61 remove_diacritics 2'
        );

        CREATE TABLE IF NOT EXISTS import_stats (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        ",
    )?;
    let ver: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM schema_meta WHERE key='reference_schema_version'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if ver < 2 {
        reference_migrate_v2(conn)?;
    }
    if ver < 3 {
        reference_migrate_v3(conn)?;
    }
    if ver < REFERENCE_SCHEMA_VERSION {
        reference_migrate_v4(conn)?;
        conn.execute(
            "UPDATE schema_meta SET value=?1 WHERE key='reference_schema_version'",
            [REFERENCE_SCHEMA_VERSION.to_string()],
        )?;
    }
    Ok(())
}

fn reference_migrate_v2(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS entity_crosswalk (
            id INTEGER PRIMARY KEY,
            left_dataset TEXT NOT NULL,
            left_entity_id TEXT NOT NULL,
            right_dataset TEXT NOT NULL,
            right_entity_id TEXT NOT NULL,
            match_kind TEXT NOT NULL,
            status TEXT NOT NULL,
            note TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_crosswalk_left ON entity_crosswalk(left_dataset, left_entity_id);
        CREATE INDEX IF NOT EXISTS idx_crosswalk_right ON entity_crosswalk(right_dataset, right_entity_id);
        ",
    )?;
    for (table, cols) in [
        (
            "biblical_people",
            "tipnr_unique_name TEXT, u_strong TEXT, original_forms TEXT, strong_ids TEXT",
        ),
        (
            "biblical_places",
            "tipnr_unique_name TEXT, u_strong TEXT, original_forms TEXT, strong_ids TEXT",
        ),
    ] {
        for col in cols.split(", ") {
            let name = col.split_whitespace().next().unwrap_or("");
            let exists: bool = conn
                .query_row(
                    &format!(
                        "SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name=?1"
                    ),
                    [name],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap_or(0)
                != 0;
            if !exists {
                conn.execute(
                    &format!("ALTER TABLE {table} ADD COLUMN {col}"),
                    [],
                )?;
            }
        }
    }
    Ok(())
}

fn reference_migrate_v4(conn: &Connection) -> AppResult<()> {
    crate::reference_data::event_period::backfill_event_periods(conn)
}

fn reference_migrate_v3(conn: &Connection) -> AppResult<()> {
    for (table, cols) in [(
        "biblical_events",
        "start_date_raw TEXT, sort_key REAL, range_approximate INTEGER NOT NULL DEFAULT 0, predecessor_title TEXT, part_of_title TEXT, chronology_model TEXT NOT NULL DEFAULT 'jones_traditional'",
    )] {
        for col in cols.split(", ") {
            let name = col.split_whitespace().next().unwrap_or("");
            let exists: bool = conn
                .query_row(
                    &format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name=?1"),
                    [name],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap_or(0)
                != 0;
            if !exists {
                conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {col}"), [])?;
            }
        }
    }
    Ok(())
}

pub fn read_reference_schema_version(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT CAST(value AS INTEGER) FROM schema_meta WHERE key='reference_schema_version'",
        [],
        |r| r.get(0),
    )
    .unwrap_or(0)
}