//! Collection commands.

use shelf_core::Collection;
use tauri::State;

use super::{AppState, CommandResult, catalogue};

#[tauri::command]
pub fn list_collections(state: State<AppState>) -> CommandResult<Vec<Collection>> {
    Ok(catalogue(&state)?.collections()?)
}

#[tauri::command]
pub fn create_collection(
    state: State<AppState>,
    name: String,
    parent_id: Option<i64>,
) -> CommandResult<Collection> {
    Ok(catalogue(&state)?.create_collection(&name, parent_id)?)
}

#[tauri::command]
pub fn rename_collection(state: State<AppState>, id: i64, name: String) -> CommandResult<()> {
    Ok(catalogue(&state)?.rename_collection(id, &name)?)
}

#[tauri::command]
pub fn move_collection(
    state: State<AppState>,
    id: i64,
    parent_id: Option<i64>,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.move_collection(id, parent_id)?)
}

#[tauri::command]
pub fn delete_collection(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_collection(id)?)
}

#[tauri::command]
pub fn add_to_collection(
    state: State<AppState>,
    book_ids: Vec<String>,
    collection_id: i64,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.add_to_collection(&book_ids, collection_id)?)
}

#[tauri::command]
pub fn remove_from_collection(
    state: State<AppState>,
    book_ids: Vec<String>,
    collection_id: i64,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.remove_from_collection(&book_ids, collection_id)?)
}
