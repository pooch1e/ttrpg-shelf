//! ttrpg-shelf desktop shell — opens the catalogue in the app data folder,
//! registers plugins and IPC commands, and starts the Tauri window.

mod commands;

use std::sync::Mutex;

use commands::AppState;
use shelf_assistant::{Keys, RunningRequests, SystemKeychain};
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
            app.manage(RunningRequests::default());
            app.manage(Keys::new(SystemKeychain {
                service: app.config().identifier.clone(),
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::library::list_roots,
            commands::library::add_root,
            commands::library::remove_root,
            commands::library::rescan,
            commands::library::list_books,
            commands::library::forget_book,
            commands::tags::list_tags,
            commands::tags::tag_books,
            commands::tags::untag_books,
            commands::tags::rename_tag,
            commands::tags::delete_tag,
            commands::collections::list_collections,
            commands::collections::create_collection,
            commands::collections::rename_collection,
            commands::collections::move_collection,
            commands::collections::delete_collection,
            commands::collections::add_to_collection,
            commands::collections::remove_from_collection,
            commands::reading::open_book,
            commands::reading::set_last_page,
            commands::reading::read_book_range,
            commands::campaigns::list_campaigns,
            commands::campaigns::create_campaign,
            commands::campaigns::rename_campaign,
            commands::campaigns::delete_campaign,
            commands::campaigns::list_sessions,
            commands::campaigns::create_session,
            commands::campaigns::update_session,
            commands::campaigns::delete_session,
            commands::notes::list_notes,
            commands::notes::create_note,
            commands::notes::update_note,
            commands::notes::move_note,
            commands::notes::set_note_private,
            commands::notes::delete_note,
            commands::characters::list_characters,
            commands::characters::create_character,
            commands::characters::update_character,
            commands::characters::delete_character,
            commands::characters::get_encounter,
            commands::characters::save_encounter,
            commands::providers::has_provider_key,
            commands::providers::save_provider_key,
            commands::providers::remove_provider_key,
            commands::providers::check_provider_key,
            commands::chat::get_brief,
            commands::chat::set_brief,
            commands::chat::get_chat,
            commands::chat::clear_chat,
            commands::chat::ask_assistant,
            commands::providers::stop_assistant,
            commands::recaps::get_recap,
            commands::recaps::import_transcript,
            commands::recaps::paste_transcript,
            commands::recaps::delete_transcript,
            commands::recaps::write_recap,
            commands::recaps::save_recap_draft,
            commands::recaps::delete_recap_draft,
            commands::recaps::save_recap,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
