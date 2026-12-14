mod commands;
pub mod corpus;
pub mod db;
pub mod error;
pub mod import;
pub mod models;
pub mod reference;
pub mod search;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = AppState::initialize(app)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_init_status,
            commands::get_editions,
            commands::get_books,
            commands::read_chapter,
            commands::search_verses,
            commands::search_verses_page,
            commands::search_suggest,
            commands::get_verse_labels,
            commands::lexicon_entry_lookup,
            commands::lexicon_entries_search,
            commands::lexicon_entry_occurrences,
            commands::read_ol_chapter,
            // read_ol_chapter accepts optional translation_edition_id for versification-aware loads
            commands::search_strong_occurrences,
            commands::morphology_expansion_lookup,
            commands::get_book_chapters,
            commands::navigate_chapter,
            commands::get_library_diagnostics,
            commands::spaces_list,
            commands::spaces_create,
            commands::spaces_update,
            commands::spaces_delete,
            commands::spaces_items,
            commands::spaces_add_item,
            commands::spaces_add_lexical_item,
            commands::spaces_update_item_note,
            commands::spaces_remove_item,
            commands::spaces_restore_item,
            commands::tags_list,
            commands::spaces_set_tags,
            commands::item_set_tags,
            commands::spaces_get_tags,
            commands::settings_get,
            commands::settings_set,
            commands::edition_has_translation_strong,
            commands::read_translation_annotations,
            commands::import_translation_annotations_jsonl,
            commands::validate_translation_annotations_jsonl,
            commands::remove_translation_annotations,
            commands::translation_annotations_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}