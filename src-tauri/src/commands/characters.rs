//! Character and encounter commands.

use shelf_core::{Character, CharacterDetails, Encounter};
use tauri::State;

use super::{AppState, CommandResult, catalogue};

#[tauri::command]
pub fn list_characters(state: State<AppState>, campaign_id: i64) -> CommandResult<Vec<Character>> {
    Ok(catalogue(&state)?.characters(campaign_id)?)
}

#[tauri::command]
pub fn create_character(
    state: State<AppState>,
    campaign_id: i64,
    details: CharacterDetails,
) -> CommandResult<i64> {
    Ok(catalogue(&state)?.create_character(campaign_id, &details)?)
}

/// Called on every keystroke; see `update_note`.
#[tauri::command(async)]
pub fn update_character(
    state: State<AppState>,
    id: i64,
    details: CharacterDetails,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.update_character(id, &details)?)
}

#[tauri::command]
pub fn delete_character(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_character(id)?)
}

#[tauri::command]
pub fn get_encounter(state: State<AppState>, campaign_id: i64) -> CommandResult<Encounter> {
    Ok(catalogue(&state)?.encounter(campaign_id)?)
}

#[tauri::command]
pub fn save_encounter(
    state: State<AppState>,
    campaign_id: i64,
    encounter: Encounter,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.save_encounter(campaign_id, &encounter)?)
}
