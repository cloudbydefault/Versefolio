use crate::corpus::fixture::FixtureCorpus;
use crate::error::{AppError, AppResult};
use crate::models::{BookInfo, EditionInfo, SearchHit, VerseDetail};
use crate::reference::parser::{load_alias_map, parse_reference};
use crate::search::normalize::{normalize_latin, search_key_from_display};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

pub const SCRIPTURE_SCHEMA_VERSION: i64 = 1;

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
            source_ref TEXT NOT NULL,
            display_text TEXT NOT NULL,
            search_text TEXT NOT NULL,
            UNIQUE (edition_id, osis_id, chapter, verse)
        );
        CREATE TABLE IF NOT EXISTS import_manifest (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            label TEXT NOT NULL,
            is_demo_fixture INTEGER NOT NULL,
            fixture_sha256 TEXT NOT NULL,
            imported_at TEXT NOT NULL
        );
        ",
    )?;
    ensure_fts(conn)?;
    Ok(())
}

fn ensure_fts(conn: &Connection) -> AppResult<()> {
    let fts_ok: bool = conn.query_row(
        "SELECT sqlite_compileoption_used('ENABLE_FTS5')",
        [],
        |row| row.get(0),
    )?;
    if fts_ok {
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
    }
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

pub fn needs_seed(conn: &Connection) -> AppResult<bool> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM verses", [], |row| row.get(0))?;
    Ok(count == 0)
}

pub fn seed_demo_corpus(conn: &Connection) -> AppResult<()> {
    let fixture = FixtureCorpus::embedded()?;
    seed_from_fixture(conn, &fixture)
}

pub fn seed_from_fixture(conn: &Connection, fixture: &FixtureCorpus) -> AppResult<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM verses_fts", [])?;
    tx.execute("DELETE FROM verses", [])?;
    tx.execute("DELETE FROM book_aliases", [])?;
    tx.execute("DELETE FROM books", [])?;
    tx.execute("DELETE FROM editions", [])?;
    tx.execute("DELETE FROM import_manifest", [])?;

    for edition in &fixture.manifest.editions {
        tx.execute(
            "INSERT INTO editions (id, label, language, versification, license_note, source_url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                edition.id,
                edition.label,
                edition.language,
                edition.versification,
                edition.license,
                edition.source_url
            ],
        )?;
    }
    for book in &fixture.books {
        tx.execute(
            "INSERT INTO books (osis_id, name_en, name_fr, testament, order_index)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                book.osis_id,
                book.name_en,
                book.name_fr,
                book.testament,
                book.order_index
            ],
        )?;
    }
    for alias in &fixture.aliases {
        tx.execute(
            "INSERT OR IGNORE INTO book_aliases (alias, osis_id, language) VALUES (?1, ?2, ?3)",
            params![alias.alias, alias.osis_id, alias.language],
        )?;
    }
    for verse in &fixture.verses {
        let source_ref = format!(
            "{} {}:{}",
            verse.osis_id, verse.chapter, verse.verse
        );
        let search_text = search_key_from_display(&verse.display_text);
        tx.execute(
            "INSERT INTO verses (edition_id, osis_id, chapter, verse, source_ref, display_text, search_text)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                verse.edition_id,
                verse.osis_id,
                verse.chapter,
                verse.verse,
                source_ref,
                verse.display_text,
                search_text
            ],
        )?;
        if fts5_available(&tx)? {
            tx.execute(
                "INSERT INTO verses_fts (search_text, display_text, edition_id, osis_id, chapter, verse)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    search_text,
                    verse.display_text,
                    verse.edition_id,
                    verse.osis_id,
                    verse.chapter,
                    verse.verse
                ],
            )?;
        }
    }

    let raw = include_str!("../../../fixtures/corpus/demo-verses.json");
    let hash = Sha256::digest(raw.as_bytes());
    let hash_hex = hex::encode(hash);
    tx.execute(
        "INSERT INTO import_manifest (id, label, is_demo_fixture, fixture_sha256, imported_at)
         VALUES (1, ?1, 1, ?2, datetime('now'))",
        params![fixture.manifest.label, hash_hex],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('scripture_schema_version', ?1)",
        params![SCRIPTURE_SCHEMA_VERSION.to_string()],
    )?;
    tx.commit()?;
    Ok(())
}

pub fn list_editions(conn: &Connection) -> AppResult<Vec<EditionInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, label, language, versification, license_note FROM editions ORDER BY id",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(EditionInfo {
            id: row.get(0)?,
            label: row.get(1)?,
            language: row.get(2)?,
            versification: row.get(3)?,
            license: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_books(conn: &Connection) -> AppResult<Vec<BookInfo>> {
    let mut stmt = conn.prepare(
        "SELECT osis_id, name_en, name_fr, testament FROM books ORDER BY order_index",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(BookInfo {
            osis_id: row.get(0)?,
            name_en: row.get(1)?,
            name_fr: row.get(2)?,
            testament: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get_chapter(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
) -> AppResult<Vec<VerseDetail>> {
    let mut stmt = conn.prepare(
        "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         WHERE v.edition_id = ?1 AND v.osis_id = ?2 AND v.chapter = ?3
         ORDER BY v.verse",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id, chapter], |row| {
        Ok(VerseDetail {
            edition_id: row.get(0)?,
            osis_id: row.get(1)?,
            book_name: row.get(2)?,
            chapter: row.get(3)?,
            verse: row.get(4)?,
            display_text: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn search_text(
    conn: &Connection,
    query: &str,
    edition_id: Option<&str>,
    limit: u32,
) -> AppResult<Vec<SearchHit>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let aliases = load_alias_map(conn)?;
    if let Some(parsed) = parse_reference(q, &aliases) {
        let mut hits = Vec::new();
        let editions: Vec<String> = if let Some(ed) = edition_id {
            vec![ed.to_string()]
        } else {
            list_editions(conn)?
                .into_iter()
                .map(|e| e.id)
                .collect()
        };
        for ed in editions {
            for verse in parsed.verse_start..=parsed.verse_end {
                if let Some(hit) = get_verse_hit(conn, &ed, &parsed.osis_id, parsed.chapter, verse)? {
                    hits.push(SearchHit {
                        match_mode: "reference".into(),
                        rank: 0.0,
                        ..hit
                    });
                }
            }
        }
        return Ok(hits);
    }

    let norm = normalize_latin(q);
    let like_prefix = format!("{norm}%");
    let mut hits = Vec::new();

    if fts5_available(conn)? && norm.len() >= 3 {
        let mut sql = String::from(
            "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text,
                    bm25(verses_fts) AS rank
             FROM verses_fts
             JOIN verses v ON v.edition_id = verses_fts.edition_id
               AND v.osis_id = verses_fts.osis_id
               AND v.chapter = verses_fts.chapter
               AND v.verse = verses_fts.verse
             JOIN books b ON b.osis_id = v.osis_id
             WHERE verses_fts MATCH ?1",
        );
        let fts_query = format!("\"{norm}\"*");
        if let Some(ed) = edition_id {
            sql.push_str(" AND v.edition_id = ?2 ORDER BY rank LIMIT ?3");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![fts_query, ed, limit], map_search_row_fts)?;
            hits.extend(rows.filter_map(|r| r.ok()));
        } else {
            sql.push_str(" ORDER BY rank LIMIT ?2");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![fts_query, limit], map_search_row_fts)?;
            hits.extend(rows.filter_map(|r| r.ok()));
        }
        for h in &mut hits {
            h.match_mode = "prefix".into();
        }
    }

    if hits.is_empty() {
        let mut sql = String::from(
            "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
             FROM verses v
             JOIN books b ON b.osis_id = v.osis_id
             WHERE v.search_text LIKE ?1",
        );
        if let Some(ed) = edition_id {
            sql.push_str(" AND v.edition_id = ?2 ORDER BY v.osis_id, v.chapter, v.verse LIMIT ?3");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![like_prefix, ed, limit], map_search_row_exact)?;
            hits.extend(rows.filter_map(|r| r.ok()));
        } else {
            sql.push_str(" ORDER BY v.osis_id, v.chapter, v.verse LIMIT ?2");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![like_prefix, limit], map_search_row_exact)?;
            hits.extend(rows.filter_map(|r| r.ok()));
        }
        for h in &mut hits {
            if h.match_mode.is_empty() {
                h.match_mode = if norm.len() < 3 {
                    "prefix-short".into()
                } else {
                    "prefix".into()
                };
            }
        }
    }

  Ok(hits)
}

fn map_search_row_fts(row: &rusqlite::Row<'_>) -> rusqlite::Result<SearchHit> {
    Ok(SearchHit {
        edition_id: row.get(0)?,
        osis_id: row.get(1)?,
        book_name: row.get(2)?,
        chapter: row.get(3)?,
        verse: row.get(4)?,
        display_text: row.get(5)?,
        rank: row.get(6)?,
        match_mode: String::new(),
    })
}

fn map_search_row_exact(row: &rusqlite::Row<'_>) -> rusqlite::Result<SearchHit> {
    Ok(SearchHit {
        edition_id: row.get(0)?,
        osis_id: row.get(1)?,
        book_name: row.get(2)?,
        chapter: row.get(3)?,
        verse: row.get(4)?,
        display_text: row.get(5)?,
        rank: 0.0,
        match_mode: String::new(),
    })
}

fn get_verse_hit(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<Option<SearchHit>> {
    let mut stmt = conn.prepare(
        "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         WHERE v.edition_id = ?1 AND v.osis_id = ?2 AND v.chapter = ?3 AND v.verse = ?4",
    )?;
    let mut rows = stmt.query(params![edition_id, osis_id, chapter, verse])?;
    if let Some(row) = rows.next()? {
        Ok(Some(SearchHit {
            edition_id: row.get(0)?,
            osis_id: row.get(1)?,
            book_name: row.get(2)?,
            chapter: row.get(3)?,
            verse: row.get(4)?,
            display_text: row.get(5)?,
            rank: 0.0,
            match_mode: "reference".into(),
        }))
    } else {
        Ok(None)
    }
}

pub fn corpus_label(conn: &Connection) -> AppResult<String> {
    let label: Option<String> = conn
        .query_row(
            "SELECT label FROM import_manifest WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .ok();
    Ok(label.unwrap_or_else(|| "Unseeded corpus".into()))
}

pub fn is_demo_fixture(conn: &Connection) -> AppResult<bool> {
    let v: Option<i64> = conn
        .query_row(
            "SELECT is_demo_fixture FROM import_manifest WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .ok();
    Ok(v.unwrap_or(1) == 1)
}

pub fn verse_display(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    verse: u32,
) -> AppResult<String> {
    conn.query_row(
        "SELECT display_text FROM verses
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3 AND verse = ?4",
        params![edition_id, osis_id, chapter, verse],
        |row| row.get(0),
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::msg("Verse not found in fixture corpus")
        }
        other => other.into(),
    })
}