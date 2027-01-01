//! Tauri commands — the IPC surface the Svelte UI calls with `invoke()`. Each
//! submodule holds the commands for one kind of thing; this file holds what they
//! share: the open database, and errors as plain text.

pub mod campaigns;
pub mod characters;
pub mod chat;
pub mod collections;
pub mod library;
pub mod notes;
pub mod providers;
pub mod reading;
pub mod recaps;
pub mod tags;

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use shelf_assistant::Problem;
use shelf_core::Catalogue;
use tauri::State;

/// Two connections to the same database. Rescans run on their own so a long
/// scan (hashing new files on a synced drive) never blocks listing books or
/// saving the reader's page.
pub struct AppState {
    pub catalogue: Mutex<Catalogue>,
    pub scanner: Mutex<Catalogue>,
}

#[derive(Debug, Serialize)]
pub struct CommandError(String);

impl<E: std::fmt::Display> From<E> for CommandError {
    fn from(error: E) -> Self {
        CommandError(error.to_string())
    }
}

/// Lets a command that asks the assistant fail in the database too.
impl From<CommandError> for Problem {
    fn from(error: CommandError) -> Self {
        Problem::Shelf(error.0)
    }
}

pub type CommandResult<T> = Result<T, CommandError>;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

fn catalogue<'a>(
    state: &'a State<AppState>,
) -> CommandResult<std::sync::MutexGuard<'a, Catalogue>> {
    state
        .catalogue
        .lock()
        .map_err(|_| CommandError("catalogue lock poisoned".into()))
}
