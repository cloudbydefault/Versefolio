use crate::db::workspace_prayer::{
    attach_scripture_to_card, create_journal_entry, create_prayer_card, create_prayer_item,
    delete_journal_entry, delete_prayer_card, delete_prayer_item, get_prayer_card, list_prayer_cards,
    set_prayer_card_status, set_prayer_item_answered, update_journal_entry, update_prayer_card,
    update_prayer_item,
};
use crate::db::workspace_prayer_themes::{
    create_prayer_custom_theme, delete_prayer_custom_theme, list_prayer_custom_themes,
    prayer_custom_theme_usage_count, rename_prayer_custom_theme, set_prayer_custom_theme_color,
};
use crate::models::{
    PrayerCardDetail, PrayerCardFilter, PrayerCardSummary, PrayerCustomTheme, PrayerItem,
    PrayerJournalEntry, ScriptureCitationParseResult, VerseRef,
};
use crate::reference::citation::{
    compact_label_for_refs, parse_citations_to_refs, verify_verse_refs,
};
use crate::reference::parser::load_alias_map;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn prayer_cards_list(
    state: State<'_, AppState>,
    filter: PrayerCardFilter,
    search: Option<String>,
) -> Result<Vec<PrayerCardSummary>, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    list_prayer_cards(&conn, filter, search.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_card_get(state: State<'_, AppState>, card_id: String) -> Result<PrayerCardDetail, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    get_prayer_card(&conn, &card_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_card_create(
    state: State<'_, AppState>,
    title: String,
    purpose: String,
    theme: String,
    color: String,
    country: Option<String>,
    city: Option<String>,
) -> Result<PrayerCardSummary, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    create_prayer_card(
        &conn,
        &title,
        &purpose,
        &theme,
        &color,
        country.as_deref(),
        city.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_card_update(
    state: State<'_, AppState>,
    card_id: String,
    title: String,
    purpose: String,
    theme: String,
    color: String,
    country: Option<String>,
    city: Option<String>,
) -> Result<PrayerCardSummary, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    update_prayer_card(
        &conn,
        &card_id,
        &title,
        &purpose,
        &theme,
        &color,
        country.as_deref(),
        city.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_card_set_archived(
    state: State<'_, AppState>,
    card_id: String,
    archived: bool,
) -> Result<(), String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    set_prayer_card_status(&conn, &card_id, archived).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_card_delete(state: State<'_, AppState>, card_id: String) -> Result<(), String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    delete_prayer_card(&conn, &card_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_item_create(
    state: State<'_, AppState>,
    card_id: String,
    title: String,
    body: String,
    country: Option<String>,
    city: Option<String>,
) -> Result<PrayerItem, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    create_prayer_item(
        &conn,
        &card_id,
        &title,
        &body,
        country.as_deref(),
        city.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_item_update(
    state: State<'_, AppState>,
    item_id: String,
    title: String,
    body: String,
    country: Option<String>,
    city: Option<String>,
    request_date: Option<String>,
    is_answered: Option<bool>,
) -> Result<PrayerItem, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    update_prayer_item(
        &conn,
        &item_id,
        &title,
        &body,
        country.as_deref(),
        city.as_deref(),
        request_date.as_deref(),
        is_answered,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_item_set_answered(
    state: State<'_, AppState>,
    item_id: String,
    answered: bool,
) -> Result<PrayerItem, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    set_prayer_item_answered(&conn, &item_id, answered).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_item_delete(state: State<'_, AppState>, item_id: String) -> Result<(), String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    delete_prayer_item(&conn, &item_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_journal_create(
    state: State<'_, AppState>,
    card_id: String,
    entry_kind: String,
    body: String,
    entry_date: String,
    country: Option<String>,
    city: Option<String>,
    scripture_refs: Vec<VerseRef>,
) -> Result<PrayerJournalEntry, String> {
    let scripture = state.scripture.lock().map_err(|e| e.to_string())?;
    verify_verse_refs(&scripture, &scripture_refs).map_err(|e| e.to_string())?;
    drop(scripture);
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    create_journal_entry(
        &conn,
        &card_id,
        &entry_kind,
        &body,
        &entry_date,
        country.as_deref(),
        city.as_deref(),
        &scripture_refs,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_journal_update(
    state: State<'_, AppState>,
    entry_id: String,
    entry_kind: String,
    body: String,
    entry_date: String,
    country: Option<String>,
    city: Option<String>,
    scripture_refs: Vec<VerseRef>,
) -> Result<PrayerJournalEntry, String> {
    let scripture = state.scripture.lock().map_err(|e| e.to_string())?;
    verify_verse_refs(&scripture, &scripture_refs).map_err(|e| e.to_string())?;
    drop(scripture);
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    update_journal_entry(
        &conn,
        &entry_id,
        &entry_kind,
        &body,
        &entry_date,
        country.as_deref(),
        city.as_deref(),
        &scripture_refs,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_journal_delete(state: State<'_, AppState>, entry_id: String) -> Result<(), String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    delete_journal_entry(&conn, &entry_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_card_attach_scripture(
    state: State<'_, AppState>,
    card_id: String,
    scripture_refs: Vec<VerseRef>,
) -> Result<PrayerJournalEntry, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    attach_scripture_to_card(&conn, &card_id, &scripture_refs).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_custom_themes_list(
    state: State<'_, AppState>,
) -> Result<Vec<PrayerCustomTheme>, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    list_prayer_custom_themes(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_custom_theme_create(
    state: State<'_, AppState>,
    name: String,
    default_color: Option<String>,
) -> Result<PrayerCustomTheme, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    create_prayer_custom_theme(&conn, &name, default_color.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_custom_theme_rename(
    state: State<'_, AppState>,
    theme_id: String,
    name: String,
) -> Result<PrayerCustomTheme, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    rename_prayer_custom_theme(&conn, &theme_id, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_custom_theme_set_color(
    state: State<'_, AppState>,
    theme_id: String,
    default_color: Option<String>,
) -> Result<PrayerCustomTheme, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    set_prayer_custom_theme_color(&conn, &theme_id, default_color.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_custom_theme_usage(
    state: State<'_, AppState>,
    theme_id: String,
) -> Result<u32, String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    let name: String = conn
        .query_row(
            "SELECT name FROM prayer_custom_themes WHERE id = ?1",
            [&theme_id],
            |r| r.get(0),
        )
        .map_err(|_| "Custom theme not found".to_string())?;
    prayer_custom_theme_usage_count(&conn, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn prayer_custom_theme_delete(
    state: State<'_, AppState>,
    theme_id: String,
    reassign_to: Option<String>,
    clear_association: bool,
) -> Result<(), String> {
    let conn = state.workspace.lock().map_err(|e| e.to_string())?;
    delete_prayer_custom_theme(
        &conn,
        &theme_id,
        reassign_to.as_deref(),
        clear_association,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn scripture_parse_citations(
    state: State<'_, AppState>,
    query: String,
    edition_id: String,
) -> Result<ScriptureCitationParseResult, String> {
    let scripture = state.scripture.lock().map_err(|e| e.to_string())?;
    let aliases = load_alias_map(&scripture).map_err(|e| e.to_string())?;
    let refs = parse_citations_to_refs(&scripture, &edition_id, &query, &aliases)
        .map_err(|e| e.to_string())?;
    let label = compact_label_for_refs(&scripture, &refs).map_err(|e| e.to_string())?;
    Ok(ScriptureCitationParseResult { refs, label })
}

#[tauri::command]
pub fn scripture_label_verse_refs(
    state: State<'_, AppState>,
    refs: Vec<VerseRef>,
) -> Result<String, String> {
    let scripture = state.scripture.lock().map_err(|e| e.to_string())?;
    compact_label_for_refs(&scripture, &refs).map_err(|e| e.to_string())
}