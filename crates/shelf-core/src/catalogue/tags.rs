//! Tags — flat, case-insensitive labels on books. A book can carry any number
//! of tags; a tag that no longer labels any book is removed automatically.

use rusqlite::{ErrorCode, OptionalExtension, params};
use serde::Serialize;

use super::{Catalogue, Error, Result, clean_name};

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
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == ErrorCode::ConstraintViolation =>
            {
                Err(Error::TagNameTaken(name.to_owned()))
            }
            Err(e) => Err(e.into()),
        }
    }

    pub fn delete_tag(&self, id: i64) -> Result<()> {
        if self
            .conn
            .execute("DELETE FROM tags WHERE id = ?1", params![id])?
            == 0
        {
            return Err(Error::TagNotFound(id));
        }
        Ok(())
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
mod tests {
    use super::*;
    use crate::catalogue::BookQuery;
    use std::fs;
    use tempfile::TempDir;

    fn library(titles: &[&str]) -> (TempDir, Catalogue, Vec<String>) {
        let dir = TempDir::new().unwrap();
        for title in titles {
            fs::write(dir.path().join(format!("{title}.pdf")), title).unwrap();
        }
        let mut cat = Catalogue::open_in_memory().unwrap();
        cat.add_root(dir.path(), 0).unwrap();
        cat.rescan(1).unwrap();
        let ids = cat
            .books(&BookQuery::default())
            .unwrap()
            .into_iter()
            .map(|b| b.id)
            .collect();
        (dir, cat, ids)
    }

    #[test]
    fn tagging_creates_the_tag_once_and_counts_books() {
        let (_dir, cat, ids) = library(&["a", "b"]);
        cat.tag_books(&ids, "Horror").unwrap();
        cat.tag_books(&ids[..1], "horror").unwrap();
        let tags = cat.tags().unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "Horror");
        assert_eq!(tags[0].book_count, 2);
    }

    #[test]
    fn names_are_trimmed_and_must_not_be_empty() {
        let (_dir, cat, ids) = library(&["a"]);
        assert_eq!(cat.tag_books(&ids, "  osr  ").unwrap().name, "osr");
        assert!(matches!(cat.tag_books(&ids, "   "), Err(Error::EmptyName)));
    }

    #[test]
    fn tagging_an_unknown_book_fails_without_creating_the_tag() {
        let (_dir, cat, _ids) = library(&["a"]);
        let err = cat.tag_books(&["nope".into()], "x").unwrap_err();
        assert!(matches!(err, Error::BookNotFound(_)));
        assert!(cat.tags().unwrap().is_empty());
    }

    #[test]
    fn removing_the_last_use_of_a_tag_deletes_it() {
        let (_dir, cat, ids) = library(&["a", "b"]);
        let tag = cat.tag_books(&ids, "x").unwrap();
        cat.untag_books(&ids[..1], tag.id).unwrap();
        assert_eq!(cat.tags().unwrap()[0].book_count, 1);
        cat.untag_books(&ids[1..], tag.id).unwrap();
        assert!(cat.tags().unwrap().is_empty());
    }

    #[test]
    fn renaming_to_a_taken_name_is_refused() {
        let (_dir, cat, ids) = library(&["a"]);
        let a = cat.tag_books(&ids, "alpha").unwrap();
        cat.tag_books(&ids, "beta").unwrap();
        assert!(matches!(
            cat.rename_tag(a.id, "BETA"),
            Err(Error::TagNameTaken(_))
        ));
        cat.rename_tag(a.id, "Alpha").unwrap();
        assert_eq!(cat.tags().unwrap()[0].name, "Alpha");
    }

    #[test]
    fn deleting_a_tag_removes_it_from_books() {
        let (_dir, cat, ids) = library(&["a"]);
        let tag = cat.tag_books(&ids, "x").unwrap();
        cat.delete_tag(tag.id).unwrap();
        assert!(cat.book(&ids[0]).unwrap().tags.is_empty());
        assert!(matches!(cat.delete_tag(tag.id), Err(Error::TagNotFound(_))));
    }

    #[test]
    fn counts_ignore_missing_books() {
        let (dir, mut cat, ids) = library(&["a", "b"]);
        cat.tag_books(&ids, "x").unwrap();
        fs::remove_file(dir.path().join("a.pdf")).unwrap();
        cat.rescan(2).unwrap();
        assert_eq!(cat.tags().unwrap()[0].book_count, 1);
    }
}
