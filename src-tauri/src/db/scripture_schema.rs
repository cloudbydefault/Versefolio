use crate::error::AppResult;
use rusqlite::Connection;

pub const CORPUS_PARSER_VERSION: &str = "0.1.0-usfm-1";
pub const SCRIPTURE_SCHEMA_VERSION: i64 = 2;

#[derive(Debug, Default, Clone)]
pub struct ImportStats {
    pub verse_count: u64,
    pub book_files: u64,
    pub edition_verse_counts: std::collections::HashMap<String, u64>,
    pub skipped_files: Vec<String>,
    pub warnings: Vec<String>,
    pub out_path: String,
}

impl ImportStats {
    pub fn aggregate_source_sha256(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(self.verse_count.to_string().as_bytes());
        h.update(self.book_files.to_string().as_bytes());
        hex::encode(h.finalize())
    }
}

pub fn migrate_scripture(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS editions (
            id TEXT PRIMARY KEY,
            label TEXT NOT NULL,
            language TEXT NOT NULL,
            versification TEXT NOT NULL,
            license_note TEXT NOT NULL,
            source_url TEXT
        );
        CREATE TABLE IF NOT EXISTS books (
            osis_id TEXT PRIMARY KEY,
            name_en TEXT NOT NULL,
            name_fr TEXT NOT NULL,
            testament TEXT NOT NULL,
            order_index INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS book_aliases (
            alias TEXT NOT NULL,
            osis_id TEXT NOT NULL REFERENCES books(osis_id),
            language TEXT NOT NULL,
            PRIMARY KEY (alias, language)
        );
        CREATE TABLE IF NOT EXISTS verses (
            id INTEGER PRIMARY KEY,
            edition_id TEXT NOT NULL REFERENCES editions(id),
            osis_id TEXT NOT NULL REFERENCES books(osis_id),
            chapter INTEGER NOT NULL,
            verse INTEGER NOT NULL,
            verse_label TEXT NOT NULL DEFAULT '',
            source_ref TEXT NOT NULL,
            display_text TEXT NOT NULL,
            search_text TEXT NOT NULL,
            UNIQUE (edition_id, osis_id, chapter, verse_label)
        );
        CREATE TABLE IF NOT EXISTS section_headings (
            id INTEGER PRIMARY KEY,
            edition_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            before_verse INTEGER NOT NULL,
            level INTEGER NOT NULL,
            display_text TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS chapter_index (
            edition_id TEXT NOT NULL,
            osis_id TEXT NOT NULL,
            chapter INTEGER NOT NULL,
            verse_count INTEGER NOT NULL,
            PRIMARY KEY (edition_id, osis_id, chapter)
        );
        CREATE TABLE IF NOT EXISTS source_files (
            id INTEGER PRIMARY KEY,
            edition_id TEXT NOT NULL,
            file_name TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            classification TEXT NOT NULL,
            usfm_id TEXT,
            osis_id TEXT
        );
        CREATE TABLE IF NOT EXISTS search_vocabulary (
            edition_id TEXT NOT NULL,
            token TEXT NOT NULL,
            frequency INTEGER NOT NULL,
            PRIMARY KEY (edition_id, token)
        );
        CREATE TABLE IF NOT EXISTS import_manifest (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            label TEXT NOT NULL,
            is_demo_fixture INTEGER NOT NULL,
            fixture_sha256 TEXT NOT NULL,
            imported_at TEXT NOT NULL,
            corpus_generation INTEGER NOT NULL DEFAULT 1,
            parser_version TEXT,
            verse_count INTEGER,
            book_file_count INTEGER
        );
        ",
    )?;
    ensure_verse_label_column(conn)?;
    rebuild_chapter_index_if_empty(conn)?;
    ensure_fts(conn)?;
    Ok(())
}

pub fn ensure_schema_v2(conn: &Connection) -> AppResult<()> {
    migrate_scripture(conn)
}

fn ensure_verse_label_column(conn: &Connection) -> AppResult<()> {
    let cols: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('verses') WHERE name='verse_label'",
        [],
        |r| r.get(0),
    )?;
    if cols == 0 {
        conn.execute_batch(
            "
            ALTER TABLE verses RENAME TO verses_old;
            CREATE TABLE verses (
                id INTEGER PRIMARY KEY,
                edition_id TEXT NOT NULL REFERENCES editions(id),
                osis_id TEXT NOT NULL REFERENCES books(osis_id),
                chapter INTEGER NOT NULL,
                verse INTEGER NOT NULL,
                verse_label TEXT NOT NULL DEFAULT '',
                source_ref TEXT NOT NULL,
                display_text TEXT NOT NULL,
                search_text TEXT NOT NULL,
                UNIQUE (edition_id, osis_id, chapter, verse_label)
            );
            INSERT INTO verses (id, edition_id, osis_id, chapter, verse, verse_label, source_ref, display_text, search_text)
            SELECT id, edition_id, osis_id, chapter, verse, CAST(verse AS TEXT), source_ref, display_text, search_text
            FROM verses_old;
            DROP TABLE verses_old;
            ",
        )?;
    }
    Ok(())
}

fn rebuild_chapter_index_if_empty(conn: &Connection) -> AppResult<()> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM chapter_index", [], |r| r.get(0))?;
    if n > 0 {
        return Ok(());
    }
    conn.execute(
        "INSERT OR REPLACE INTO chapter_index (edition_id, osis_id, chapter, verse_count)
         SELECT edition_id, osis_id, chapter, COUNT(*) FROM verses
         GROUP BY edition_id, osis_id, chapter",
        [],
    )?;
    Ok(())
}

pub fn rebuild_search_indexes(conn: &Connection) -> AppResult<()> {
    if !fts5_available(conn)? {
        return Ok(());
    }
    conn.execute("DELETE FROM verses_fts", [])?;
    conn.execute(
        "INSERT INTO verses_fts (search_text, display_text, edition_id, osis_id, chapter, verse)
         SELECT search_text, display_text, edition_id, osis_id, chapter, verse FROM verses",
        [],
    )?;
    rebuild_chapter_index_if_empty(conn)?;
    Ok(())
}

fn ensure_fts(conn: &Connection) -> AppResult<()> {
    if !fts5_available(conn)? {
        return Ok(());
    }
    conn.execute_batch(
        "
        CREATE VIRTUAL TABLE IF NOT EXISTS verses_fts USING fts5(
            search_text,
            display_text,
            edition_id UNINDEXED,
            osis_id UNINDEXED,
            chapter UNINDEXED,
            verse UNINDEXED,
            tokenize='unicode61'
        );
        ",
    )?;
    Ok(())
}

pub fn fts5_available(conn: &Connection) -> AppResult<bool> {
    conn.query_row(
        "SELECT sqlite_compileoption_used('ENABLE_FTS5')",
        [],
        |row| row.get(0),
    )
    .map_err(Into::into)
}