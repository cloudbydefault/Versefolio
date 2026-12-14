use crate::corpus::fixture::FixtureCorpus;
use crate::db::scripture_schema::SCRIPTURE_SCHEMA_VERSION;
pub use crate::db::scripture_schema::{
    ensure_schema_v2, fts5_available, migrate_scripture, ImportStats, CORPUS_PARSER_VERSION,
    rebuild_search_indexes,
};
use crate::error::{AppError, AppResult};
use crate::models::{BookInfo, EditionInfo, SearchHit, VerseDetail};
use crate::search::normalize::search_key_from_display;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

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
        let label = verse.verse.to_string();
        tx.execute(
            "INSERT INTO verses (edition_id, osis_id, chapter, verse, verse_label, source_ref, display_text, search_text)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                verse.edition_id,
                verse.osis_id,
                verse.chapter,
                verse.verse,
                label,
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
        "SELECT v.edition_id, v.osis_id,
                CASE WHEN e.language = 'fr' THEN b.name_fr ELSE b.name_en END,
                v.chapter, v.verse, v.verse_label, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         JOIN editions e ON e.id = v.edition_id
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
            verse_label: row.get(5)?,
            display_text: row.get(6)?,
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
    use crate::search::engine::{search, SearchOptions, SearchSort};
    let page = search(
        conn,
        query,
        SearchOptions {
            edition_id,
            limit,
            sort: SearchSort::Relevance,
            ..Default::default()
        },
    )?;
    Ok(page.hits)
}

pub fn list_verse_labels(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
) -> AppResult<Vec<crate::models::VerseLabelMeta>> {
    let mut stmt = conn.prepare(
        "SELECT verse, verse_label FROM verses
         WHERE edition_id = ?1 AND osis_id = ?2 AND chapter = ?3
         ORDER BY verse",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id, chapter], |row| {
        Ok(crate::models::VerseLabelMeta {
            verse: row.get(0)?,
            verse_label: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn search_page(
    conn: &Connection,
    query: &str,
    edition_id: Option<&str>,
    testament: Option<&str>,
    book_osis: Option<&str>,
    offset: u32,
    limit: u32,
    sort_canonical: bool,
) -> AppResult<crate::models::SearchPageResult> {
    use crate::search::engine::{search, SearchOptions, SearchSort};
    use crate::search::suggest::no_results_alternatives;
    let page = search(
        conn,
        query,
        SearchOptions {
            edition_id,
            testament,
            book_osis,
            offset,
            limit,
            sort: if sort_canonical {
                SearchSort::Canonical
            } else {
                SearchSort::Relevance
            },
            ..Default::default()
        },
    )?;
    let suggestions = if page.hits.is_empty() {
        no_results_alternatives(conn, query, edition_id)?
    } else {
        vec![]
    };
    Ok(crate::models::SearchPageResult {
        hits: page.hits,
        total_estimate: page.total_estimate,
        match_terms: page.match_terms,
        suggestions,
    })
}

fn cached_schema_count<F>(conn: &Connection, key: &str, compute: F) -> AppResult<u64>
where
    F: FnOnce(&Connection) -> rusqlite::Result<i64>,
{
    if let Ok(raw) = conn.query_row(
        "SELECT value FROM schema_meta WHERE key = ?1",
        params![key],
        |r| r.get::<_, String>(0),
    ) {
        if let Ok(n) = raw.parse::<u64>() {
            return Ok(n);
        }
    }
    let n = compute(conn)? as u64;
    let _ = conn.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES (?1, ?2)",
        params![key, n.to_string()],
    );
    Ok(n)
}

pub struct LibraryDiagnosticsContext<'a> {
    pub active_corpus_path: &'a str,
    pub bundled_corpus_path: Option<&'a str>,
    pub bundled_fingerprint: Option<&'a str>,
}

pub fn library_diagnostics(
    conn: &Connection,
    ctx: LibraryDiagnosticsContext<'_>,
) -> AppResult<crate::models::LibraryDiagnostics> {
    let editions = library_stats(conn)?
        .into_iter()
        .map(|(edition_id, verse_count, book_count, chapter_count)| {
            crate::models::EditionStats {
                edition_id,
                verse_count,
                book_count,
                chapter_count,
            }
        })
        .collect();
    let parser_version: Option<String> = conn
        .query_row(
            "SELECT parser_version FROM import_manifest WHERE id = 1",
            [],
            |r| r.get(0),
        )
        .ok();
    let source_zip_note: Option<String> = conn
        .query_row(
            "SELECT value FROM schema_meta WHERE key = 'source_zip_note'",
            [],
            |r| r.get(0),
        )
        .ok();
    let manifest = crate::corpus::manifest::read_corpus_manifest(conn).ok();
    let content_fingerprint = manifest
        .as_ref()
        .map(|m| m.content_fingerprint.clone())
        .unwrap_or_default();
    let scripture_schema_version: u32 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM schema_meta WHERE key='scripture_schema_version'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let greek_strong_annotated_tokens =
        cached_schema_count(conn, "stats_greek_strong_tokens", |c| {
            c.query_row(
                "SELECT COUNT(*) FROM ol_tokens WHERE edition_id='SBLGNT' AND strong_extended != ''",
                [],
                |r| r.get(0),
            )
        })?;
    let translation_annotations = ["LSG1910"]
        .iter()
        .filter_map(|ed| {
            crate::db::translation_annotations::edition_status(conn, ed).ok()
        })
        .collect();
    let bundled_matches_installed = ctx
        .bundled_fingerprint
        .map(|b| b == content_fingerprint)
        .unwrap_or(false);
    let hebrew_token_count = cached_schema_count(conn, "stats_hebrew_tokens", |c| {
        c.query_row(
            "SELECT COUNT(*) FROM ol_tokens WHERE language IN ('heb', 'arc')",
            [],
            |r| r.get(0),
        )
    })?;
    let greek_token_count = cached_schema_count(conn, "stats_greek_tokens", |c| {
        c.query_row(
            "SELECT COUNT(*) FROM ol_tokens WHERE language = 'grc'",
            [],
            |r| r.get(0),
        )
    })?;
    let is_demo = is_demo_fixture(conn)?;
    Ok(crate::models::LibraryDiagnostics {
        editions,
        parser_version,
        source_zip_note,
        content_fingerprint,
        scripture_schema_version,
        is_demo_fixture: is_demo,
        bundled_corpus_path: ctx.bundled_corpus_path.map(str::to_string),
        active_corpus_path: ctx.active_corpus_path.to_string(),
        bundled_content_fingerprint: ctx.bundled_fingerprint.map(str::to_string),
        bundled_matches_installed,
        hebrew_token_count,
        greek_token_count,
        greek_strong_annotated_tokens,
        translation_annotations,
    })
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

pub fn validate_full_corpus(conn: &Connection) -> AppResult<()> {
    for (ed, expected_books) in [("BSB", 66usize), ("LSG1910", 66)] {
        let books: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT osis_id) FROM verses WHERE edition_id = ?1",
            params![ed],
            |r| r.get(0),
        )?;
        if books as usize != expected_books {
            return Err(AppError::msg(format!(
                "Validation failed: {ed} has {books} books, expected {expected_books}"
            )));
        }
    }
    let is_demo: i64 = conn.query_row(
        "SELECT is_demo_fixture FROM import_manifest WHERE id = 1",
        [],
        |r| r.get(0),
    )?;
    if is_demo == 1 {
        return Err(AppError::msg("Bundled corpus is still marked as demo fixture"));
    }
    Ok(())
}

pub fn library_stats(conn: &Connection) -> AppResult<Vec<(String, u64, u64, u64)>> {
    let mut stmt = conn.prepare(
        "SELECT edition_id,
                COUNT(*) AS verses,
                COUNT(DISTINCT osis_id) AS books,
                COUNT(DISTINCT osis_id || ':' || chapter) AS chapters
         FROM verses GROUP BY edition_id ORDER BY edition_id",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, u64>(1)?,
            row.get::<_, u64>(2)?,
            row.get::<_, u64>(3)?,
        ))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get_chapter_meta(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
) -> AppResult<Vec<(u32, u32)>> {
    let mut stmt = conn.prepare(
        "SELECT chapter, verse_count FROM chapter_index
         WHERE edition_id = ?1 AND osis_id = ?2
         ORDER BY chapter",
    )?;
    let rows = stmt.query_map(params![edition_id, osis_id], |row| {
        Ok((row.get::<_, u32>(0)?, row.get::<_, u32>(1)?))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn resolve_neighbor_chapter(
    conn: &Connection,
    edition_id: &str,
    osis_id: &str,
    chapter: u32,
    delta: i32,
) -> AppResult<Option<(String, u32)>> {
    if delta == 0 {
        return Ok(Some((osis_id.to_string(), chapter)));
    }
    let books = list_books(conn)?;
    let order: Vec<String> = books.iter().map(|b| b.osis_id.clone()).collect();
    let Some(mut book_idx) = order.iter().position(|b| b == osis_id) else {
        return Ok(None);
    };
    let mut ch = chapter;

    if delta > 0 {
        let mut remaining = delta;
        loop {
            let chapters = get_chapter_meta(conn, edition_id, &order[book_idx])?;
            let max_ch = chapters.last().map(|c| c.0).unwrap_or(0);
            if ch + remaining as u32 <= max_ch {
                return Ok(Some((order[book_idx].clone(), ch + remaining as u32)));
            }
            remaining -= (max_ch - ch) as i32;
            if book_idx + 1 >= order.len() {
                return Ok(None);
            }
            book_idx += 1;
            ch = 0;
        }
    } else {
        let mut remaining = -delta;
        loop {
            if ch as i32 > remaining {
                return Ok(Some((order[book_idx].clone(), ch - remaining as u32)));
            }
            remaining -= ch as i32;
            if book_idx == 0 {
                return Ok(None);
            }
            book_idx -= 1;
            let chapters = get_chapter_meta(conn, edition_id, &order[book_idx])?;
            ch = chapters.last().map(|c| c.0).unwrap_or(1);
        }
    }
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
            AppError::msg("Verse not found in active corpus")
        }
        other => other.into(),
    })
}