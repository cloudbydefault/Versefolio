use crate::error::AppResult;
use crate::reference::parser::{load_alias_map, parse_reference};
use crate::search::fuzzy::damerau_levenshtein;
use crate::search::normalize::normalize_latin;
use rusqlite::{params, Connection};
use crate::models::SearchSuggestion;

const MAX_FUZZY_CANDIDATES: usize = 4000;
const MAX_DIST: u8 = 2;

pub fn suggest(conn: &Connection, prefix: &str, edition_id: Option<&str>, limit: u32) -> AppResult<Vec<SearchSuggestion>> {
    let raw = prefix.trim();
    if raw.is_empty() {
        return Ok(vec![]);
    }
    let norm = normalize_latin(raw);
    if norm.is_empty() {
        return Ok(vec![]);
    }

    let mut out: Vec<SearchSuggestion> = Vec::new();
    let aliases = load_alias_map(conn)?;

    if raw.contains(':') {
        if parse_reference(raw, &aliases).is_some() {
            out.push(SearchSuggestion {
                text: raw.to_string(),
                kind: "reference".into(),
                rank: 0,
            });
        }
    }

    let alias_like = format!("{norm}%");
    let alias_sub = format!("%{norm}%");
    let mut stmt = conn.prepare(
        "SELECT alias FROM book_aliases WHERE alias LIKE ?1 OR alias LIKE ?2 ORDER BY LENGTH(alias) LIMIT 20",
    )?;
    for row in stmt.query_map(params![alias_like, alias_sub], |r| r.get::<_, String>(0))? {
        let a = row?;
        let n = normalize_latin(&a);
        let kind = if n == norm {
            "exact"
        } else if n.starts_with(&norm) {
            "prefix"
        } else {
            "substring"
        };
        out.push(SearchSuggestion {
            text: a,
            kind: kind.into(),
            rank: rank_for(kind),
        });
    }

    suggest_book_names(conn, &norm, &mut out)?;

    if let Some(ed) = edition_id {
        collect_vocab(conn, ed, &norm, &mut out)?;
    }

    out.sort_by(|a, b| a.rank.cmp(&b.rank).then(a.text.len().cmp(&b.text.len())));
    out.dedup_by(|a, b| a.text.eq_ignore_ascii_case(&b.text));
    out.truncate(limit as usize);
    Ok(out)
}

fn suggest_book_names(conn: &Connection, norm: &str, out: &mut Vec<SearchSuggestion>) -> AppResult<()> {
    let mut stmt = conn.prepare("SELECT name_en, name_fr FROM books ORDER BY order_index")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (en, fr) = row?;
        for name in [en, fr] {
            let n = normalize_latin(&name);
            if n.is_empty() {
                continue;
            }
            let kind = if n == norm {
                "exact"
            } else if n.starts_with(norm) {
                "prefix"
            } else if n.contains(norm) {
                "substring"
            } else if let Some(dist) = damerau_levenshtein(norm, &n, MAX_DIST) {
                if dist > 0 {
                    out.push(SearchSuggestion {
                        text: name.clone(),
                        kind: "fuzzy".into(),
                        rank: rank_for("fuzzy") + dist as i32,
                    });
                }
                continue;
            } else {
                continue;
            };
            out.push(SearchSuggestion {
                text: name,
                kind: kind.into(),
                rank: rank_for(kind),
            });
        }
    }
    Ok(())
}

fn rank_for(kind: &str) -> i32 {
    match kind {
        "exact" => 0,
        "reference" => 1,
        "prefix" => 2,
        "substring" => 3,
        "fuzzy" => 4,
        _ => 9,
    }
}

fn collect_vocab(
    conn: &Connection,
    edition_id: &str,
    norm: &str,
    out: &mut Vec<SearchSuggestion>,
) -> AppResult<()> {
    let prefix_like = format!("{norm}%");
    let substr_like = format!("%{norm}%");

    let mut stmt = conn.prepare(
        "SELECT token, frequency FROM search_vocabulary
         WHERE edition_id = ?1 AND (token LIKE ?2 OR token LIKE ?3)
         ORDER BY frequency DESC LIMIT 80",
    )?;
    for row in stmt.query_map(params![edition_id, prefix_like, substr_like], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })? {
        let (token, _freq) = row?;
        let n = normalize_latin(&token);
        let kind = if n == *norm {
            "exact"
        } else if n.starts_with(norm) {
            "prefix"
        } else {
            "substring"
        };
        out.push(SearchSuggestion {
            text: token,
            kind: kind.into(),
            rank: rank_for(kind),
        });
    }

    if norm.len() >= 4 {
        let head_len = norm.len().saturating_sub(3).clamp(4, norm.len());
        let head_like = format!("{}%", &norm[..head_len]);
        fuzzy_rank_tokens(conn, edition_id, norm, &head_like, 160, out)?;
    }

    if norm.len() >= 5 {
        let tail = &norm[1..];
        let tail_like = format!("%{tail}%");
        let mut stmt = conn.prepare(
            "SELECT token, frequency FROM search_vocabulary
             WHERE edition_id = ?1 AND token LIKE ?2
             ORDER BY frequency DESC LIMIT 15",
        )?;
        for row in stmt.query_map(params![edition_id, tail_like], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })? {
            let (token, _) = row?;
            let n = normalize_latin(&token);
            let kind = if n.contains(norm) {
                "substring"
            } else {
                "fuzzy"
            };
            out.push(SearchSuggestion {
                text: token,
                kind: kind.into(),
                rank: rank_for(kind) + 1,
            });
        }
    }

    if norm.len() >= 3 {
        let mut stmt = conn.prepare(
            "SELECT token FROM search_vocabulary
             WHERE edition_id = ?1 AND LENGTH(token) BETWEEN ?2 AND ?3
             ORDER BY frequency DESC LIMIT ?4",
        )?;
        let min_len = norm.len().saturating_sub(2);
        let max_len = norm.len() + 2;
        let rows = stmt.query_map(
            params![
                edition_id,
                min_len as i64,
                max_len as i64,
                MAX_FUZZY_CANDIDATES as i64
            ],
            |r| r.get::<_, String>(0),
        )?;
        for row in rows {
            let token = row?;
            push_fuzzy_token(norm, &token, out);
        }
    }
    Ok(())
}

fn fuzzy_rank_tokens(
    conn: &Connection,
    edition_id: &str,
    norm: &str,
    like_pattern: &str,
    limit: u32,
    out: &mut Vec<SearchSuggestion>,
) -> AppResult<()> {
    let mut stmt = conn.prepare(
        "SELECT token FROM search_vocabulary
         WHERE edition_id = ?1 AND token LIKE ?2
         ORDER BY frequency DESC LIMIT ?3",
    )?;
    for row in stmt.query_map(params![edition_id, like_pattern, limit], |r| {
        r.get::<_, String>(0)
    })? {
        push_fuzzy_token(norm, &row?, out);
    }
    Ok(())
}

fn push_fuzzy_token(norm: &str, token: &str, out: &mut Vec<SearchSuggestion>) {
    let n = normalize_latin(token);
    if n == norm {
        out.push(SearchSuggestion {
            text: token.to_string(),
            kind: "exact".into(),
            rank: rank_for("exact"),
        });
        return;
    }
    if n.starts_with(norm) {
        out.push(SearchSuggestion {
            text: token.to_string(),
            kind: "prefix".into(),
            rank: rank_for("prefix"),
        });
        return;
    }
    if let Some(dist) = damerau_levenshtein(norm, &n, MAX_DIST) {
        if dist > 0 {
            out.push(SearchSuggestion {
                text: token.to_string(),
                kind: "fuzzy".into(),
                rank: rank_for("fuzzy") + dist as i32,
            });
        }
    }
}

pub fn no_results_alternatives(
    conn: &Connection,
    query: &str,
    edition_id: Option<&str>,
) -> AppResult<Vec<SearchSuggestion>> {
    suggest(conn, query, edition_id, 8)
}