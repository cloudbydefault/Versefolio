use crate::error::{AppError, AppResult};
use crate::reference_data::openbible::parse_openbible_ref;
use rusqlite::{params, Connection};
use serde::Deserialize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

fn norm(s: &str) -> String {
    s.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

pub fn import_ancient_places(conn: &Connection, jsonl_path: &Path) -> AppResult<u64> {
    let file = File::open(jsonl_path).map_err(|e| AppError::msg(e.to_string()))?;
    let reader = BufReader::new(file);
    let tx = conn.unchecked_transaction()?;
    let mut n = 0u64;
    for line in reader.lines() {
        let line = line.map_err(|e| AppError::msg(e.to_string()))?;
        if line.trim().is_empty() {
            continue;
        }
        let row: AncientRow = serde_json::from_str(&line).map_err(|e| AppError::msg(e.to_string()))?;
        let id = format!("ob_geo:{}", row.id);
        let name = row.friendly_id.trim();
        if name.is_empty() {
            continue;
        }
        let mut lat: Option<f64> = None;
        let mut lon: Option<f64> = None;
        let mut precision = "unknown";
        if let Some(ident) = row.identifications.first() {
            if let Some(res) = ident.resolutions.first() {
                if let Some(ll) = &res.lonlat {
                    let parts: Vec<&str> = ll.split(',').collect();
                    if parts.len() == 2 {
                        lon = parts[0].trim().parse().ok();
                        lat = parts[1].trim().parse().ok();
                        precision = res.lonlat_type.as_deref().unwrap_or("point");
                    }
                }
            }
        }
        let types = row.types.join(", ");
        tx.execute(
            "INSERT OR REPLACE INTO biblical_places (
                id, source_dataset, source_place_id, display_name, name_sort, place_type,
                latitude, longitude, coord_precision, confidence, description
             ) VALUES (?1,'openbible_geocoding',?2,?3,?4,?5,?6,?7,?8,NULL,'')",
            params![id, row.id, name, norm(name), types, lat, lon, precision],
        )?;
        if let Some(verses) = &row.verses {
            for v in verses {
                if let Ok(r) = parse_openbible_ref(&v.osis) {
                    if r.ok {
                        tx.execute(
                            "INSERT INTO scripture_entity_refs (
                                entity_kind, entity_id, osis_id, chapter, verse, verse_end, source_ref, resolve_status
                             ) VALUES ('place', ?1, ?2, ?3, ?4, ?5, ?6, 'ok')",
                            params![id, r.osis_id, r.chapter, r.verse, r.verse_end, v.osis],
                        )?;
                    }
                }
            }
        }
        n += 1;
    }
    tx.commit()?;
    Ok(n)
}

#[derive(Debug, Deserialize)]
struct AncientRow {
    id: String,
    friendly_id: String,
    #[serde(default)]
    types: Vec<String>,
    identifications: Vec<Identification>,
    #[serde(default)]
    verses: Option<Vec<VerseRow>>,
}

#[derive(Debug, Deserialize)]
struct Identification {
    #[serde(default)]
    resolutions: Vec<Resolution>,
}

#[derive(Debug, Deserialize)]
struct Resolution {
    lonlat: Option<String>,
    lonlat_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VerseRow {
    osis: String,
}