use crate::db::scripture::verse_display;
use crate::models::{
    CrossReferenceHit, ReferenceDiagnostics, ReferenceEntityBreakdown, ReferenceEntityHit,
    ReferenceSearchHit, ReferenceSourceSummary,
};
use crate::reference_data::queries::{
    browse_entities, cross_references_from_verse, cross_references_to_verse, entities_at_verse,
    places_map_search,
    event_detail, person_detail, place_detail, places_with_coordinates, reference_search,
    timeline_events, timeline_events_total, timeline_period_counts, timeline_periods,
};
use crate::models::{
    ReferenceEventDetail, ReferenceHistoricalPeriod, ReferencePersonDetail, ReferencePlaceDetail,
    ReferencePlaceMapPoint, TimelinePeriodCount,
};
use crate::state::AppState;
use tauri::State;

#[derive(Debug, serde::Serialize)]
pub struct CrossReferencePage {
    pub hits: Vec<CrossReferenceHit>,
    pub total: u32,
}

#[tauri::command]
pub fn reference_cross_references(
    osis_id: String,
    chapter: u32,
    verse: u32,
    edition_id: String,
    sort: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<CrossReferencePage, String> {
    let reference = state.reference.lock().unwrap();
    let scripture = state.scripture.lock().unwrap();
    let (hits, total) = cross_references_from_verse(
        &reference,
        &osis_id,
        chapter,
        verse,
        offset.unwrap_or(0),
        limit.unwrap_or(40),
        sort.as_deref().unwrap_or("votes"),
    )
    .map_err(|e| e.to_string())?;
    let mut enriched = Vec::with_capacity(hits.len());
    for mut h in hits {
        h.display_text = verse_display(
            &scripture,
            &edition_id,
            &h.osis_id,
            h.chapter,
            h.verse,
        )
        .ok();
        enriched.push(h);
    }
    Ok(CrossReferencePage {
        hits: enriched,
        total,
    })
}

#[tauri::command]
pub fn reference_cross_references_incoming(
    osis_id: String,
    chapter: u32,
    verse: u32,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<CrossReferenceHit>, String> {
    let reference = state.reference.lock().unwrap();
    cross_references_to_verse(&reference, &osis_id, chapter, verse, limit.unwrap_or(20))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_entities_at_verse(
    osis_id: String,
    chapter: u32,
    verse: u32,
    entity_kind: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<ReferenceEntityHit>, String> {
    let reference = state.reference.lock().unwrap();
    entities_at_verse(
        &reference,
        &osis_id,
        chapter,
        verse,
        entity_kind.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_explorer_search(
    query: String,
    kinds: Option<Vec<String>>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<ReferenceSearchHit>, String> {
    let reference = state.reference.lock().unwrap();
    reference_search(
        &reference,
        &query,
        kinds.as_deref(),
        limit.unwrap_or(40),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_person_detail(
    id: String,
    state: State<'_, AppState>,
) -> Result<Option<ReferencePersonDetail>, String> {
    let reference = state.reference.lock().unwrap();
    person_detail(&reference, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_place_detail(
    id: String,
    state: State<'_, AppState>,
) -> Result<Option<ReferencePlaceDetail>, String> {
    let reference = state.reference.lock().unwrap();
    place_detail(&reference, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_event_detail(
    id: String,
    state: State<'_, AppState>,
) -> Result<Option<ReferenceEventDetail>, String> {
    let reference = state.reference.lock().unwrap();
    event_detail(&reference, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_places_map_points(
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<ReferencePlaceMapPoint>, String> {
    let reference = state.reference.lock().unwrap();
    places_with_coordinates(&reference, limit.unwrap_or(800)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_places_map_search(
    query: String,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<ReferencePlaceMapPoint>, String> {
    let reference = state.reference.lock().unwrap();
    places_map_search(&reference, &query, limit.unwrap_or(40)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_entity_browse(
    entity_kind: String,
    query: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<ReferenceSearchHit>, String> {
    let reference = state.reference.lock().unwrap();
    browse_entities(
        &reference,
        &entity_kind,
        query.as_deref(),
        limit.unwrap_or(60),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_timeline_periods(
    state: State<'_, AppState>,
) -> Result<Vec<ReferenceHistoricalPeriod>, String> {
    let reference = state.reference.lock().unwrap();
    timeline_periods(&reference).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_timeline_period_counts(
    state: State<'_, AppState>,
) -> Result<Vec<TimelinePeriodCount>, String> {
    let reference = state.reference.lock().unwrap();
    timeline_period_counts(&reference)
        .map(|rows| {
            rows.into_iter()
                .map(|(period_id, count)| TimelinePeriodCount {
                    period_id,
                    count: count.max(0) as u64,
                })
                .collect()
        })
        .map_err(|e| e.to_string())
}

#[derive(Debug, serde::Serialize)]
pub struct TimelineEventsMeta {
    pub total_in_corpus: u64,
}

#[tauri::command]
pub fn reference_timeline_events(
    limit: Option<u32>,
    narrative: Option<bool>,
    period_id: Option<String>,
    query: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<ReferenceEventDetail>, String> {
    let reference = state.reference.lock().unwrap();
    timeline_events(
        &reference,
        limit.unwrap_or(400),
        narrative.unwrap_or(true),
        period_id.as_deref(),
        query.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reference_timeline_events_meta(state: State<'_, AppState>) -> Result<TimelineEventsMeta, String> {
    let reference = state.reference.lock().unwrap();
    let total = timeline_events_total(&reference).map_err(|e| e.to_string())?;
    Ok(TimelineEventsMeta {
        total_in_corpus: total.max(0) as u64,
    })
}

#[tauri::command]
pub fn reference_diagnostics(state: State<'_, AppState>) -> Result<ReferenceDiagnostics, String> {
    let reference = state.reference.lock().unwrap();
    let cross_reference_edges: u64 = reference
        .query_row("SELECT COUNT(*) FROM cross_reference_edges", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let cross_reference_unresolved: u64 = reference
        .query_row(
            "SELECT COUNT(*) FROM cross_reference_edges WHERE resolve_status!='ok'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    let biblical_people: u64 = reference
        .query_row("SELECT COUNT(*) FROM biblical_people", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let biblical_places: u64 = reference
        .query_row("SELECT COUNT(*) FROM biblical_places", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let biblical_events: u64 = reference
        .query_row("SELECT COUNT(*) FROM biblical_events", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let scripture_entity_refs: u64 = reference
        .query_row("SELECT COUNT(*) FROM scripture_entity_refs", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let mut stmt = reference
        .prepare("SELECT id, license, attribution, imported_row_count FROM source_datasets")
        .map_err(|e| e.to_string())?;
    let source_datasets = stmt
        .query_map([], |row| {
            Ok(ReferenceSourceSummary {
                id: row.get(0)?,
                license: row.get(1)?,
                attribution: row.get(2)?,
                imported_row_count: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let reference_schema_version = crate::reference_data::schema::read_reference_schema_version(
        &reference,
    );
    let count = |sql: &str| -> Result<u64, String> {
        reference
            .query_row(sql, [], |r| r.get(0))
            .map_err(|e| e.to_string())
    };
    let entity_breakdown = ReferenceEntityBreakdown {
        theographic_unique_people: count(
            "SELECT COUNT(*) FROM biblical_people WHERE source_dataset='theographic' AND entity_kind IN ('person','ambiguous')",
        )?,
        theographic_people_groups: count(
            "SELECT COUNT(*) FROM biblical_people WHERE source_dataset='theographic' AND entity_kind='people_group'",
        )?,
        theographic_events: count(
            "SELECT COUNT(DISTINCT source_event_id) FROM biblical_events WHERE source_dataset='theographic'",
        )?,
        theographic_places: count(
            "SELECT COUNT(*) FROM biblical_places WHERE source_dataset='theographic'",
        )?,
        tipnr_people: count(
            "SELECT COUNT(*) FROM biblical_people WHERE source_dataset='stepbible-tipnr'",
        )?,
        tipnr_places: count(
            "SELECT COUNT(*) FROM biblical_places WHERE source_dataset='stepbible-tipnr'",
        )?,
        person_aliases: count("SELECT COUNT(*) FROM person_aliases")?,
        person_scripture_associations: count(
            "SELECT COUNT(*) FROM scripture_entity_refs WHERE entity_kind='person'",
        )?,
        place_scripture_associations: count(
            "SELECT COUNT(*) FROM scripture_entity_refs WHERE entity_kind='place'",
        )?,
        event_scripture_associations: count(
            "SELECT COUNT(*) FROM scripture_entity_refs WHERE entity_kind='event'",
        )?,
        entity_crosswalk_rows: count("SELECT COUNT(*) FROM entity_crosswalk").unwrap_or(0),
    };
    Ok(ReferenceDiagnostics {
        reference_schema_version,
        cross_reference_edges,
        cross_reference_unresolved,
        biblical_people,
        biblical_places,
        biblical_events,
        scripture_entity_refs,
        entity_breakdown,
        source_datasets,
    })
}