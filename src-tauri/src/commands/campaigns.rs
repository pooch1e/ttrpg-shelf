//! Campaign and session commands.

use shelf_core::{Campaign, Session, SessionDetails};
use tauri::State;

use super::{AppState, CommandResult, catalogue};

#[tauri::command]
pub fn list_campaigns(state: State<AppState>) -> CommandResult<Vec<Campaign>> {
    Ok(catalogue(&state)?.campaigns()?)
}

#[tauri::command]
pub fn create_campaign(state: State<AppState>, name: String) -> CommandResult<i64> {
    Ok(catalogue(&state)?.create_campaign(&name)?)
}

#[tauri::command]
pub fn rename_campaign(state: State<AppState>, id: i64, name: String) -> CommandResult<()> {
    Ok(catalogue(&state)?.rename_campaign(id, &name)?)
}

#[tauri::command]
pub fn delete_campaign(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_campaign(id)?)
}

#[tauri::command]
pub fn list_sessions(state: State<AppState>, campaign_id: i64) -> CommandResult<Vec<Session>> {
    Ok(catalogue(&state)?.sessions(campaign_id)?)
}

#[tauri::command]
pub fn create_session(
    state: State<AppState>,
    campaign_id: i64,
    details: SessionDetails,
) -> CommandResult<i64> {
    Ok(catalogue(&state)?.create_session(campaign_id, &details)?)
}

#[tauri::command]
pub fn update_session(
    state: State<AppState>,
    id: i64,
    details: SessionDetails,
) -> CommandResult<()> {
    Ok(catalogue(&state)?.update_session(id, &details)?)
}

#[tauri::command]
pub fn delete_session(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.delete_session(id)?)
}
