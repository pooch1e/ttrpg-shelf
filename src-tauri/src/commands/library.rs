//! Library commands — roots, rescanning and the list of books.

use std::path::PathBuf;

use shelf_core::{Book, BookQuery, Root, ScanReport};
use tauri::{AppHandle, Manager, State};

use super::{AppState, CommandError, CommandResult, catalogue, now};

#[tauri::command]
pub fn list_roots(state: State<AppState>) -> CommandResult<Vec<Root>> {
    Ok(catalogue(&state)?.roots()?)
}

#[tauri::command]
pub fn add_root(state: State<AppState>, path: PathBuf) -> CommandResult<Root> {
    Ok(catalogue(&state)?.add_root(&path, now())?)
}

#[tauri::command]
pub fn remove_root(state: State<AppState>, id: i64) -> CommandResult<()> {
    Ok(catalogue(&state)?.remove_root(id)?)
}

#[tauri::command]
pub async fn rescan(app: AppHandle) -> CommandResult<ScanReport> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let mut scanner = state
            .scanner
            .lock()
            .map_err(|_| CommandError("scanner lock poisoned".into()))?;
        Ok(scanner.rescan(now())?)
    })
    .await?
}

#[tauri::command]
pub fn list_books(state: State<AppState>, query: BookQuery) -> CommandResult<Vec<Book>> {
    Ok(catalogue(&state)?.books(&query)?)
}

#[tauri::command]
pub fn forget_book(state: State<AppState>, id: String) -> CommandResult<()> {
    Ok(catalogue(&state)?.forget_book(&id)?)
}
