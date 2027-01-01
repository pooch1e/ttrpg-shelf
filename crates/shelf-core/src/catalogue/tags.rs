//! Tags — flat, case-insensitive labels on books. A book can carry any number
//! of tags; a tag that no longer labels any book is removed automatically.

use rusqlite::{ErrorCode, OptionalExtension, params};
use serde::Serialize;

use super::{Catalogue, Error, Result, clean_name, ensure_row_changed};

/// A tag as shown in the tag list, with how many present books carry it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub book_count: u32,
}

/// A tag attached to a book.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagRef {
    pub id: i64,
    pub name: String,
}

impl Catalogue {
    pub fn tags(&self) -> Result<Vec<Tag>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.name, COUNT(b.id) FROM tags t
             LEFT JOIN book_tags bt ON bt.tag_id = t.id
             LEFT JOIN books b ON b.id = bt.book_id AND b.missing = 0
             GROUP BY t.id
             ORDER BY t.name COLLATE NOCASE",
        )?;
        let tags = stmt
            .query_map([], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    book_count: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(tags)
    }

    /// Adds the tag called `name` to each book, creating the tag if it doesn't
    /// exist yet. Names match case-insensitively, so "Horror" reuses "horror".
    pub fn tag_books(&self, book_ids: &[String], name: &str) -> Result<TagRef> {
        let name = clean_name(name)?;
        self.ensure_books_exist(book_ids)?;
        self.conn.execute(
            "INSERT INTO tags (name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
            params![name],
        )?;
        let tag = self.conn.query_row(
            "SELECT id, name FROM tags WHERE name = ?1",
            params![name],
            |row| {
                Ok(TagRef {
                    id: row.get(0)?,
                    name: row.get(1)?,
                })
            },
        )?;
        let mut insert = self
            .conn
            .prepare("INSERT OR IGNORE INTO book_tags (book_id, tag_id) VALUES (?1, ?2)")?;
        for id in book_ids {
            insert.execute(params![id, tag.id])?;
        }
        Ok(tag)
    }

    pub fn untag_books(&self, book_ids: &[String], tag_id: i64) -> Result<()> {
        let mut delete = self
            .conn
            .prepare("DELETE FROM book_tags WHERE book_id = ?1 AND tag_id = ?2")?;
        for id in book_ids {
            delete.execute(params![id, tag_id])?;
        }
        self.conn.execute(
            "DELETE FROM tags WHERE id = ?1
               AND NOT EXISTS (SELECT 1 FROM book_tags WHERE tag_id = ?1)",
            params![tag_id],
        )?;
        Ok(())
    }

    pub fn rename_tag(&self, id: i64, name: &str) -> Result<()> {
        let name = clean_name(name)?;
        let result = self
            .conn
            .execute("UPDATE tags SET name = ?2 WHERE id = ?1", params![id, name]);
        match result {
            Ok(0) => Err(Error::TagNotFound(id)),
            Ok(_) => Ok(()),
            Err(rusqlite::Error::SqliteFailure(error, _))
                if error.code == ErrorCode::ConstraintViolation =>
            {
                Err(Error::TagNameTaken(name.to_owned()))
            }
            Err(error) => Err(error.into()),
        }
    }

    pub fn delete_tag(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM tags WHERE id = ?1", params![id])?;
        ensure_row_changed(deleted, Error::TagNotFound(id))
    }

    pub(super) fn ensure_books_exist(&self, book_ids: &[String]) -> Result<()> {
        let mut stmt = self.conn.prepare("SELECT 1 FROM books WHERE id = ?1")?;
        for id in book_ids {
            if stmt
                .query_row(params![id], |_| Ok(()))
                .optional()?
                .is_none()
            {
                return Err(Error::BookNotFound(id.clone()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
