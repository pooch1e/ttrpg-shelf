//! Tauri commands — the IPC surface the Svelte UI calls with `invoke()`:
//! managing library roots, rescanning, querying books, tags and collections,
//! saving reading progress, serving byte ranges of a book to pdf.js, and
//! keeping campaigns, sessions, notes, characters and encounters.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use shelf_core::{
    Book, BookQuery, Campaign, Catalogue, Character, CharacterDetails, Collection, Encounter, Note,
    NoteQuery, Root, ScanReport, Session, SessionDetails, Tag, TagRef, storage,
};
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
pub fn list_books(state: State<AppState>, query: BookQuery) -> CmdResult<Vec<Book>> {
    Ok(catalogue(&state)?.books(&query)?)
}

#[tauri::command]
pub fn forget_book(state: State<AppState>, id: String) -> CmdResult<()> {
    Ok(catalogue(&state)?.forget_book(&id)?)
}

#[tauri::command]
pub fn list_tags(state: State<AppState>) -> CmdResult<Vec<Tag>> {
    Ok(catalogue(&state)?.tags()?)
}

#[tauri::command]
pub fn tag_books(state: State<AppState>, book_ids: Vec<String>, name: String) -> CmdResult<TagRef> {
    Ok(catalogue(&state)?.tag_books(&book_ids, &name)?)
}

#[tauri::command]
pub fn untag_books(state: State<AppState>, book_ids: Vec<String>, tag_id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.untag_books(&book_ids, tag_id)?)
}

#[tauri::command]
pub fn rename_tag(state: State<AppState>, id: i64, name: String) -> CmdResult<()> {
    Ok(catalogue(&state)?.rename_tag(id, &name)?)
}

#[tauri::command]
pub fn delete_tag(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.delete_tag(id)?)
}

#[tauri::command]
pub fn list_collections(state: State<AppState>) -> CmdResult<Vec<Collection>> {
    Ok(catalogue(&state)?.collections()?)
}

#[tauri::command]
pub fn create_collection(
    state: State<AppState>,
    name: String,
    parent_id: Option<i64>,
) -> CmdResult<Collection> {
    Ok(catalogue(&state)?.create_collection(&name, parent_id)?)
}

#[tauri::command]
pub fn rename_collection(state: State<AppState>, id: i64, name: String) -> CmdResult<()> {
    Ok(catalogue(&state)?.rename_collection(id, &name)?)
}

#[tauri::command]
pub fn move_collection(state: State<AppState>, id: i64, parent_id: Option<i64>) -> CmdResult<()> {
    Ok(catalogue(&state)?.move_collection(id, parent_id)?)
}

#[tauri::command]
pub fn delete_collection(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.delete_collection(id)?)
}

#[tauri::command]
pub fn add_to_collection(
    state: State<AppState>,
    book_ids: Vec<String>,
    collection_id: i64,
) -> CmdResult<()> {
    Ok(catalogue(&state)?.add_to_collection(&book_ids, collection_id)?)
}

#[tauri::command]
pub fn remove_from_collection(
    state: State<AppState>,
    book_ids: Vec<String>,
    collection_id: i64,
) -> CmdResult<()> {
    Ok(catalogue(&state)?.remove_from_collection(&book_ids, collection_id)?)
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

#[tauri::command]
pub fn list_campaigns(state: State<AppState>) -> CmdResult<Vec<Campaign>> {
    Ok(catalogue(&state)?.campaigns()?)
}

#[tauri::command]
pub fn create_campaign(state: State<AppState>, name: String) -> CmdResult<i64> {
    Ok(catalogue(&state)?.create_campaign(&name)?)
}

#[tauri::command]
pub fn rename_campaign(state: State<AppState>, id: i64, name: String) -> CmdResult<()> {
    Ok(catalogue(&state)?.rename_campaign(id, &name)?)
}

#[tauri::command]
pub fn delete_campaign(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.delete_campaign(id)?)
}

#[tauri::command]
pub fn list_sessions(state: State<AppState>, campaign_id: i64) -> CmdResult<Vec<Session>> {
    Ok(catalogue(&state)?.sessions(campaign_id)?)
}

#[tauri::command]
pub fn create_session(
    state: State<AppState>,
    campaign_id: i64,
    details: SessionDetails,
) -> CmdResult<i64> {
    Ok(catalogue(&state)?.create_session(campaign_id, &details)?)
}

#[tauri::command]
pub fn update_session(state: State<AppState>, id: i64, details: SessionDetails) -> CmdResult<()> {
    Ok(catalogue(&state)?.update_session(id, &details)?)
}

#[tauri::command]
pub fn delete_session(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.delete_session(id)?)
}

#[tauri::command]
pub fn list_notes(state: State<AppState>, query: NoteQuery) -> CmdResult<Vec<Note>> {
    Ok(catalogue(&state)?.notes(&query)?)
}

#[tauri::command]
pub fn create_note(
    state: State<AppState>,
    campaign_id: i64,
    session_id: Option<i64>,
    character_id: Option<i64>,
) -> CmdResult<Note> {
    Ok(catalogue(&state)?.create_note(campaign_id, session_id, character_id, now())?)
}

/// Called on every keystroke, so it runs off the main thread: a rescan holding
/// the database mustn't make typing stutter.
#[tauri::command(async)]
pub fn update_note(state: State<AppState>, id: i64, title: String, body: String) -> CmdResult<()> {
    Ok(catalogue(&state)?.update_note(id, &title, &body, now())?)
}

#[tauri::command]
pub fn move_note(
    state: State<AppState>,
    id: i64,
    session_id: Option<i64>,
    character_id: Option<i64>,
) -> CmdResult<()> {
    Ok(catalogue(&state)?.move_note(id, session_id, character_id)?)
}

#[tauri::command]
pub fn delete_note(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.delete_note(id)?)
}

#[tauri::command]
pub fn list_characters(state: State<AppState>, campaign_id: i64) -> CmdResult<Vec<Character>> {
    Ok(catalogue(&state)?.characters(campaign_id)?)
}

#[tauri::command]
pub fn create_character(
    state: State<AppState>,
    campaign_id: i64,
    details: CharacterDetails,
) -> CmdResult<i64> {
    Ok(catalogue(&state)?.create_character(campaign_id, &details)?)
}

/// Called on every keystroke; see `update_note`.
#[tauri::command(async)]
pub fn update_character(
    state: State<AppState>,
    id: i64,
    details: CharacterDetails,
) -> CmdResult<()> {
    Ok(catalogue(&state)?.update_character(id, &details)?)
}

#[tauri::command]
pub fn delete_character(state: State<AppState>, id: i64) -> CmdResult<()> {
    Ok(catalogue(&state)?.delete_character(id)?)
}

#[tauri::command]
pub fn get_encounter(state: State<AppState>, campaign_id: i64) -> CmdResult<Encounter> {
    Ok(catalogue(&state)?.encounter(campaign_id)?)
}

#[tauri::command]
pub fn save_encounter(
    state: State<AppState>,
    campaign_id: i64,
    encounter: Encounter,
) -> CmdResult<()> {
    Ok(catalogue(&state)?.save_encounter(campaign_id, &encounter)?)
}
