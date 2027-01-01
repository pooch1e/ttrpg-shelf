//! Tag commands.

use shelf_core::{Tag, TagRef};
use tauri::State;

use super::{AppState, CommandResult, catalogue};

#[tauri::command]
pub fn list_tags(state: State<AppState>) -> CommandResult<Vec<Tag>> {
    Ok(catalogue(&state)?.tags()?)
}

#[tauri::command]
pub fn tag_books(
    state: State<AppState>,
    book_ids: Vec<String>,
    name: String,
) -> CommandResult<TagRef> {
    Ok(catalogue(&state)?.tag_books(&book_ids, &name)?)
}

#[tauri::command]
pub fn untag_books(
    state: State<AppState>,
    book_ids: Vec<String>,
    tag_id: i64,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.untag_books(&book_ids, tag_id)?)
}

#[tauri::command]
pub fn rename_tag(state: State<AppState>, id: i64, name: String) -> CommandResult<()> {
    Ok(catalogue(&state)?.rename_tag(id, &name)?)
}

#[tauri::command]
pub fn delete_tag(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_tag(id)?)
}
