//! Books — one catalogued PDF, its reading state and how books are sorted.
//! Listing and filtering them is in `query`.

use std::path::PathBuf;

use rusqlite::{OptionalExtension, Row, params};
use serde::Serialize;

use super::{Catalogue, Error, Result, TagRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    pub size: u64,
    pub added_at: i64,
    pub last_opened_at: Option<i64>,
    pub last_page: Option<u32>,
    pub missing: bool,
    pub tags: Vec<TagRef>,
    pub collection_ids: Vec<i64>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SortKey {
    #[default]
    Title,
    DateAdded,
    LastOpened,
    Size,
}

impl SortKey {
    pub(super) fn order_by(self) -> &'static str {
        match self {
            SortKey::Title => "title COLLATE NOCASE ASC",
            SortKey::DateAdded => "added_at DESC, title COLLATE NOCASE ASC",
            SortKey::LastOpened => {
                "last_opened_at IS NULL, last_opened_at DESC, title COLLATE NOCASE ASC"
            }
            SortKey::Size => "size DESC, title COLLATE NOCASE ASC",
        }
    }
}

impl Catalogue {
    pub fn book(&self, id: &str) -> Result<Book> {
        let mut book = self
            .conn
            .query_row(
                &format!("SELECT {BOOK_COLUMNS} FROM books WHERE id = ?1"),
                params![id],
                book_from_row,
            )
            .optional()?
            .ok_or_else(|| Error::BookNotFound(id.to_owned()))?;
        self.attach_labels(std::slice::from_mut(&mut book))?;
        Ok(book)
    }

    /// Deletes a missing book from the catalogue for good, with its tags and
    /// collection links. Books still on disk can't be forgotten; they would
    /// just come back on the next scan.
    pub fn forget_book(&self, id: &str) -> Result<()> {
        let deleted = self.conn.execute(
            "DELETE FROM books WHERE id = ?1 AND missing = 1",
            params![id],
        )?;
        if deleted == 0 {
            return Err(Error::BookNotFound(id.to_owned()));
        }
        self.conn.execute(
            "DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM book_tags)",
            [],
        )?;
        Ok(())
    }

    pub fn mark_opened(&self, id: &str, now: i64) -> Result<()> {
        self.update_book(id, "last_opened_at = ?2", now)
    }

    pub fn set_last_page(&self, id: &str, page: u32) -> Result<()> {
        self.update_book(id, "last_page = ?2", page)
    }

    fn update_book(&self, id: &str, set: &str, value: impl rusqlite::ToSql) -> Result<()> {
        let changed = self.conn.execute(
            &format!("UPDATE books SET {set} WHERE id = ?1"),
            params![id, value],
        )?;
        if changed == 0 {
            return Err(Error::BookNotFound(id.to_owned()));
        }
        Ok(())
    }

    /// The on-disk path of a book that is currently present.
    pub fn book_path(&self, id: &str) -> Result<PathBuf> {
        self.conn
            .query_row(
                "SELECT path FROM books WHERE id = ?1 AND missing = 0",
                params![id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .map(PathBuf::from)
            .ok_or_else(|| Error::BookNotFound(id.to_owned()))
    }
}

pub(super) const BOOK_COLUMNS: &str =
    "id, path, title, size, added_at, last_opened_at, last_page, missing";

pub(super) fn book_from_row(row: &Row) -> rusqlite::Result<Book> {
    Ok(Book {
        id: row.get(0)?,
        path: PathBuf::from(row.get::<_, String>(1)?),
        title: row.get(2)?,
        size: row.get::<_, i64>(3)? as u64,
        added_at: row.get(4)?,
        last_opened_at: row.get(5)?,
        last_page: row.get(6)?,
        missing: row.get(7)?,
        tags: Vec::new(),
        collection_ids: Vec::new(),
    })
}

#[cfg(test)]
mod tests;
