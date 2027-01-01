//! Reading commands — opening a book, remembering the page, and serving byte
//! ranges of the file to pdf.js.

use shelf_core::{Book, storage};
use tauri::{AppHandle, Manager, State, ipc::Response};

use super::{AppState, CommandError, CommandResult, catalogue, now};

/// The reader splits larger spans into reads of this size (see `src/lib/pdf.ts`),
/// so this only guards against a runaway request pulling a whole book into memory.
const MAX_RANGE_BYTES: u32 = 16 * 1024 * 1024;

/// Stamps the book as opened now and returns it, including its last page.
#[tauri::command]
pub fn open_book(state: State<AppState>, id: String) -> CommandResult<Book> {
    let catalogue = catalogue(&state)?;
    catalogue.mark_opened(&id, now())?;
    Ok(catalogue.book(&id)?)
}

#[tauri::command]
pub fn set_last_page(state: State<AppState>, id: String, page: u32) -> CommandResult<()> {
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
) -> CommandResult<Response> {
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
