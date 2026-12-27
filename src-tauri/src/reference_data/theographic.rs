use crate::error::{AppError, AppResult};
use crate::reference_data::openbible::parse_openbible_ref;
use crate::reference_data::event_period::classify_event_period;
use crate::reference_data::theographic_chronology::parse_start_date;
use rusqlite::{params, Connection};
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

fn norm(s: &str) -> String {
    s.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

pub struct TheoImportStats {
    pub people: u64,
    pub people_groups: u64,
    pub places: u64,
    pub events: u64,
    pub person_verse_refs: u64,
    pub place_verse_refs: u64,
    pub event_verse_refs: u64,
}

pub fn import_theographic(conn: &Connection, csv_dir: &Path) -> AppResult<TheoImportStats> {
    let people_path = csv_dir.join("People.csv");
    let places_path = csv_dir.join("Places.csv");
    let events_path = csv_dir.join("Events.csv");
    let mut stats = TheoImportStats {
        people: 0,
        people_groups: 0,
        places: 0,
        events: 0,
        person_verse_refs: 0,
        place_verse_refs: 0,
        event_verse_refs: 0,
    };
    conn.execute(
        "DELETE FROM biblical_people WHERE source_dataset='theographic'",
        [],
    )?;
    conn.execute("DELETE FROM biblical_places WHERE source_dataset='theographic'", [])?;
    conn.execute("DELETE FROM biblical_events WHERE source_dataset='theographic'", [])?;
    conn.execute(
        "DELETE FROM scripture_entity_refs WHERE entity_id LIKE 'theo_%'",
        [],
    )?;

    let (people, person_refs) = import_people_csv(conn, &people_path)?;
    stats.people = people;
    stats.person_verse_refs = person_refs;
    let groups_path = csv_dir.join("PeopleGroups.csv");
    if groups_path.is_file() {
        stats.people_groups = import_people_groups_csv(conn, &groups_path)?;
    }
    let (places, place_refs) = import_places_csv(conn, &places_path)?;
    stats.places = places;
    stats.place_verse_refs = place_refs;
    let (events, event_refs) = import_events_csv(conn, &events_path)?;
    stats.events = events;
    stats.event_verse_refs = event_refs;
    Ok(stats)
}

fn import_people_csv(conn: &Connection, path: &Path) -> AppResult<(u64, u64)> {
    let mut rdr = csv::Reader::from_path(path).map_err(|e| AppError::msg(e.to_string()))?;
    let tx = conn.unchecked_transaction()?;
    let mut people = 0u64;
    let mut refs = 0u64;
    for result in rdr.records() {
        let rec = result.map_err(|e| AppError::msg(e.to_string()))?;
        let person_id = rec.get(1).unwrap_or("").trim();
        if person_id.is_empty() {
            continue;
        }
        let id = format!("theo_person:{person_id}");
        let name = rec
            .get(3)
            .or_else(|| rec.get(2))
            .unwrap_or(person_id)
            .trim()
            .to_string();
        if name.is_empty() {
            continue;
        }
        let gender = rec.get(9).unwrap_or("").trim();
        let birth = rec.get(10).unwrap_or("").trim().parse::<i64>().ok();
        let death = rec.get(12).unwrap_or("").trim().parse::<i64>().ok();
        let dict = rec.get(19).unwrap_or("").trim();
        let ambiguous = rec.get(7).unwrap_or("").trim().eq_ignore_ascii_case("yes");
        let kind = if ambiguous { "ambiguous" } else { "person" };
        tx.execute(
            "INSERT OR REPLACE INTO biblical_people (
                id, source_dataset, source_person_id, display_name, name_sort, entity_kind,
                gender, birth_year, death_year, birth_precision, death_precision, description
             ) VALUES (?1,'theographic',?2,?3,?4,?5,?6,?7,?8,'theographic','theographic',?9)",
            params![
                id,
                person_id,
                name,
                norm(&name),
                kind,
                gender,
                birth,
                death,
                dict
            ],
        )?;
        if let Some(also) = rec.get(5) {
            for alias in also.split(';') {
                let a = alias.trim();
                if !a.is_empty() {
                    tx.execute(
                        "INSERT OR IGNORE INTO person_aliases (person_id, alias, alias_norm) VALUES (?1,?2,?3)",
                        params![id, a, norm(a)],
                    )?;
                }
            }
        }
        if let Some(verses) = rec.get(23) {
            refs += insert_verse_refs(&tx, "person", &id, verses)? as u64;
        }
        people += 1;
    }
    tx.commit()?;
    Ok((people, refs))
}

fn import_people_groups_csv(conn: &Connection, path: &Path) -> AppResult<u64> {
    let mut rdr = csv::Reader::from_path(path).map_err(|e| AppError::msg(e.to_string()))?;
    let tx = conn.unchecked_transaction()?;
    let mut n = 0u64;
    for result in rdr.records() {
        let rec = result.map_err(|e| AppError::msg(e.to_string()))?;
        let group_name = rec.get(0).unwrap_or("").trim();
        if group_name.is_empty() {
            continue;
        }
        let slug: String = group_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        let id = format!("theo_group:{slug}");
        let member_count = rec
            .get(1)
            .unwrap_or("")
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .count();
        let desc = format!(
            "Theographic people group; {member_count} member person IDs in source CSV."
        );
        tx.execute(
            "INSERT OR REPLACE INTO biblical_people (
                id, source_dataset, source_person_id, display_name, name_sort, entity_kind,
                gender, birth_year, death_year, birth_precision, death_precision, description
             ) VALUES (?1,'theographic',?2,?3,?4,'people_group',NULL,NULL,NULL,NULL,NULL,?5)",
            params![id, slug, group_name, norm(group_name), desc],
        )?;
        if let Some(verses) = rec.get(3) {
            let v = verses.trim();
            if v.contains('.') {
                insert_verse_refs(&tx, "person", &id, v)?;
            }
        }
        n += 1;
    }
    tx.commit()?;
    Ok(n)
}

fn import_places_csv(conn: &Connection, path: &Path) -> AppResult<(u64, u64)> {
    let mut rdr = csv::Reader::from_path(path).map_err(|e| AppError::msg(e.to_string()))?;
    let tx = conn.unchecked_transaction()?;
    let mut places = 0u64;
    let mut refs = 0u64;
    for result in rdr.records() {
        let rec = result.map_err(|e| AppError::msg(e.to_string()))?;
        let place_id = rec.get(3).unwrap_or("").trim();
        if place_id.is_empty() {
            continue;
        }
        let id = format!("theo_place:{place_id}");
        let name = rec
            .get(1)
            .or_else(|| rec.get(4))
            .unwrap_or(place_id)
            .trim()
            .to_string();
        let lat = rec.get(30).unwrap_or("").trim().parse::<f64>().ok();
        let lon = rec.get(31).unwrap_or("").trim().parse::<f64>().ok();
        let feature = rec.get(7).unwrap_or("").trim();
        let dict = rec.get(17).unwrap_or("").trim();
        tx.execute(
            "INSERT OR REPLACE INTO biblical_places (
                id, source_dataset, source_place_id, display_name, name_sort, place_type,
                latitude, longitude, coord_precision, confidence, description
             ) VALUES (?1,'theographic',?2,?3,?4,?5,?6,?7,'theographic',NULL,?8)",
            params![id, place_id, name, norm(&name), feature, lat, lon, dict],
        )?;
        if let Some(aliases) = rec.get(12) {
            for alias in aliases.split(';') {
                let a = alias.trim();
                if !a.is_empty() {
                    tx.execute(
                        "INSERT OR IGNORE INTO place_aliases (place_id, alias, alias_norm) VALUES (?1,?2,?3)",
                        params![id, a, norm(a)],
                    )?;
                }
            }
        }
        if let Some(verses) = rec.get(14) {
            refs += insert_verse_refs(&tx, "place", &id, verses)? as u64;
        }
        places += 1;
    }
    tx.commit()?;
    Ok((places, refs))
}

fn import_events_csv(conn: &Connection, path: &Path) -> AppResult<(u64, u64)> {
    let mut rdr = csv::Reader::from_path(path).map_err(|e| AppError::msg(e.to_string()))?;
    let tx = conn.unchecked_transaction()?;
    let mut events = 0u64;
    let mut refs = 0u64;
    for result in rdr.records() {
        let rec = result.map_err(|e| AppError::msg(e.to_string()))?;
        let event_id = rec.get(1).unwrap_or("").trim();
        if event_id.is_empty() {
            continue;
        }
        let id = format!("theo_event:{event_id}");
        let title = rec.get(0).unwrap_or("").trim().to_string();
        let start_raw = rec.get(2).unwrap_or("").trim();
        let parsed = parse_start_date(start_raw);
        let duration = rec.get(3).unwrap_or("").trim();
        let predecessor = rec.get(4).unwrap_or("").trim();
        let part_of = rec.get(7).unwrap_or("").trim();
        let notes = rec.get(12).unwrap_or("").trim();
        let sort_key = rec.get(15).unwrap_or("").trim().parse::<f64>().ok();
        let precision = match parsed.precision {
            crate::reference_data::theographic_chronology::DatePrecision::CalendarDay => {
                "calendar_day"
            }
            crate::reference_data::theographic_chronology::DatePrecision::ApproximateYear => {
                "approximate_year"
            }
            crate::reference_data::theographic_chronology::DatePrecision::YearAstronomical => {
                "astronomical_year"
            }
            crate::reference_data::theographic_chronology::DatePrecision::Unknown => "unknown",
        };
        let period_id = classify_event_period(parsed.astronomical_year, sort_key).map(str::to_string);
        tx.execute(
            "INSERT OR REPLACE INTO biblical_events (
                id, source_dataset, source_event_id, title, title_sort,
                start_year, end_year, date_precision, duration_label, description, chronology_note,
                period_id, start_date_raw, sort_key, range_approximate, predecessor_title, part_of_title, chronology_model
             ) VALUES (?1,'theographic',?2,?3,?4,?5,NULL,?6,?7,?8,?9,?10,?11,?12,0,?13,?14,'jones_traditional')",
            params![
                id,
                event_id,
                title,
                norm(&title),
                parsed.astronomical_year,
                precision,
                duration,
                notes,
                "Floyd Nolen Jones chronology via Theographic (ISO astronomical years).",
                period_id,
                start_raw,
                sort_key,
                predecessor,
                part_of,
            ],
        )?;
        if let Some(verses) = rec.get(8) {
            refs += insert_verse_refs(&tx, "event", &id, verses)? as u64;
        }
        events += 1;
    }
    tx.commit()?;
    Ok((events, refs))
}

fn insert_verse_refs(
    tx: &Connection,
    kind: &str,
    entity_id: &str,
    verses_csv: &str,
) -> AppResult<u32> {
    let mut n = 0u32;
    for part in verses_csv.split(',') {
        let raw = part.trim();
        if raw.is_empty() {
            continue;
        }
        if let Ok(r) = parse_openbible_ref(raw) {
            if !r.ok {
                continue;
            }
            tx.execute(
                "INSERT INTO scripture_entity_refs (
                    entity_kind, entity_id, osis_id, chapter, verse, verse_end, source_ref, resolve_status
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,'ok')",
                params![
                    kind,
                    entity_id,
                    r.osis_id,
                    r.chapter,
                    r.verse,
                    r.verse_end,
                    raw
                ],
            )?;
            n += 1;
        }
    }
    Ok(n)
}

pub fn seed_historical_periods(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM historical_periods", [])?;
    let periods = [
        ("creation", "Creation and early humanity", 10),
        ("patriarchs", "Patriarchs", 20),
        ("exodus", "Exodus and wilderness", 30),
        ("judges", "Conquest and Judges", 40),
        ("united", "United Kingdom", 50),
        ("divided", "Divided Kingdom", 60),
        ("exile", "Exile and restoration", 70),
        ("jesus", "Life and ministry of Jesus", 80),
        ("church", "Early Church", 90),
    ];
    for (id, label, order) in periods {
        conn.execute(
            "INSERT INTO historical_periods (id, label, sort_order, description) VALUES (?1,?2,?3,'')",
            params![id, label, order],
        )?;
    }
    Ok(())
}

pub fn rebuild_reference_fts(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM reference_search_fts", [])?;
    let mut stmt = conn.prepare(
        "SELECT p.id, p.display_name, COALESCE(p.description,''), p.entity_kind,
                COALESCE((SELECT GROUP_CONCAT(pa.alias, ' ') FROM person_aliases pa WHERE pa.person_id = p.id), '')
         FROM biblical_people p",
    )?;
    for row in stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    })? {
        let (id, title, body, kind, aliases) = row?;
        let fts_kind = if kind == "people_group" {
            "people_group"
        } else {
            "person"
        };
        conn.execute(
            "INSERT INTO reference_search_fts (entity_kind, entity_id, title, body, aliases)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![fts_kind, id, title, body, aliases],
        )?;
    }
    let mut pstmt = conn.prepare(
        "SELECT id, display_name, COALESCE(description,'') FROM biblical_places",
    )?;
    for row in pstmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))? {
        let (id, title, body) = row?;
        conn.execute(
            "INSERT INTO reference_search_fts (entity_kind, entity_id, title, body, aliases)
             VALUES ('place', ?1, ?2, ?3, '')",
            params![id, title, body],
        )?;
    }
    let mut estmt = conn.prepare(
        "SELECT id, title, COALESCE(description,'') FROM biblical_events",
    )?;
    for row in estmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))? {
        let (id, title, body) = row?;
        conn.execute(
            "INSERT INTO reference_search_fts (entity_kind, entity_id, title, body, aliases)
             VALUES ('event', ?1, ?2, ?3, '')",
            params![id, title, body],
        )?;
    }
    Ok(())
}