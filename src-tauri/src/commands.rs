//! Tauri commands — the IPC surface the Svelte UI calls with `invoke()`:
//! managing library roots, rescanning, listing books, saving reading
//! progress, and serving byte ranges of a book to pdf.js.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use shelf_core::{Book, Catalogue, Root, ScanReport, SortKey, storage};
use tauri::{AppHandle, Manager, State, ipc::Response};

/// Two connections to the same database. Rescans run on their own so a long
/// scan (hashing new files on a synced drive) never blocks listing books or
/// saving the reader's page.
pub struct AppState {
    pub catalogue: Mutex<Catalogue>,
    pub scanner: Mutex<Catalogue>,
}

/// The reader splits larger spans into reads of this size (see `src/lib/pdf.ts`),
/// so this only guards against a runaway request pulling a whole book into memory.
const MAX_RANGE_BYTES: u32 = 16 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct CommandError(String);

impl<E: std::fmt::Display> From<E> for CommandError {
    fn from(err: E) -> Self {
        CommandError(err.to_string())
    }
}

type CmdResult<T> = Result<T, CommandError>;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn catalogue<'a>(state: &'a State<AppState>) -> CmdResult<std::sync::MutexGuard<'a, Catalogue>> {
    state
        .catalogue
        .lock()
        .map_err(|_| CommandError("catalogue lock poisoned".into()))
}

#[tauri::command]
pub fn list_roots(state: State<AppState>) -> CmdResult<Vec<Root>> {
    Ok(catalogue(&state)?.roots()?)
}

#[tauri::command]
pub fn add_root(state: State<AppState>, path: PathBuf) -> CmdResult<Root> {
    Ok(catalogue(&state)?.add_root(&path, now())?)
}

#[tauri::command]
pub fn remove_root(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.remove_root(id)?)
}

#[tauri::command]
pub async fn rescan(app: AppHandle) -> CmdResult<ScanReport> {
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
pub fn list_books(state: State<AppState>, sort: SortKey) -> CmdResult<Vec<Book>> {
    Ok(catalogue(&state)?.books(sort)?)
}

/// Stamps the book as opened now and returns it, including its last page.
#[tauri::command]
pub fn open_book(state: State<AppState>, id: String) -> CmdResult<Book> {
    let cat = catalogue(&state)?;
    cat.mark_opened(&id, now())?;
    Ok(cat.book(&id)?)
}

#[tauri::command]
pub fn set_last_page(state: State<AppState>, id: String, page: u32) -> CmdResult<()> {
    Ok(catalogue(&state)?.set_last_page(&id, page)?)
}

/// Returns `length` bytes of the book from `offset` as a raw binary response,
/// so pdf.js can stream a large file without it ever crossing IPC whole.
#[tauri::command]
pub async fn read_book_range(
    app: AppHandle,
    id: String,
    offset: u64,
    length: u32,
) -> CmdResult<Response> {
    if length > MAX_RANGE_BYTES {
        return Err(CommandError(format!(
            "range of {length} bytes exceeds the {MAX_RANGE_BYTES}-byte limit"
        )));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let path = {
            let state = app.state::<AppState>();
            catalogue(&state)?.book_path(&id)?
        };
        let bytes = storage::read_range(&path, offset, length as usize)?;
        Ok(Response::new(bytes))
    })
    .await?
}
