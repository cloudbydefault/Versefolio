pub mod annotation_operation;
pub mod build_provenance;
mod commands;
mod bundled_resources;
pub mod corpus;
pub mod demo_paths;
pub mod demo_seed;
mod dev_lifecycle;
pub mod diagnostics_cache;
pub mod db;
pub mod error;
pub mod import;
pub mod models;
pub mod reference;
pub mod reference_data;
pub mod search;
mod state;

use annotation_operation::AnnotationOperationHub;
use state::AppState;
use std::sync::Arc;
use tauri::{Manager, RunEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let state = AppState::initialize(app)?;
            app.manage(state);
            app.manage(Arc::new(AnnotationOperationHub::new()));
            dev_lifecycle::log_lifecycle_msg(app.handle(), "setup_ok");
            Ok(())
        })
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                eprintln!("[versefolio] window close requested");
            }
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
            commands::spaces_add_reference_item,
            commands::spaces_update_item_note,
            commands::spaces_remove_item,
            commands::spaces_restore_item,
            commands::tags_list,
            commands::spaces_set_tags,
            commands::item_set_tags,
            commands::spaces_get_tags,
            commands::workspace_phase_b::spaces_create_child,
            commands::workspace_phase_b::spaces_move,
            commands::workspace_phase_b::spaces_reorder,
            commands::workspace_phase_b::spaces_set_expanded,
            commands::workspace_phase_b::spaces_update_meta,
            commands::workspace_phase_b::spaces_delete_plan,
            commands::workspace_phase_b::spaces_delete_with_strategy,
            commands::workspace_phase_b::spaces_breadcrumb,
            commands::workspace_phase_b::spaces_items_reorder,
            commands::workspace_phase_b::spaces_items_move,
            commands::workspace_phase_b::spaces_items_bulk_tags,
            commands::workspace_phase_b::spaces_note_create,
            commands::workspace_phase_b::spaces_note_update,
            commands::workspace_phase_b::spaces_search,
            commands::workspace_phase_b::spaces_passage_extend,
            commands::workspace_phase_b::spaces_passage_set_verses,
            commands::workspace_phase_b::spaces_passage_merge,
            commands::workspace_phase_b::spaces_passage_undo,
            commands::workspace_phase_b::workspace_create_backup,
            commands::workspace_phase_b::workspace_restore_preview,
            commands::workspace_phase_b::workspace_restore,
            commands::workspace_phase_c::highlights_upsert,
            commands::workspace_phase_c::highlights_remove,
            commands::workspace_phase_c::highlights_list,
            commands::workspace_phase_c::highlights_for_chapter_cmd,
            commands::workspace_phase_c::highlights_set_color,
            commands::workspace_phase_c::knowledge_search,
            commands::workspace_phase_c::knowledge_pick_objects,
            commands::workspace_phase_c::knowledge_touch_item,
            commands::workspace_phase_c::knowledge_touch_space,
            commands::workspace_phase_c::knowledge_rebuild_index,
            commands::workspace_phase_c::related_studies_verse,
            commands::workspace_phase_c::related_studies_strong,
            commands::workspace_phase_c::backlinks_for_note_cmd,
            commands::workspace_phase_c::workspace_export_preview_cmd,
            commands::workspace_phase_c::workspace_export_run,
            commands::reference_cmds::reference_cross_references,
            commands::reference_cmds::reference_cross_references_incoming,
            commands::reference_cmds::reference_entities_at_verse,
            commands::reference_cmds::reference_explorer_search,
            commands::reference_cmds::reference_diagnostics,
            commands::reference_cmds::reference_person_detail,
            commands::reference_cmds::reference_place_detail,
            commands::reference_cmds::reference_event_detail,
            commands::reference_cmds::reference_places_map_points,
            commands::reference_cmds::reference_places_map_search,
            commands::reference_cmds::reference_entity_browse,
            commands::reference_cmds::reference_timeline_periods,
            commands::reference_cmds::reference_timeline_period_counts,
            commands::reference_cmds::reference_timeline_events_meta,
            commands::reference_cmds::reference_timeline_events,
            commands::settings_get,
            commands::settings_set,
            commands::edition_has_translation_strong,
            commands::read_translation_annotations,
            commands::translation_annotations_status,
            commands::annotation_ops::annotation_operation_validate,
            commands::annotation_ops::annotation_operation_replace,
            commands::annotation_ops::annotation_operation_remove,
            commands::annotation_ops::annotation_operation_cancel,
            commands::annotation_ops::annotation_operation_status,
            commands::annotation_ops::annotation_operation_last_validation,
            commands::prayer_journal::prayer_cards_list,
            commands::prayer_journal::prayer_card_get,
            commands::prayer_journal::prayer_card_create,
            commands::prayer_journal::prayer_card_update,
            commands::prayer_journal::prayer_card_set_archived,
            commands::prayer_journal::prayer_card_delete,
            commands::prayer_journal::prayer_item_create,
            commands::prayer_journal::prayer_item_update,
            commands::prayer_journal::prayer_item_set_answered,
            commands::prayer_journal::prayer_item_delete,
            commands::prayer_journal::prayer_journal_create,
            commands::prayer_journal::prayer_journal_update,
            commands::prayer_journal::prayer_journal_delete,
            commands::prayer_journal::prayer_card_attach_scripture,
            commands::prayer_journal::prayer_custom_themes_list,
            commands::prayer_journal::prayer_custom_theme_create,
            commands::prayer_journal::prayer_custom_theme_rename,
            commands::prayer_journal::prayer_custom_theme_set_color,
            commands::prayer_journal::prayer_custom_theme_usage,
            commands::prayer_journal::prayer_custom_theme_delete,
            commands::prayer_journal::scripture_parse_citations,
            commands::prayer_journal::scripture_label_verse_refs,
            commands::updater_cmds::updater_prepare_workspace_backup,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            match event {
                RunEvent::Exit => {
                    dev_lifecycle::log_lifecycle_msg(&app_handle, "exit");
                    eprintln!("[versefolio] RunEvent::Exit");
                }
                RunEvent::ExitRequested { code, .. } => {
                    dev_lifecycle::log_lifecycle_msg(
                        &app_handle,
                        &format!("exit_requested code={code:?}"),
                    );
                    eprintln!("[versefolio] RunEvent::ExitRequested code={code:?}");
                }
                _ => {}
            }
        });
}