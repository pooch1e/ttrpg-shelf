//! Catalogue — the SQLite store of everything Shelf knows: library roots and
//! their books, tags, collections, campaigns, notes, characters, encounters
//! and what the assistant writes.
//! This file opens it; each submodule adds the methods for one kind of thing.

mod books;
mod campaigns;
mod characters;
mod chats;
mod checks;
mod collections;
mod encounters;
mod error;
mod folder_tree;
mod json;
mod labels;
mod migrations;
mod note_links;
mod notes;
mod query;
mod recaps;
mod rescan;
mod roots;
mod sessions;
mod tags;
#[cfg(test)]
mod test_library;
#[cfg(test)]
mod test_records;
mod transcripts;

pub use books::{Book, SortKey};
pub use campaigns::Campaign;
pub use characters::{Character, CharacterDetails, Section, Stat};
pub use collections::Collection;
pub use encounters::{Combatant, Encounter};
pub use error::{Error, Result};
pub use notes::{Note, NoteQuery, RecapAudience};
pub use query::{BookQuery, TagMode};
pub use recaps::RecapDraft;
pub use rescan::ScanReport;
pub use roots::Root;
pub use sessions::{Session, SessionDetails};
pub use tags::{Tag, TagRef};
pub use transcripts::TranscriptSummary;

use std::path::Path;

use rusqlite::Connection;
use rusqlite_migration::Migrations;

use books::{BOOK_COLUMNS, book_from_row};
use checks::{clean_name, ensure_row_changed};
use json::json_column;
use migrations::MIGRATIONS;

pub struct Catalogue {
    conn: Connection,
}

impl Catalogue {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        Migrations::from_slice(MIGRATIONS).to_latest(&mut conn)?;
        Ok(Self { conn })
    }
}
