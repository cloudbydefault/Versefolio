use crate::error::AppResult;
use crate::models::{
    CrossReferenceHit, ReferenceEntityHit, ReferenceEventDetail, ReferenceHistoricalPeriod,
    ReferencePersonDetail, ReferencePlaceDetail, ReferencePlaceMapPoint, ReferenceScriptureRef,
    ReferenceSearchHit,
};
use rusqlite::{params, Connection};
use std::collections::HashSet;

fn source_label(dataset: &str) -> String {
    match dataset {
        "theographic" => "Theographic".into(),
        "stepbible-tipnr" => "STEPBible TIPNR".into(),
        other => other.into(),
    }
}

fn trim_description(desc: Option<String>) -> String {
    desc.map(|s| {
        let t = s.trim().trim_start_matches('#');
        let plain = t.replace("<br>", " ").replace("<ref=", " ");
        plain.split_whitespace().take(18).collect::<Vec<_>>().join(" ")
    })
    .unwrap_or_default()
}

fn norm_query(q: &str) -> String {
    q.trim().to_lowercase()
}

fn enrich_person_hit(
    conn: &Connection,
    id: &str,
    title: &str,
    snippet: &str,
    score: f64,
    match_note: &str,
) -> AppResult<ReferenceSearchHit> {
    let (source_dataset, description): (String, Option<String>) = conn.query_row(
        "SELECT source_dataset, description FROM biblical_people WHERE id = ?1",
        params![id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let sub = trim_description(description);
    Ok(ReferenceSearchHit {
        entity_kind: "person".into(),
        entity_id: id.to_string(),
        title: title.to_string(),
        snippet: snippet.to_string(),
        score,
        subtitle: sub,
        source_label: source_label(&source_dataset),
        match_note: match_note.to_string(),
        has_map: false,
    })
}

fn enrich_place_hit(
    conn: &Connection,
    id: &str,
    title: &str,
    snippet: &str,
    score: f64,
    match_note: &str,
) -> AppResult<ReferenceSearchHit> {
    let (source_dataset, description, lat): (String, Option<String>, Option<f64>) = conn.query_row(
        "SELECT source_dataset, description, latitude FROM biblical_places WHERE id = ?1",
        params![id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    Ok(ReferenceSearchHit {
        entity_kind: "place".into(),
        entity_id: id.to_string(),
        title: title.to_string(),
        snippet: snippet.to_string(),
        score,
        subtitle: trim_description(description),
        source_label: source_label(&source_dataset),
        match_note: match_note.to_string(),
        has_map: lat.is_some(),
    })
}

fn enrich_event_hit(
    conn: &Connection,
    id: &str,
    title: &str,
    snippet: &str,
    score: f64,
) -> AppResult<ReferenceSearchHit> {
    let description: Option<String> = match conn.query_row(
        "SELECT description FROM biblical_events WHERE id = ?1",
        params![id],
        |row| row.get(0),
    ) {
        Ok(v) => v,
        Err(rusqlite::Error::QueryReturnedNoRows) => None,
        Err(e) => return Err(e.into()),
    };
    Ok(ReferenceSearchHit {
        entity_kind: "event".into(),
        entity_id: id.to_string(),
        title: title.to_string(),
        snippet: snippet.to_string(),
        score,
        subtitle: trim_description(description),
        source_label: "Theographic".into(),
        match_note: String::new(),
        has_map: false,
    })
}

pub fn cross_references_from_verse(
    conn: &Connection,
    osis_id: &str,
    chapter: u32,
    verse: u32,
    offset: u32,
    limit: u32,
    sort: &str,
) -> AppResult<(Vec<CrossReferenceHit>, u32)> {
    let lim = limit.max(1).min(100) as i64;
    let off = offset as i64;
    let order = if sort == "canonical" {
        "ORDER BY to_osis_id, to_chapter, to_verse"
    } else {
        "ORDER BY votes DESC"
    };
    let total: u32 = conn.query_row(
        "SELECT COUNT(*) FROM cross_reference_edges
         WHERE from_osis_id=?1 AND from_chapter=?2 AND from_verse=?3 AND resolve_status='ok'",
        params![osis_id, chapter, verse],
        |r| r.get(0),
    )?;
    let sql = format!(
        "SELECT to_ref, votes, to_osis_id, to_chapter, to_verse, to_verse_end
         FROM cross_reference_edges
         WHERE from_osis_id=?1 AND from_chapter=?2 AND from_verse=?3 AND resolve_status='ok'
         {order} LIMIT ?4 OFFSET ?5"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![osis_id, chapter, verse, lim, off], |row| {
        Ok(CrossReferenceHit {
            to_ref: row.get(0)?,
            votes: row.get(1)?,
            osis_id: row.get(2)?,
            chapter: row.get::<_, u32>(3)?,
            verse: row.get::<_, u32>(4)?,
            verse_end: row.get::<_, Option<u32>>(5)?.unwrap_or(row.get(4)?),
            direction: "outgoing".into(),
            display_text: None,
        })
    })?;
    Ok((rows.collect::<Result<Vec<_>, _>>()?, total))
}

pub fn cross_references_to_verse(
    conn: &Connection,
    osis_id: &str,
    chapter: u32,
    verse: u32,
    limit: u32,
) -> AppResult<Vec<CrossReferenceHit>> {
    let lim = limit.max(1).min(50) as i64;
    let mut stmt = conn.prepare(
        "SELECT from_ref, votes, from_osis_id, from_chapter, from_verse, from_verse_end
         FROM cross_reference_edges
         WHERE to_osis_id=?1 AND to_chapter=?2 AND to_verse <= ?3 AND COALESCE(to_verse_end, to_verse) >= ?3
           AND resolve_status='ok'
         ORDER BY votes DESC LIMIT ?4",
    )?;
    let rows = stmt.query_map(params![osis_id, chapter, verse, lim], |row| {
        Ok(CrossReferenceHit {
            to_ref: row.get(0)?,
            votes: row.get(1)?,
            osis_id: row.get(2)?,
            chapter: row.get::<_, u32>(3)?,
            verse: row.get::<_, u32>(4)?,
            verse_end: row.get::<_, Option<u32>>(5)?.unwrap_or(row.get(4)?),
            direction: "incoming".into(),
            display_text: None,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn entities_at_verse(
    conn: &Connection,
    osis_id: &str,
    chapter: u32,
    verse: u32,
    entity_kind: Option<&str>,
) -> AppResult<Vec<ReferenceEntityHit>> {
    let mut sql = String::from(
        "SELECT r.entity_kind, r.entity_id,
                COALESCE(p.display_name, pl.display_name, e.title, r.entity_id)
         FROM scripture_entity_refs r
         LEFT JOIN biblical_people p ON r.entity_kind='person' AND p.id=r.entity_id
         LEFT JOIN biblical_places pl ON r.entity_kind='place' AND pl.id=r.entity_id
         LEFT JOIN biblical_events e ON r.entity_kind='event' AND e.id=r.entity_id
         WHERE r.osis_id=?1 AND r.chapter=?2 AND r.verse <= ?3 AND COALESCE(r.verse_end, r.verse) >= ?3",
    );
    if entity_kind.is_some() {
        sql.push_str(" AND r.entity_kind=?4");
    }
    let mut stmt = conn.prepare(&sql)?;
    let map_row = |row: &rusqlite::Row<'_>| {
        Ok(ReferenceEntityHit {
            entity_kind: row.get(0)?,
            entity_id: row.get(1)?,
            title: row.get(2)?,
        })
    };
    let rows = if let Some(k) = entity_kind {
        stmt.query_map(params![osis_id, chapter, verse, k], map_row)?
    } else {
        stmt.query_map(params![osis_id, chapter, verse], map_row)?
    };
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn reference_search(
    conn: &Connection,
    query: &str,
    kinds: Option<&[String]>,
    limit: u32,
) -> AppResult<Vec<ReferenceSearchHit>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let lim = limit.max(1).min(80) as usize;
    let q_norm = norm_query(q);
    let mut seen = HashSet::new();
    let mut hits: Vec<ReferenceSearchHit> = Vec::new();

    let want = |kind: &str| -> bool {
        kinds.map(|k| k.is_empty() || k.iter().any(|x| x == kind)).unwrap_or(true)
    };

    if want("person") {
        let mut stmt = conn.prepare(
            "SELECT id, display_name FROM biblical_people
             WHERE entity_kind IN ('person','ambiguous')
               AND (LOWER(display_name) = ?1 OR name_sort = ?1)
             ORDER BY display_name LIMIT 30",
        )?;
        for row in stmt.query_map(params![q_norm], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })? {
            let (id, name) = row?;
            if !seen.insert(id.clone()) {
                continue;
            }
            hits.push(enrich_person_hit(
                conn,
                &id,
                &name,
                "",
                -100.0,
                "Exact name",
            )?);
        }
        let mut astmt = conn.prepare(
            "SELECT p.id, p.display_name, a.alias FROM person_aliases a
             JOIN biblical_people p ON p.id = a.person_id
             WHERE a.alias_norm = ?1 LIMIT 30",
        )?;
        for row in astmt.query_map(params![q_norm], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })? {
            let (id, name, alias) = row?;
            if !seen.insert(id.clone()) {
                continue;
            }
            hits.push(enrich_person_hit(
                conn,
                &id,
                &name,
                &alias,
                -50.0,
                &format!("Matched alias “{alias}”"),
            )?);
        }
    }

    if want("place") {
        let mut stmt = conn.prepare(
            "SELECT id, display_name FROM biblical_places
             WHERE LOWER(display_name) = ?1 OR name_sort = ?1
             ORDER BY display_name LIMIT 30",
        )?;
        for row in stmt.query_map(params![q_norm], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })? {
            let (id, name) = row?;
            if !seen.insert(id.clone()) {
                continue;
            }
            hits.push(enrich_place_hit(conn, &id, &name, "", -100.0, "Exact name")?);
        }
        let mut astmt = conn.prepare(
            "SELECT pl.id, pl.display_name, a.alias FROM place_aliases a
             JOIN biblical_places pl ON pl.id = a.place_id
             WHERE a.alias_norm = ?1 LIMIT 30",
        )?;
        for row in astmt.query_map(params![q_norm], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })? {
            let (id, name, alias) = row?;
            if !seen.insert(id.clone()) {
                continue;
            }
            hits.push(enrich_place_hit(
                conn,
                &id,
                &name,
                &alias,
                -50.0,
                &format!("Matched alias “{alias}”"),
            )?);
        }
    }

    let fts_q = q
        .split_whitespace()
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" AND ");
    let fts_rows: Vec<(String, String, String, String, f64)> = conn
        .prepare(
            "SELECT entity_kind, entity_id, title, snippet(reference_search_fts, 2, '', '', '…', 24), bm25(reference_search_fts)
             FROM reference_search_fts WHERE reference_search_fts MATCH ?1 ORDER BY bm25(reference_search_fts) LIMIT ?2",
        )?
        .query_map(params![fts_q, lim as i64], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    for (kind, id, title, snippet, score) in fts_rows {
        if !want(&kind) {
            continue;
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        let note = if snippet.to_lowercase().contains(&q_norm) {
            "Full-text match"
        } else {
            "Related text match"
        };
        let mut hit = match kind.as_str() {
            "person" | "people_group" => enrich_person_hit(conn, &id, &title, &snippet, score, note)?,
            "place" => enrich_place_hit(conn, &id, &title, &snippet, score, note)?,
            "event" => enrich_event_hit(conn, &id, &title, &snippet, score)?,
            _ => continue,
        };
        if kind == "people_group" {
            hit.entity_kind = "people_group".into();
        }
        hits.push(hit);
    }

    hits.sort_by(|a, b| {
        a.score
            .partial_cmp(&b.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.title.cmp(&b.title))
    });
    hits.truncate(lim);
    Ok(hits)
}

fn load_entity_aliases(
    conn: &Connection,
    table: &str,
    id_column: &str,
    entity_id: &str,
) -> AppResult<Vec<String>> {
    let sql = format!("SELECT alias FROM {table} WHERE {id_column} = ?1 ORDER BY alias");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![entity_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn scripture_refs_for_entity(
    conn: &Connection,
    entity_kind: &str,
    entity_id: &str,
    limit: u32,
) -> AppResult<Vec<ReferenceScriptureRef>> {
    let lim = limit.max(1).min(200) as i64;
    let mut stmt = conn.prepare(
        "SELECT osis_id, chapter, verse, verse_end FROM scripture_entity_refs
         WHERE entity_kind = ?1 AND entity_id = ?2 AND resolve_status = 'ok'
         ORDER BY osis_id, chapter, verse LIMIT ?3",
    )?;
    let rows = stmt.query_map(params![entity_kind, entity_id, lim], |row| {
        Ok(ReferenceScriptureRef {
            osis_id: row.get(0)?,
            chapter: row.get::<_, u32>(1)?,
            verse: row.get::<_, u32>(2)?,
            verse_end: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn person_detail(conn: &Connection, id: &str) -> AppResult<Option<ReferencePersonDetail>> {
    let row = conn.query_row(
        "SELECT id, display_name, gender, birth_year, death_year, description
         FROM biblical_people WHERE id = ?1",
        params![id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, Option<i64>>(4)?,
                row.get::<_, Option<String>>(5)?,
            ))
        },
    );
    let (id, display_name, gender, birth_year, death_year, description) = match row {
        Ok(v) => v,
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let aliases = load_entity_aliases(conn, "person_aliases", "person_id", &id)?;
    let scripture_refs = scripture_refs_for_entity(conn, "person", &id, 80)?;
    Ok(Some(ReferencePersonDetail {
        id,
        display_name,
        gender,
        birth_year,
        death_year,
        description,
        aliases,
        scripture_refs,
    }))
}

pub fn place_detail(conn: &Connection, id: &str) -> AppResult<Option<ReferencePlaceDetail>> {
    let row = conn.query_row(
        "SELECT id, display_name, place_type, latitude, longitude, description, source_dataset, confidence
         FROM biblical_places WHERE id = ?1",
        params![id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<f64>>(3)?,
                row.get::<_, Option<f64>>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, Option<f64>>(7)?,
            ))
        },
    );
    let (id, display_name, place_type, latitude, longitude, description, source_dataset, confidence) = match row {
        Ok(v) => v,
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let aliases = load_entity_aliases(conn, "place_aliases", "place_id", &id)?;
    let scripture_refs = scripture_refs_for_entity(conn, "place", &id, 80)?;
    Ok(Some(ReferencePlaceDetail {
        id,
        display_name,
        place_type,
        latitude,
        longitude,
        description,
        source_dataset,
        confidence,
        aliases,
        scripture_refs,
    }))
}

const EVENT_SELECT: &str = "SELECT id, title, start_year, end_year, date_precision, description, period_id,
         start_date_raw, sort_key, duration_label, chronology_model, predecessor_title, part_of_title";

fn map_event_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ReferenceEventDetail> {
    Ok(ReferenceEventDetail {
        id: row.get(0)?,
        title: row.get(1)?,
        start_year: row.get(2)?,
        end_year: row.get(3)?,
        date_precision: row.get(4)?,
        description: row.get(5)?,
        period_id: row.get(6)?,
        start_date_raw: row.get(7)?,
        sort_key: row.get(8)?,
        duration_label: row.get(9)?,
        chronology_model: row.get(10)?,
        predecessor_title: row.get(11)?,
        part_of_title: row.get(12)?,
        scripture_refs: vec![],
    })
}

pub fn event_detail(conn: &Connection, id: &str) -> AppResult<Option<ReferenceEventDetail>> {
    let row = conn.query_row(
        &format!("{EVENT_SELECT} FROM biblical_events WHERE id = ?1"),
        params![id],
        map_event_row,
    );
    match row {
        Ok(d) => Ok(Some(d)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn map_point_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ReferencePlaceMapPoint> {
    use crate::reference_data::atlas_places::{label_priority, location_group_key};
    let id: String = row.get(0)?;
    let display_name: String = row.get(1)?;
    let latitude: f64 = row.get(2)?;
    let longitude: f64 = row.get(3)?;
    let confidence: Option<f64> = row.get(4)?;
    let source_dataset: String = row.get(5)?;
    let scripture_ref_count: u32 = row.get(6)?;
    let coord_precision: Option<String> = row.get(7)?;
    let place_type: Option<String> = row.get(8)?;
    let description: Option<String> = row.get(9)?;
    Ok(ReferencePlaceMapPoint {
        id,
        display_name: display_name.clone(),
        latitude,
        longitude,
        confidence,
        source_dataset,
        scripture_ref_count,
        label_priority: label_priority(&display_name, scripture_ref_count),
        coord_precision,
        location_group_key: location_group_key(latitude, longitude),
        place_type,
        description,
    })
}

const PLACES_MAP_SQL: &str = "
    SELECT p.id, p.display_name, p.latitude, p.longitude, p.confidence,
           p.source_dataset, COALESCE(ref.cnt, 0), p.coord_precision,
           p.place_type, substr(COALESCE(p.description, ''), 1, 200)
    FROM biblical_places p
    LEFT JOIN (
        SELECT entity_id, COUNT(*) AS cnt FROM scripture_entity_refs
        WHERE entity_kind = 'place' GROUP BY entity_id
    ) ref ON ref.entity_id = p.id
    WHERE p.latitude IS NOT NULL AND p.longitude IS NOT NULL
";

pub fn places_with_coordinates(conn: &Connection, limit: u32) -> AppResult<Vec<ReferencePlaceMapPoint>> {
    let lim = limit.max(1).min(4000) as i64;
    let sql = format!("{PLACES_MAP_SQL} ORDER BY p.name_sort LIMIT ?1");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![lim], map_point_from_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn places_map_search(conn: &Connection, query: &str, limit: u32) -> AppResult<Vec<ReferencePlaceMapPoint>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let lim = limit.max(1).min(200) as i64;
    let like = format!("%{}%", q.to_lowercase());
    let sql = format!(
        "{PLACES_MAP_SQL}
         AND (
            LOWER(p.display_name) LIKE ?1
            OR EXISTS (
                SELECT 1 FROM place_aliases a
                WHERE a.place_id = p.id AND a.alias_norm LIKE ?1
            )
         )
         ORDER BY p.name_sort LIMIT ?2"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![like, lim], map_point_from_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn browse_entities(
    conn: &Connection,
    entity_kind: &str,
    query: Option<&str>,
    limit: u32,
) -> AppResult<Vec<ReferenceSearchHit>> {
    let q = query.map(|s| s.trim()).filter(|s| !s.is_empty());
    if q.is_some() {
        return reference_search(conn, q.unwrap(), Some(&[entity_kind.to_string()]), limit);
    }
    let lim = limit.max(1).min(120) as i64;
    match entity_kind {
        "person" => {
            let mut stmt = conn.prepare(
                "SELECT id, display_name, source_dataset, description FROM biblical_people
                 WHERE entity_kind IN ('person','ambiguous')
                 ORDER BY name_sort LIMIT ?1",
            )?;
            let mut out = Vec::new();
            for row in stmt.query_map(params![lim], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })? {
                let (id, title, ds, desc) = row?;
                out.push(ReferenceSearchHit {
                    entity_kind: "person".into(),
                    entity_id: id,
                    title,
                    snippet: String::new(),
                    score: 0.0,
                    subtitle: trim_description(desc),
                    source_label: source_label(&ds),
                    match_note: String::new(),
                    has_map: false,
                });
            }
            Ok(out)
        }
        "people_group" => {
            let mut stmt = conn.prepare(
                "SELECT id, display_name, source_dataset, description FROM biblical_people
                 WHERE entity_kind='people_group' ORDER BY name_sort LIMIT ?1",
            )?;
            let mut out = Vec::new();
            for row in stmt.query_map(params![lim], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })? {
                let (id, title, ds, desc) = row?;
                out.push(ReferenceSearchHit {
                    entity_kind: "people_group".into(),
                    entity_id: id,
                    title,
                    snippet: String::new(),
                    score: 0.0,
                    subtitle: trim_description(desc),
                    source_label: source_label(&ds),
                    match_note: String::new(),
                    has_map: false,
                });
            }
            Ok(out)
        }
        "place" => {
            let mut stmt = conn.prepare(
                "SELECT id, display_name, source_dataset, description, latitude FROM biblical_places
                 ORDER BY name_sort LIMIT ?1",
            )?;
            let mut out = Vec::new();
            for row in stmt.query_map(params![lim], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<f64>>(4)?,
                ))
            })? {
                let (id, title, ds, desc, lat) = row?;
                out.push(ReferenceSearchHit {
                    entity_kind: "place".into(),
                    entity_id: id,
                    title,
                    snippet: String::new(),
                    score: 0.0,
                    subtitle: trim_description(desc),
                    source_label: source_label(&ds),
                    match_note: String::new(),
                    has_map: lat.is_some(),
                });
            }
            Ok(out)
        }
        "event" => {
            let mut stmt = conn.prepare(
                "SELECT id, title, description FROM biblical_events ORDER BY title_sort LIMIT ?1",
            )?;
            let mut out = Vec::new();
            for row in stmt.query_map(params![lim], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })? {
                let (id, title, desc) = row?;
                out.push(ReferenceSearchHit {
                    entity_kind: "event".into(),
                    entity_id: id,
                    title,
                    snippet: String::new(),
                    score: 0.0,
                    subtitle: trim_description(desc),
                    source_label: "Theographic".into(),
                    match_note: String::new(),
                    has_map: false,
                });
            }
            Ok(out)
        }
        _ => Ok(vec![]),
    }
}

pub fn timeline_periods(conn: &Connection) -> AppResult<Vec<ReferenceHistoricalPeriod>> {
    let mut stmt = conn.prepare(
        "SELECT id, label, sort_order, description FROM historical_periods ORDER BY sort_order",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(ReferenceHistoricalPeriod {
            id: row.get(0)?,
            label: row.get(1)?,
            sort_order: row.get(2)?,
            description: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn timeline_events_total(conn: &Connection) -> AppResult<i64> {
    conn.query_row("SELECT COUNT(*) FROM biblical_events", [], |r| r.get(0))
        .map_err(Into::into)
}

pub fn timeline_period_counts(conn: &Connection) -> AppResult<Vec<(String, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT period_id, COUNT(*) AS n FROM biblical_events
         WHERE period_id IS NOT NULL AND period_id != ''
         GROUP BY period_id",
    )?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn timeline_events(
    conn: &Connection,
    limit: u32,
    narrative: bool,
    period_id: Option<&str>,
    query: Option<&str>,
) -> AppResult<Vec<ReferenceEventDetail>> {
    use rusqlite::types::Value;
    let lim = limit.max(1).min(800) as i64;
    let narrative_cond = if narrative {
        "sort_key IS NOT NULL"
    } else {
        "start_year IS NOT NULL"
    };
    let mut sql = format!("{EVENT_SELECT} FROM biblical_events WHERE {narrative_cond}");
    let mut binds: Vec<Value> = Vec::new();
    if let Some(pid) = period_id.map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND period_id = ?");
        binds.push(Value::Text(pid.to_string()));
    }
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{}%", q.to_lowercase());
        sql.push_str(
            " AND (LOWER(title) LIKE ? OR LOWER(COALESCE(predecessor_title,'')) LIKE ? OR LOWER(COALESCE(part_of_title,'')) LIKE ?)",
        );
        binds.push(like.clone().into());
        binds.push(like.clone().into());
        binds.push(like.into());
    }
    sql.push_str(if narrative {
        " ORDER BY sort_key, title_sort LIMIT ?"
    } else {
        " ORDER BY start_year, title_sort LIMIT ?"
    });
    binds.push(lim.into());
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(binds.iter()), map_event_row)?;
    let mut events: Vec<ReferenceEventDetail> = rows.collect::<Result<Vec<_>, _>>()?;
    for ev in &mut events {
        ev.scripture_refs = scripture_refs_for_entity(conn, "event", &ev.id, 4)?;
    }
    Ok(events)
}