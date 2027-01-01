//! Note commands.

use shelf_core::{Note, NoteQuery};
use tauri::State;

use super::{AppState, CommandResult, catalogue, now};

#[tauri::command]
pub fn list_notes(state: State<AppState>, query: NoteQuery) -> CommandResult<Vec<Note>> {
    Ok(catalogue(&state)?.notes(&query)?)
}

#[tauri::command]
pub fn create_note(
    state: State<AppState>,
    campaign_id: i64,
    session_id: Option<i64>,
    character_id: Option<i64>,
) -> CommandResult<Note> {
    Ok(catalogue(&state)?.create_note(campaign_id, session_id, character_id, now())?)
}

/// Called on every keystroke, so it runs off the main thread: a rescan holding
/// the database mustn't make typing stutter.
#[tauri::command(async)]
pub fn update_note(
    state: State<AppState>,
    id: i64,
    title: String,
    body: String,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.update_note(id, &title, &body, now())?)
}

#[tauri::command]
pub fn move_note(
    state: State<AppState>,
    id: i64,
    session_id: Option<i64>,
    character_id: Option<i64>,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.move_note(id, session_id, character_id)?)
}

#[tauri::command]
pub fn set_note_private(state: State<AppState>, id: i64, is_private: bool) -> CommandResult<()> {
    Ok(catalogue(&state)?.set_note_private(id, is_private)?)
}

#[tauri::command]
pub fn delete_note(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_note(id)?)
}
