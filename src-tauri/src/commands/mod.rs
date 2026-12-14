use crate::db::lexical::{
    get_ol_chapter, get_ol_chapter_for_translation, lexicon_lookup, lexicon_occurrences,
    lexicon_search,
    morphology_expansion as db_morphology_expansion,
    search_strong_occurrences as db_search_strong_occurrences,
};
use crate::db::translation_annotations::{
    clear_edition, edition_has_annotations, edition_status, import_jsonl, list_chapter_annotations,
};
use crate::models::TranslationAnnotationValidation;
use crate::db::scripture::{
    get_chapter, get_chapter_meta, library_diagnostics, list_books, list_editions,
    list_verse_labels, resolve_neighbor_chapter, search_page, search_text,
};
use crate::search::suggest::suggest;
use crate::db::workspace::{
    add_space_item, add_space_lexical_item, create_space, delete_space, list_space_items,
    list_spaces, list_tags,
    remove_space_item, restore_space_item, set_item_tags, set_space_tags, space_tags,
    update_space, update_space_item_note, get_setting, set_setting,
};
use crate::models::{
    AppInitStatus, BookInfo, ChapterMeta, ChapterNavResult, EditionInfo, LibraryDiagnostics,
    LexiconEntry, LexiconOccurrence, OlToken, SearchHit, SearchPageResult, SearchSuggestion,
    SpaceItemDetail, SpaceSummary, TagInfo, TranslationWordAnnotation, VerseDetail, VerseLabelMeta,
    VerseRef,
};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_init_status(state: State<'_, AppState>) -> Result<AppInitStatus, String> {
    state.init_status().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_editions(state: State<'_, AppState>) -> Result<Vec<EditionInfo>, String> {
    let conn = state.scripture.lock().unwrap();
    list_editions(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_books(state: State<'_, AppState>) -> Result<Vec<BookInfo>, String> {
    let conn = state.scripture.lock().unwrap();
    list_books(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_chapter(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    state: State<'_, AppState>,
) -> Result<Vec<VerseDetail>, String> {
    let conn = state.scripture.lock().unwrap();
    get_chapter(&conn, &edition_id, &osis_id, chapter).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_verses_page(
    query: String,
    edition_id: Option<String>,
    testament: Option<String>,
    book_osis: Option<String>,
    sort: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<SearchPageResult, String> {
    let conn = state.scripture.lock().unwrap();
    let testament = testament.map(|t| t.to_ascii_uppercase());
    search_page(
        &conn,
        &query,
        edition_id.as_deref(),
        testament.as_deref(),
        book_osis.as_deref(),
        offset.unwrap_or(0),
        limit.unwrap_or(50),
        sort.as_deref() == Some("canonical"),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_suggest(
    prefix: String,
    edition_id: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<SearchSuggestion>, String> {
    let conn = state.scripture.lock().unwrap();
    suggest(
        &conn,
        &prefix,
        edition_id.as_deref(),
        limit.unwrap_or(12),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_verse_labels(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    state: State<'_, AppState>,
) -> Result<Vec<VerseLabelMeta>, String> {
    let conn = state.scripture.lock().unwrap();
    list_verse_labels(&conn, &edition_id, &osis_id, chapter).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn lexicon_entry_lookup(strong: String, state: State<'_, AppState>) -> Result<Option<LexiconEntry>, String> {
    let conn = state.scripture.lock().unwrap();
    lexicon_lookup(&conn, &strong).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn lexicon_entries_search(
    query: String,
    language: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<LexiconEntry>, String> {
    let conn = state.scripture.lock().unwrap();
    lexicon_search(&conn, &query, language.as_deref(), limit.unwrap_or(30))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn lexicon_entry_occurrences(
    strong_extended: String,
    state: State<'_, AppState>,
) -> Result<Vec<LexiconOccurrence>, String> {
    let conn = state.scripture.lock().unwrap();
    lexicon_occurrences(&conn, &strong_extended).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_ol_chapter(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    translation_edition_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<OlToken>, String> {
    let conn = state.scripture.lock().unwrap();
    if let Some(tr) = translation_edition_id {
        if tr != edition_id {
            return get_ol_chapter_for_translation(&conn, &edition_id, &tr, &osis_id, chapter)
                .map_err(|e| e.to_string());
        }
    }
    get_ol_chapter(&conn, &edition_id, &osis_id, chapter).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn morphology_expansion_lookup(
    code: String,
    language: String,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let conn = state.scripture.lock().unwrap();
    db_morphology_expansion(&conn, &code, &language).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_strong_occurrences(
    strong: String,
    edition_id: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<OlToken>, String> {
    let conn = state.scripture.lock().unwrap();
    db_search_strong_occurrences(
        &conn,
        &strong,
        edition_id.as_deref(),
        offset.unwrap_or(0),
        limit.unwrap_or(50),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_book_chapters(
    edition_id: String,
    osis_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ChapterMeta>, String> {
    let conn = state.scripture.lock().unwrap();
    Ok(get_chapter_meta(&conn, &edition_id, &osis_id)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|(ch, count)| ChapterMeta {
            chapter: ch,
            verse_count: count,
        })
        .collect())
}

#[tauri::command]
pub fn navigate_chapter(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    delta: i32,
    state: State<'_, AppState>,
) -> Result<Option<ChapterNavResult>, String> {
    let conn = state.scripture.lock().unwrap();
    let next = resolve_neighbor_chapter(&conn, &edition_id, &osis_id, chapter, delta)
        .map_err(|e| e.to_string())?;
    Ok(next.map(|(book, ch)| ChapterNavResult {
        osis_id: book,
        chapter: ch,
        chapters: vec![],
    }))
}

#[tauri::command]
pub fn get_library_diagnostics(state: State<'_, AppState>) -> Result<LibraryDiagnostics, String> {
    let conn = state.scripture.lock().unwrap();
    let active_corpus_path = state.scripture_path.display().to_string();
    let bundled_corpus_path = state
        .bundled_corpus_path
        .as_ref()
        .map(|p| p.display().to_string());
    library_diagnostics(
        &conn,
        crate::db::scripture::LibraryDiagnosticsContext {
            active_corpus_path: &active_corpus_path,
            bundled_corpus_path: bundled_corpus_path.as_deref(),
            bundled_fingerprint: state.bundled_content_fingerprint.as_deref(),
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_verses(
    query: String,
    edition_id: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<SearchHit>, String> {
    let conn = state.scripture.lock().unwrap();
    search_text(
        &conn,
        &query,
        edition_id.as_deref(),
        limit.unwrap_or(50),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_list(state: State<'_, AppState>) -> Result<Vec<SpaceSummary>, String> {
    let conn = state.workspace.lock().unwrap();
    list_spaces(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_create(
    name: String,
    note: Option<String>,
    state: State<'_, AppState>,
) -> Result<SpaceSummary, String> {
    let conn = state.workspace.lock().unwrap();
    create_space(&conn, &name, note.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_update(
    space_id: String,
    name: Option<String>,
    note: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    if let Some(n) = name.as_deref() {
        update_space(&conn, &space_id, Some(n), None).map_err(|e| e.to_string())?;
    }
    if let Some(n) = note {
        update_space(&conn, &space_id, None, Some(Some(n.as_str())))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn spaces_delete(space_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    delete_space(&conn, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_items(
    space_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<SpaceItemDetail>, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    list_space_items(&scripture, &workspace, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_add_item(
    space_id: String,
    verses: Vec<VerseRef>,
    note: Option<String>,
    state: State<'_, AppState>,
) -> Result<SpaceItemDetail, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    add_space_item(
        &scripture,
        &workspace,
        &space_id,
        &verses,
        note.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_add_lexical_item(
    space_id: String,
    strong: String,
    lemma: Option<String>,
    language: Option<String>,
    label: Option<String>,
    note: Option<String>,
    state: State<'_, AppState>,
) -> Result<SpaceItemDetail, String> {
    let workspace = state.workspace.lock().unwrap();
    add_space_lexical_item(
        &workspace,
        &space_id,
        &strong,
        lemma.as_deref(),
        language.as_deref(),
        label.as_deref(),
        note.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_update_item_note(
    item_id: String,
    note: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    update_space_item_note(&conn, &item_id, note.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_remove_item(
    item_id: String,
    state: State<'_, AppState>,
) -> Result<SpaceItemDetail, String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    remove_space_item(&scripture, &workspace, &item_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_restore_item(
    item: SpaceItemDetail,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let scripture = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    restore_space_item(&scripture, &workspace, &item).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tags_list(state: State<'_, AppState>) -> Result<Vec<TagInfo>, String> {
    let conn = state.workspace.lock().unwrap();
    list_tags(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_set_tags(
    space_id: String,
    tags: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    set_space_tags(&conn, &space_id, &tags).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn item_set_tags(
    item_id: String,
    tags: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    set_item_tags(&conn, &item_id, &tags).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn spaces_get_tags(space_id: String, state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let conn = state.workspace.lock().unwrap();
    space_tags(&conn, &space_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn settings_get(key: String, state: State<'_, AppState>) -> Result<Option<String>, String> {
    let conn = state.workspace.lock().unwrap();
    get_setting(&conn, &key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn settings_set(
    key: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.workspace.lock().unwrap();
    set_setting(&conn, &key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn edition_has_translation_strong(
    edition_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let conn = state.scripture.lock().unwrap();
    edition_has_annotations(&conn, &edition_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_translation_annotations(
    edition_id: String,
    osis_id: String,
    chapter: u32,
    state: State<'_, AppState>,
) -> Result<Vec<TranslationWordAnnotation>, String> {
    let conn = state.scripture.lock().unwrap();
    list_chapter_annotations(&conn, &edition_id, &osis_id, chapter).map_err(|e| e.to_string())
}

/// Optional local import of word-level Strong markup (JSONL); not bundled in release builds.
#[tauri::command]
pub fn import_translation_annotations_jsonl(
    edition_id: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<u64, String> {
    let conn = state.scripture.lock().unwrap();
    let validation = crate::db::translation_annotations::validate_jsonl_with_corpus(
        &conn,
        std::path::Path::new(&path),
        &edition_id,
    )
    .map_err(|e| e.to_string())?;
    let n = import_jsonl(&conn, &edition_id, std::path::Path::new(&path))
        .map_err(|e| e.to_string())?;
    let workspace = state.workspace.lock().unwrap();
    let prov = serde_json::json!({
        "edition_id": edition_id,
        "path": path,
        "imported_count": n,
        "imported_at": chrono::Utc::now().to_rfc3339(),
    });
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import:{edition_id}"),
        &prov.to_string(),
    )
    .map_err(|e| e.to_string())?;
    let source_records = validation
        .corpus_check
        .as_ref()
        .map(|c| c.source_annotation_records)
        .unwrap_or(validation.annotated_word_count);
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import_meta:{edition_id}"),
        &serde_json::json!({
            "source_annotation_records": source_records,
            "reader_usable_words": n,
            "imported_at": chrono::Utc::now().to_rfc3339(),
        })
        .to_string(),
    )
    .map_err(|e| e.to_string())?;
    Ok(n)
}

#[tauri::command]
pub fn validate_translation_annotations_jsonl(
    edition_id: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<TranslationAnnotationValidation, String> {
    let conn = state.scripture.lock().unwrap();
    crate::db::translation_annotations::validate_jsonl_with_corpus(
        &conn,
        std::path::Path::new(&path),
        &edition_id,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_translation_annotations(
    edition_id: String,
    state: State<'_, AppState>,
) -> Result<u64, String> {
    let conn = state.scripture.lock().unwrap();
    let n = clear_edition(&conn, &edition_id).map_err(|e| e.to_string())?;
    let workspace = state.workspace.lock().unwrap();
    crate::db::workspace::set_setting(
        &workspace,
        &format!("translation_import:{edition_id}"),
        "",
    )
    .ok();
    Ok(n)
}

#[tauri::command]
pub fn translation_annotations_status(
    edition_id: String,
    state: State<'_, AppState>,
) -> Result<crate::models::TranslationAnnotationEditionStatus, String> {
    let conn = state.scripture.lock().unwrap();
    let workspace = state.workspace.lock().unwrap();
    crate::db::translation_annotations::edition_status_with_import_meta(&conn, &workspace, &edition_id)
        .map_err(|e| e.to_string())
}