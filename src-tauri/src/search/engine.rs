use crate::db::scripture_schema::fts5_available;
use crate::error::AppResult;
use crate::models::SearchHit;
use crate::reference::parser::{load_alias_map, parse_reference};
use crate::search::normalize::normalize_latin;
use crate::search::query::{parse_search_query, Clause, Term};
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};

const DEFAULT_LIMIT: u32 = 50;
const MAX_LIMIT: u32 = 200;

pub struct SearchOptions<'a> {
    pub edition_id: Option<&'a str>,
    pub testament: Option<&'a str>,
    pub book_osis: Option<&'a str>,
    pub offset: u32,
    pub limit: u32,
    pub sort: SearchSort,
}

#[derive(Clone, Copy, Debug)]
pub enum SearchSort {
    Relevance,
    Canonical,
}

impl Default for SearchOptions<'_> {
    fn default() -> Self {
        Self {
            edition_id: None,
            testament: None,
            book_osis: None,
            offset: 0,
            limit: DEFAULT_LIMIT,
            sort: SearchSort::Relevance,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchPage {
    pub hits: Vec<SearchHit>,
    pub total_estimate: u32,
    pub match_terms: Vec<String>,
}

pub fn search(conn: &Connection, query: &str, opts: SearchOptions<'_>) -> AppResult<SearchPage> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(SearchPage {
            hits: vec![],
            total_estimate: 0,
            match_terms: vec![],
        });
    }

    let limit = opts.limit.min(MAX_LIMIT);
    let aliases = load_alias_map(conn)?;

    if let Some(parsed) = parse_reference(q, &aliases) {
        let hits = reference_hits(conn, &parsed, opts.edition_id, limit)?;
        return Ok(SearchPage {
            total_estimate: hits.len() as u32,
            match_terms: vec![],
            hits,
        });
    }

    let parsed = parse_search_query(q);
    let testament = opts.testament.or(parsed.testament.as_deref());
    let book = opts.book_osis.or(parsed.book_osis.as_deref());

    let must_terms: Vec<&Term> = parsed
        .clauses
        .iter()
        .filter_map(|c| match c {
            Clause::Must(t) => Some(t),
            _ => None,
        })
        .collect();
    if must_terms.len() > 1 && parsed.clauses.len() == must_terms.len() {
        return sql_conjunctive_search(
            conn,
            &must_terms,
            opts.edition_id,
            testament,
            book,
            opts.offset,
            limit,
        );
    }

    let mut must_sets: Vec<HashSet<HitKey>> = Vec::new();
    let mut should_sets: Vec<HashSet<HitKey>> = Vec::new();
    let mut not_set: HashSet<HitKey> = HashSet::new();
    let mut match_terms = Vec::new();

    for clause in &parsed.clauses {
        match clause {
            Clause::Must(term) | Clause::Should(term) => {
                let term_hits = term_search(conn, term, opts.edition_id, testament, book, limit * 4)?;
                match_terms.push(term_label(term));
                let keys: HashSet<HitKey> = term_hits.into_iter().map(HitKey::from_hit).collect();
                match clause {
                    Clause::Must(_) => must_sets.push(keys),
                    Clause::Should(_) => should_sets.push(keys),
                    Clause::Not(_) => unreachable!(),
                }
            }
            Clause::Not(term) => {
                let term_hits = term_search(conn, term, opts.edition_id, testament, book, limit * 4)?;
                not_set.extend(term_hits.into_iter().map(HitKey::from_hit));
            }
        }
    }

    if parsed.clauses.is_empty() {
        let term = Term::Word(normalize_latin(q));
        match_terms.push(term_label(&term));
        must_sets.push(
            term_search(conn, &term, opts.edition_id, testament, book, limit * 4)?
                .into_iter()
                .map(HitKey::from_hit)
                .collect(),
        );
    }

    let mut result_keys: HashSet<HitKey> = if must_sets.is_empty() {
        should_sets.first().cloned().unwrap_or_default()
    } else {
        let mut acc = must_sets[0].clone();
        for set in must_sets.iter().skip(1) {
            acc = acc.intersection(set).cloned().collect();
        }
        acc
    };

    if !should_sets.is_empty() && must_sets.is_empty() {
        for s in should_sets {
            result_keys.extend(s);
        }
    } else if !should_sets.is_empty() {
        for s in should_sets {
            result_keys.extend(s);
        }
    }

    result_keys.retain(|k| !not_set.contains(k));
    let mut hits: Vec<SearchHit> = result_keys
        .iter()
        .filter_map(|k| load_hit(conn, k).ok().flatten())
        .collect();

    match opts.sort {
        SearchSort::Canonical => {
            let order = book_order_map(conn)?;
            hits.sort_by(|a, b| {
                let oa = order.get(&a.osis_id).copied().unwrap_or(999);
                let ob = order.get(&b.osis_id).copied().unwrap_or(999);
                oa.cmp(&ob)
                    .then(a.chapter.cmp(&b.chapter))
                    .then(a.verse.cmp(&b.verse))
            });
        }
        SearchSort::Relevance => {
            hits.sort_by(|a, b| a.rank.partial_cmp(&b.rank).unwrap_or(std::cmp::Ordering::Equal));
        }
    }

    let total = hits.len() as u32;
    let page: Vec<SearchHit> = hits
        .into_iter()
        .skip(opts.offset as usize)
        .take(limit as usize)
        .collect();

    Ok(SearchPage {
        hits: page,
        total_estimate: total,
        match_terms,
    })
}

fn term_label(term: &Term) -> String {
    match term {
        Term::Word(w) => w.clone(),
        Term::Phrase(p) => p.clone(),
    }
}

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
struct HitKey {
    edition_id: String,
    osis_id: String,
    chapter: u32,
    verse: u32,
}

impl HitKey {
    fn from_hit(h: SearchHit) -> Self {
        Self {
            edition_id: h.edition_id,
            osis_id: h.osis_id,
            chapter: h.chapter,
            verse: h.verse,
        }
    }
}

fn load_hit(conn: &Connection, key: &HitKey) -> AppResult<Option<SearchHit>> {
    let mut stmt = conn.prepare(
        "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         WHERE v.edition_id = ?1 AND v.osis_id = ?2 AND v.chapter = ?3 AND v.verse = ?4",
    )?;
    let mut rows = stmt.query(params![
        key.edition_id,
        key.osis_id,
        key.chapter,
        key.verse
    ])?;
    if let Some(row) = rows.next()? {
        Ok(Some(SearchHit {
            edition_id: row.get(0)?,
            osis_id: row.get(1)?,
            book_name: row.get(2)?,
            chapter: row.get(3)?,
            verse: row.get(4)?,
            display_text: row.get(5)?,
            rank: 0.0,
            match_mode: "combined".into(),
        }))
    } else {
        Ok(None)
    }
}

fn reference_hits(
    conn: &Connection,
    parsed: &crate::reference::parser::ParsedReference,
    edition_id: Option<&str>,
    limit: u32,
) -> AppResult<Vec<SearchHit>> {
    let mut hits = Vec::new();
    let editions: Vec<String> = if let Some(ed) = edition_id {
        vec![ed.to_string()]
    } else {
        let mut stmt = conn.prepare("SELECT id FROM editions ORDER BY id")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    let sql = "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         WHERE v.edition_id = ?1 AND v.osis_id = ?2 AND v.chapter = ?3 AND v.verse = ?4";
    let mut stmt = conn.prepare(sql)?;
    for ed in editions {
        for verse in parsed.verse_start..=parsed.verse_end {
            if hits.len() as u32 >= limit {
                break;
            }
            let mut rows = stmt.query(params![ed, parsed.osis_id, parsed.chapter, verse])?;
            if let Some(row) = rows.next()? {
                hits.push(SearchHit {
                    edition_id: row.get(0)?,
                    osis_id: row.get(1)?,
                    book_name: row.get(2)?,
                    chapter: row.get(3)?,
                    verse: row.get(4)?,
                    display_text: row.get(5)?,
                    rank: 0.0,
                    match_mode: "reference".into(),
                });
            }
        }
    }
    Ok(hits)
}

fn exact_word_hits(
    conn: &Connection,
    norm: &str,
    edition_id: Option<&str>,
    testament: Option<&str>,
    book_osis: Option<&str>,
    limit: u32,
) -> AppResult<Vec<SearchHit>> {
    let pattern_space = format!("% {norm} %");
    let pattern_start = format!("{norm} %");
    let pattern_end = format!("% {norm}");
    let mut sql = String::from(
        "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v JOIN books b ON b.osis_id = v.osis_id
         WHERE (v.search_text = ?1 OR v.search_text LIKE ?2 OR v.search_text LIKE ?3 OR v.search_text LIKE ?4)",
    );
    if edition_id.is_some() {
        sql.push_str(" AND v.edition_id = ?5");
    }
    if testament.is_some() {
        sql.push_str(" AND b.testament = ?");
    }
    if book_osis.is_some() {
        sql.push_str(" AND v.osis_id = ?");
    }
    sql.push_str(" ORDER BY b.order_index, v.chapter, v.verse LIMIT ?");
    let mut stmt = conn.prepare(&sql)?;
    let hits = if let Some(ed) = edition_id {
        let rows = stmt.query_map(
            params![norm, pattern_start, pattern_end, pattern_space, ed, limit],
            map_like_row("exact"),
        )?;
        rows.filter_map(|r| r.ok()).collect()
    } else {
        let rows = stmt.query_map(
            params![norm, pattern_start, pattern_end, pattern_space, limit],
            map_like_row("exact"),
        )?;
        rows.filter_map(|r| r.ok()).collect()
    };
    Ok(hits)
}

fn book_order_map(conn: &Connection) -> AppResult<HashMap<String, i32>> {
    let mut stmt = conn.prepare("SELECT osis_id, order_index FROM books")?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i32>(1)?)))?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

fn term_search(
    conn: &Connection,
    term: &Term,
    edition_id: Option<&str>,
    testament: Option<&str>,
    book_osis: Option<&str>,
    limit: u32,
) -> AppResult<Vec<SearchHit>> {
    let norm = match term {
        Term::Word(w) => w.clone(),
        Term::Phrase(p) => normalize_latin(p),
    };
    if norm.is_empty() {
        return Ok(vec![]);
    }

    let mut hits = Vec::new();

    if matches!(term, Term::Word(_)) && norm.len() >= 2 {
        hits.extend(exact_word_hits(
            conn,
            &norm,
            edition_id,
            testament,
            book_osis,
            limit,
        )?);
    }

    if fts5_available(conn)? && norm.len() >= 2 {
        let fts_query = match term {
            Term::Phrase(_) => format!("\"{norm}\""),
            Term::Word(_) => {
                if norm.len() >= 3 {
                    format!("\"{norm}\"*")
                } else {
                    format!("\"{norm}\"")
                }
            }
        };
        hits.extend(fts_query_hits(
            conn,
            &fts_query,
            edition_id,
            testament,
            book_osis,
            limit,
            if matches!(term, Term::Phrase(_)) {
                "phrase"
            } else if norm.len() >= 3 {
                "prefix"
            } else {
                "exact"
            },
        )?);
    }

    let like = format!("%{norm}%");
    let like_mode = if norm.len() < 3 {
        "substring-short"
    } else {
        "substring"
    };
    if hits.is_empty() || !matches!(term, Term::Phrase(_)) {
        let mut like_rows = like_hits(
            conn,
            &like,
            edition_id,
            testament,
            book_osis,
            limit,
            like_mode,
        )?;
        let mut seen: HashSet<HitKey> = hits.iter().map(|h| HitKey::from_hit(h.clone())).collect();
        for h in like_rows.drain(..) {
            let key = HitKey::from_hit(h.clone());
            if seen.insert(key) {
                hits.push(h);
            }
        }
    }

    Ok(hits)
}

fn fts_query_hits(
    conn: &Connection,
    fts_query: &str,
    edition_id: Option<&str>,
    testament: Option<&str>,
    book_osis: Option<&str>,
    limit: u32,
    mode: &str,
) -> AppResult<Vec<SearchHit>> {
    let base = "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text,
                bm25(verses_fts) AS rank
         FROM verses_fts
         JOIN verses v ON v.edition_id = verses_fts.edition_id
           AND v.osis_id = verses_fts.osis_id
           AND v.chapter = verses_fts.chapter
           AND v.verse = verses_fts.verse
         JOIN books b ON b.osis_id = v.osis_id
         WHERE verses_fts MATCH ?1";
    let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<SearchHit> {
        Ok(SearchHit {
            edition_id: row.get(0)?,
            osis_id: row.get(1)?,
            book_name: row.get(2)?,
            chapter: row.get(3)?,
            verse: row.get(4)?,
            display_text: row.get(5)?,
            rank: row.get(6)?,
            match_mode: mode.to_string(),
        })
    };

    match (edition_id, testament, book_osis) {
        (Some(ed), Some(t), Some(book)) => {
            let sql = format!(
                "{base} AND v.edition_id = ?2 AND b.testament = ?3 AND v.osis_id = ?4 ORDER BY rank LIMIT ?5"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![fts_query, ed, t, book, limit], map_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        }
        (Some(ed), None, None) => {
            let sql = format!("{base} AND v.edition_id = ?2 ORDER BY rank LIMIT ?3");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![fts_query, ed, limit], map_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        }
        (None, None, None) => {
            let sql = format!("{base} ORDER BY rank LIMIT ?2");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![fts_query, limit], map_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        }
        _ => {
            let sql = format!("{base} ORDER BY rank LIMIT ?2");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![fts_query, limit], map_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        }
    }
}

fn like_hits(
    conn: &Connection,
    like: &str,
    edition_id: Option<&str>,
    testament: Option<&str>,
    book_osis: Option<&str>,
    limit: u32,
    mode: &str,
) -> AppResult<Vec<SearchHit>> {
    let mut sql = String::from(
        "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         WHERE v.search_text LIKE ?1",
    );
    if edition_id.is_some() {
        sql.push_str(" AND v.edition_id = ?2");
    }
    if testament.is_some() {
        sql.push_str(" AND b.testament = ?");
    }
    if book_osis.is_some() {
        sql.push_str(" AND v.osis_id = ?");
    }
    sql.push_str(" ORDER BY v.osis_id, v.chapter, v.verse LIMIT ?");
    let mut stmt = conn.prepare(&sql)?;
    // Simplified binding with dynamic args
    let mut hits = Vec::new();
    match (edition_id, testament, book_osis) {
        (Some(ed), Some(t), Some(book)) => {
            let rows = stmt.query_map(params![like, ed, t, book, limit], map_like_row(mode))?;
            hits.extend(rows.filter_map(|r| r.ok()));
        }
        (Some(ed), None, None) => {
            let rows = stmt.query_map(params![like, ed, limit], map_like_row(mode))?;
            hits.extend(rows.filter_map(|r| r.ok()));
        }
        (None, None, None) => {
            let rows = stmt.query_map(params![like, limit], map_like_row(mode))?;
            hits.extend(rows.filter_map(|r| r.ok()));
        }
        _ => {
            let rows = stmt.query_map(params![like, limit], map_like_row(mode))?;
            hits.extend(rows.filter_map(|r| r.ok()));
        }
    }
    Ok(hits)
}

fn map_like_row(mode: &str) -> impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<SearchHit> + '_ {
    move |row| {
        Ok(SearchHit {
            edition_id: row.get(0)?,
            osis_id: row.get(1)?,
            book_name: row.get(2)?,
            chapter: row.get(3)?,
            verse: row.get(4)?,
            display_text: row.get(5)?,
            rank: 0.0,
            match_mode: mode.to_string(),
        })
    }
}

fn sql_conjunctive_search(
    conn: &Connection,
    terms: &[&Term],
    edition_id: Option<&str>,
    testament: Option<&str>,
    book_osis: Option<&str>,
    offset: u32,
    limit: u32,
) -> AppResult<SearchPage> {
    let mut sql = String::from(
        "SELECT v.edition_id, v.osis_id, b.name_en, v.chapter, v.verse, v.display_text
         FROM verses v
         JOIN books b ON b.osis_id = v.osis_id
         WHERE 1=1",
    );
    let mut params: Vec<String> = Vec::new();
    for term in terms {
        let norm = match term {
            Term::Word(w) => w.clone(),
            Term::Phrase(p) => normalize_latin(p),
        };
        sql.push_str(" AND v.search_text LIKE ?");
        params.push(format!("%{norm}%"));
    }
    if let Some(ed) = edition_id {
        sql.push_str(" AND v.edition_id = ?");
        params.push(ed.to_string());
    }
    if let Some(t) = testament {
        sql.push_str(" AND b.testament = ?");
        params.push(t.to_string());
    }
    if let Some(bk) = book_osis {
        sql.push_str(" AND v.osis_id = ?");
        params.push(bk.to_string());
    }
    sql.push_str(" ORDER BY b.order_index, v.chapter, v.verse, v.id");

    let mut stmt = conn.prepare(&sql)?;
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params
        .iter()
        .map(|p| p as &dyn rusqlite::types::ToSql)
        .collect();
    let rows = stmt.query_map(param_refs.as_slice(), |row| {
        Ok(SearchHit {
            edition_id: row.get(0)?,
            osis_id: row.get(1)?,
            book_name: row.get(2)?,
            chapter: row.get(3)?,
            verse: row.get(4)?,
            display_text: row.get(5)?,
            rank: 0.0,
            match_mode: "and".into(),
        })
    })?;
    let all: Vec<SearchHit> = rows.filter_map(|r| r.ok()).collect();
    let total = all.len() as u32;
    let match_terms = terms.iter().map(|t| term_label(t)).collect();
    let hits = all
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();
    Ok(SearchPage {
        hits,
        total_estimate: total,
        match_terms,
    })
}
