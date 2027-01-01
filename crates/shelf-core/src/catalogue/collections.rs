//! Collections — nested, user-arranged groups of books. A book can sit in any
//! number of collections. Deleting a collection never deletes books, and its
//! subcollections move up to take its place rather than being lost.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use super::{Catalogue, Error, Result, clean_name};

/// A collection as shown in the sidebar, with how many present books sit
/// directly in it (not counting subcollections).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub book_count: u32,
}

impl Catalogue {
    /// Every collection as a flat list ordered by name; `parent_id` gives the
    /// nesting.
    pub fn collections(&self) -> Result<Vec<Collection>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.parent_id, c.name, COUNT(b.id) FROM collections c
             LEFT JOIN book_collections bc ON bc.collection_id = c.id
             LEFT JOIN books b ON b.id = bc.book_id AND b.missing = 0
             GROUP BY c.id
             ORDER BY c.name COLLATE NOCASE",
        )?;
        let collections = stmt
            .query_map([], |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    parent_id: row.get(1)?,
                    name: row.get(2)?,
                    book_count: row.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(collections)
    }

    pub fn create_collection(&self, name: &str, parent: Option<i64>) -> Result<Collection> {
        let name = clean_name(name)?;
        if let Some(parent) = parent {
            self.ensure_collection_exists(parent)?;
        }
        self.conn.execute(
            "INSERT INTO collections (parent_id, name) VALUES (?1, ?2)",
            params![parent, name],
        )?;
        Ok(Collection {
            id: self.conn.last_insert_rowid(),
            parent_id: parent,
            name: name.to_owned(),
            book_count: 0,
        })
    }

    pub fn rename_collection(&self, id: i64, name: &str) -> Result<()> {
        let name = clean_name(name)?;
        let changed = self.conn.execute(
            "UPDATE collections SET name = ?2 WHERE id = ?1",
            params![id, name],
        )?;
        if changed == 0 {
            return Err(Error::CollectionNotFound(id));
        }
        Ok(())
    }

    /// Moves a collection under `parent`, or to the top level with `None`.
    /// Refuses to move a collection into itself or one of its descendants.
    pub fn move_collection(&self, id: i64, parent: Option<i64>) -> Result<()> {
        self.ensure_collection_exists(id)?;
        if let Some(parent) = parent {
            self.ensure_collection_exists(parent)?;
            let would_cycle: bool = self.conn.query_row(
                "WITH RECURSIVE ancestors(id) AS (
                     SELECT ?1
                     UNION
                     SELECT c.parent_id FROM collections c
                     JOIN ancestors a ON c.id = a.id
                     WHERE c.parent_id IS NOT NULL
                 )
                 SELECT EXISTS (SELECT 1 FROM ancestors WHERE id = ?2)",
                params![parent, id],
                |row| row.get(0),
            )?;
            if would_cycle {
                return Err(Error::CollectionCycle);
            }
        }
        self.conn.execute(
            "UPDATE collections SET parent_id = ?2 WHERE id = ?1",
            params![id, parent],
        )?;
        Ok(())
    }

    /// Deletes a collection. Its books stay in the catalogue, and its
    /// subcollections move up to its parent.
    pub fn delete_collection(&mut self, id: i64) -> Result<()> {
        let tx = self.conn.transaction()?;
        let parent: Option<Option<i64>> = tx
            .query_row(
                "SELECT parent_id FROM collections WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(parent) = parent else {
            return Err(Error::CollectionNotFound(id));
        };
        tx.execute(
            "UPDATE collections SET parent_id = ?2 WHERE parent_id = ?1",
            params![id, parent],
        )?;
        tx.execute("DELETE FROM collections WHERE id = ?1", params![id])?;
        tx.commit()?;
        Ok(())
    }

    pub fn add_to_collection(&self, book_ids: &[String], collection: i64) -> Result<()> {
        self.ensure_collection_exists(collection)?;
        self.ensure_books_exist(book_ids)?;
        let mut insert = self.conn.prepare(
            "INSERT OR IGNORE INTO book_collections (book_id, collection_id) VALUES (?1, ?2)",
        )?;
        for id in book_ids {
            insert.execute(params![id, collection])?;
        }
        Ok(())
    }

    pub fn remove_from_collection(&self, book_ids: &[String], collection: i64) -> Result<()> {
        let mut delete = self
            .conn
            .prepare("DELETE FROM book_collections WHERE book_id = ?1 AND collection_id = ?2")?;
        for id in book_ids {
            delete.execute(params![id, collection])?;
        }
        Ok(())
    }

    fn ensure_collection_exists(&self, id: i64) -> Result<()> {
        self.conn
            .query_row(
                "SELECT 1 FROM collections WHERE id = ?1",
                params![id],
                |_| Ok(()),
            )
            .optional()?
            .ok_or(Error::CollectionNotFound(id))
    }
}

#[cfg(test)]
mod tests;
