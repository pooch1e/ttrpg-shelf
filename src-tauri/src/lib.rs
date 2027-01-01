//! ttrpg-shelf desktop shell — opens the catalogue in the app data folder,
//! registers plugins and IPC commands, and starts the Tauri window.

mod commands;

use std::sync::Mutex;

use commands::AppState;
use shelf_core::Catalogue;
use tauri::Manager;

const DB_FILE: &str = "shelf.db";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let db = data_dir.join(DB_FILE);
            app.manage(AppState {
                catalogue: Mutex::new(Catalogue::open(&db)?),
                scanner: Mutex::new(Catalogue::open(&db)?),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_roots,
            commands::add_root,
            commands::remove_root,
            commands::rescan,
            commands::list_books,
            commands::forget_book,
            commands::list_tags,
            commands::tag_books,
            commands::untag_books,
            commands::rename_tag,
            commands::delete_tag,
            commands::list_collections,
            commands::create_collection,
            commands::rename_collection,
            commands::move_collection,
            commands::delete_collection,
            commands::add_to_collection,
            commands::remove_from_collection,
            commands::open_book,
            commands::set_last_page,
            commands::read_book_range,
            commands::list_campaigns,
            commands::create_campaign,
            commands::rename_campaign,
            commands::delete_campaign,
            commands::list_sessions,
            commands::create_session,
            commands::update_session,
            commands::delete_session,
            commands::list_notes,
            commands::create_note,
            commands::update_note,
            commands::move_note,
            commands::delete_note,
            commands::list_characters,
            commands::create_character,
            commands::update_character,
            commands::delete_character,
            commands::get_encounter,
            commands::save_encounter,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
