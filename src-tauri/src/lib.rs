mod commands;
mod corpus;
mod db;
mod error;
mod models;
mod reference;
mod search;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
            commands::spaces_list,
            commands::spaces_create,
            commands::spaces_update,
            commands::spaces_delete,
            commands::spaces_items,
            commands::spaces_add_item,
            commands::spaces_update_item_note,
            commands::spaces_remove_item,
            commands::spaces_restore_item,
            commands::tags_list,
            commands::spaces_set_tags,
            commands::item_set_tags,
            commands::spaces_get_tags,
            commands::settings_get,
            commands::settings_set,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}