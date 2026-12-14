use crate::error::{AppError, AppResult};
use crate::reference_data::tipnr_validate::{looks_like_tipnr_master_record, normalize_tipnr_display_name};
use crate::reference_data::openbible::parse_openbible_ref;
use rusqlite::{params, Connection};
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

fn slug_key(key: &str) -> String {
    key.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .chars()
        .take(160)
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipnrSection {
    None,
    Person,
    Place,
    Other,
}

pub struct TipnrImportStats {
    pub people: u64,
    pub places: u64,
    pub person_refs: u64,
    pub place_refs: u64,
    pub aliases: u64,
    pub rejected_master_rows: u64,
}

struct EntityDraft {
    id: String,
    source_kind: &'static str,
    entity_kind: &'static str,
    display_name: String,
    tipnr_key: String,
    u_strong: Option<String>,
    description: String,
    original_forms: Vec<String>,
    strong_ids: Vec<String>,
    aliases: Vec<String>,
}

impl EntityDraft {
    fn flush(self, tx: &Connection, stats: &mut TipnrImportStats) -> AppResult<()> {
        let original_forms = self.original_forms.join(" | ");
        let strong_ids = self.strong_ids.join(", ");
        if self.source_kind == "person" {
            tx.execute(
                "INSERT OR REPLACE INTO biblical_people (
                    id, source_dataset, source_person_id, display_name, name_sort, entity_kind,
                    gender, birth_year, death_year, birth_precision, death_precision, description,
                    tipnr_unique_name, u_strong, original_forms, strong_ids
                 ) VALUES (?1,'stepbible-tipnr',?2,?3,?4,?5,NULL,NULL,NULL,NULL,NULL,?6,?7,?8,?9,?10)",
                params![
                    self.id,
                    self.tipnr_key,
                    self.display_name,
                    norm(&self.display_name),
                    self.entity_kind,
                    self.description,
                    self.tipnr_key,
                    self.u_strong,
                    original_forms,
                    strong_ids,
                ],
            )?;
            stats.people += 1;
        } else {
            tx.execute(
                "INSERT OR REPLACE INTO biblical_places (
                    id, source_dataset, source_place_id, display_name, name_sort, place_type,
                    latitude, longitude, coord_precision, confidence, description,
                    tipnr_unique_name, u_strong, original_forms, strong_ids
                 ) VALUES (?1,'stepbible-tipnr',?2,?3,?4,'place',NULL,NULL,'tipnr',NULL,?5,?6,?7,?8,?9)",
                params![
                    self.id,
                    self.tipnr_key,
                    self.display_name,
                    norm(&self.display_name),
                    self.description,
                    self.tipnr_key,
                    self.u_strong,
                    original_forms,
                    strong_ids,
                ],
            )?;
            stats.places += 1;
        }
        for alias in self.aliases {
            if self.source_kind == "person" {
                tx.execute(
                    "INSERT OR IGNORE INTO person_aliases (person_id, alias, alias_norm) VALUES (?1,?2,?3)",
                    params![self.id, alias, norm(&alias)],
                )?;
            } else {
                tx.execute(
                    "INSERT OR IGNORE INTO place_aliases (place_id, alias, alias_norm) VALUES (?1,?2,?3)",
                    params![self.id, alias, norm(&alias)],
                )?;
            }
            stats.aliases += 1;
        }
        Ok(())
    }
}

fn parse_master_key(first: &str) -> Option<(String, String, Option<String>)> {
    let first = first.trim();
    if !looks_like_tipnr_master_record(first) {
        return None;
    }
    let at = first.find('@')?;
    let display_raw = first[..at].trim();
    let eq_idx = first[at..]
        .find('=')
        .map(|i| at + i)
        .or_else(|| first[at..].find('═').map(|i| at + i))?;
    let u_strong = {
        let s = first[eq_idx + 1..].trim();
        if s.is_empty() {
            None
        } else {
            Some(s.to_string())
        }
    };
    let display = normalize_tipnr_display_name(display_raw);
    if display.is_empty() {
        return None;
    }
    Some((display, first.to_string(), u_strong))
}

fn parse_original_and_strong(col: &str) -> (Option<String>, Option<String>) {
    let col = col.trim();
    if col.is_empty() {
        return (None, None);
    }
    let strong = col.split('«').next().map(|s| s.trim().to_string());
    let original = col
        .split('=')
        .nth(1)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    (original, strong)
}

fn parse_ref_list(raw: &str, entity_kind: &str, entity_id: &str, tx: &Connection) -> AppResult<u32> {
    let mut n = 0u32;
    for part in raw.split(';') {
        let mut token = part.trim();
        if token.is_empty() {
            continue;
        }
        if token.starts_with("LXX") {
            token = token.trim_start_matches("LXX").trim();
        }
        while token
            .chars()
            .last()
            .is_some_and(|c| c.is_ascii_alphabetic())
        {
            token = &token[..token.len() - 1];
        }
        if let Ok(r) = parse_openbible_ref(token) {
            if !r.ok {
                continue;
            }
            tx.execute(
                "INSERT INTO scripture_entity_refs (
                    entity_kind, entity_id, osis_id, chapter, verse, verse_end, source_ref, resolve_status
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,'ok')",
                params![
                    entity_kind,
                    entity_id,
                    r.osis_id,
                    r.chapter,
                    r.verse,
                    r.verse_end,
                    token
                ],
            )?;
            n += 1;
        }
    }
    Ok(n)
}

fn entity_kind_from_type(section: TipnrSection, type_col: &str) -> Option<&'static str> {
    let t = type_col.trim();
    match section {
        TipnrSection::Person => match t {
            "Male" | "Female" => Some("person"),
            "Group" => Some("people_group"),
            "Place" => None,
            _ if t.contains("Male") || t.contains("Female") => Some("person"),
            _ if t.eq_ignore_ascii_case("Group") => Some("people_group"),
            _ => Some("person"),
        },
        TipnrSection::Place => Some("place"),
        _ => None,
    }
}

pub fn import_tipnr(conn: &Connection, path: &Path) -> AppResult<TipnrImportStats> {
    let file = File::open(path).map_err(|e| AppError::msg(e.to_string()))?;
    let reader = BufReader::new(file);
    conn.execute(
        "DELETE FROM biblical_people WHERE source_dataset='stepbible-tipnr'",
        [],
    )?;
    conn.execute(
        "DELETE FROM biblical_places WHERE source_dataset='stepbible-tipnr'",
        [],
    )?;
    conn.execute(
        "DELETE FROM scripture_entity_refs WHERE entity_id LIKE 'tipnr_%'",
        [],
    )?;
    conn.execute(
        "DELETE FROM person_aliases WHERE person_id LIKE 'tipnr_person:%'",
        [],
    )?;
    conn.execute(
        "DELETE FROM place_aliases WHERE place_id LIKE 'tipnr_place:%'",
        [],
    )?;

    let tx = conn.unchecked_transaction()?;
    let mut stats = TipnrImportStats {
        people: 0,
        places: 0,
        person_refs: 0,
        place_refs: 0,
        aliases: 0,
        rejected_master_rows: 0,
    };
    let mut section = TipnrSection::None;
    let mut draft: Option<EntityDraft> = None;

    let flush = |draft: EntityDraft, tx: &Connection, stats: &mut TipnrImportStats| {
        draft.flush(tx, stats)
    };

    for line in reader.lines() {
        let line = line.map_err(|e| AppError::msg(e.to_string()))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.contains("$==========") {
            if trimmed.to_ascii_uppercase().contains("PERSON") {
                section = TipnrSection::Person;
            } else if trimmed.to_ascii_uppercase().contains("PLACE") {
                section = TipnrSection::Place;
            } else if trimmed.to_ascii_uppercase().contains("OTHER") {
                section = TipnrSection::Other;
            }
            continue;
        }
        if section == TipnrSection::None || section == TipnrSection::Other {
            continue;
        }
        if trimmed.starts_with('‖') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.is_empty() {
            continue;
        }
        let col0 = cols[0].trim();
        if col0.starts_with('@') && !looks_like_tipnr_master_record(col0) {
            stats.rejected_master_rows += 1;
            continue;
        }
        let col0_normalized = col0
            .strip_prefix('–')
            .or_else(|| col0.strip_prefix('-'))
            .map(|s| s.trim())
            .unwrap_or(col0);

        if col0.starts_with('–') || col0.starts_with('-') {
            let sig = col0_normalized.split_whitespace().next().unwrap_or("");
            if sig != "Named" {
                continue;
            }
            let Some(ref mut d) = draft else {
                continue;
            };
            if cols.len() >= 4 {
                let alias = cols[3].trim();
                if !alias.is_empty() && !alias.starts_with('=') && !alias.contains(';') {
                    d.aliases.push(alias.to_string());
                }
            }
            if cols.len() >= 3 {
                let (orig, dstrong) = parse_original_and_strong(cols[2]);
                if let Some(o) = orig {
                    d.original_forms.push(o);
                }
                if let Some(s) = dstrong {
                    if !d.strong_ids.iter().any(|x| x == &s) {
                        d.strong_ids.push(s);
                    }
                }
            }
            let refs_idx = if cols.len() >= 7 {
                6
            } else if cols.len() >= 5 {
                4
            } else {
                usize::MAX
            };
            if refs_idx != usize::MAX {
                let refs = cols[refs_idx].trim();
                if !refs.is_empty() {
                    let kind = if d.source_kind == "person" {
                        "person"
                    } else {
                        "place"
                    };
                    let n = parse_ref_list(refs, kind, &d.id, &tx)?;
                    if d.source_kind == "person" {
                        stats.person_refs += n as u64;
                    } else {
                        stats.place_refs += n as u64;
                    }
                }
            }
            continue;
        }

        if col0.contains('@') && (col0.contains('=') || col0.contains('═')) && parse_master_key(col0).is_none() {
            if !col0.starts_with('–') && !col0.starts_with('-') {
                stats.rejected_master_rows += 1;
            }
        }
        if let Some((display, tipnr_key, u_strong)) = parse_master_key(col0) {
            if let Some(d) = draft.take() {
                flush(d, &tx, &mut stats)?;
            }
            let type_col = cols.last().map(|s| s.trim()).unwrap_or("");
            let source_kind = if section == TipnrSection::Place {
                "place"
            } else {
                "person"
            };
            let entity_kind = match entity_kind_from_type(section, type_col) {
                Some(k) => k,
                None => continue,
            };
            let prefix = if source_kind == "person" {
                "tipnr_person"
            } else {
                "tipnr_place"
            };
            let id = format!("{prefix}:{}", slug_key(&tipnr_key));
            let desc = cols.get(1).unwrap_or(&"").trim().to_string();
            let mut strong_ids = Vec::new();
            if let Some(ref s) = u_strong {
                strong_ids.push(s.clone());
            }
            draft = Some(EntityDraft {
                id,
                source_kind,
                entity_kind,
                display_name: display,
                tipnr_key,
                u_strong,
                description: desc,
                original_forms: Vec::new(),
                strong_ids,
                aliases: Vec::new(),
            });
        }
    }
    if let Some(d) = draft.take() {
        flush(d, &tx, &mut stats)?;
    }
    tx.commit()?;
    Ok(stats)
}