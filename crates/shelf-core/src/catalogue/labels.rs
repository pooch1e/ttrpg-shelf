//! Labels — attaches the tags and collections to books read from the database.

use std::collections::HashMap;

use super::{Book, Catalogue, Result, TagRef};

impl Catalogue {
    /// Fills in each book's tags and collections with two queries for the
    /// whole list, rather than two per book.
    pub(super) fn attach_labels(&self, books: &mut [Book]) -> Result<()> {
        if books.is_empty() {
            return Ok(());
        }

        let mut tags: HashMap<String, Vec<TagRef>> = HashMap::new();
        let mut stmt = self.conn.prepare(
            "SELECT bt.book_id, t.id, t.name FROM book_tags bt
             JOIN tags t ON t.id = bt.tag_id
             ORDER BY t.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                TagRef {
                    id: row.get(1)?,
                    name: row.get(2)?,
                },
            ))
        })?;
        for row in rows {
            let (book_id, tag) = row?;
            tags.entry(book_id).or_default().push(tag);
        }

        let mut collections: HashMap<String, Vec<i64>> = HashMap::new();
        let mut stmt = self
            .conn
            .prepare("SELECT book_id, collection_id FROM book_collections")?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
        for row in rows {
            let (book_id, collection_id) = row?;
            collections.entry(book_id).or_default().push(collection_id);
        }

        for book in books {
            book.tags = tags.remove(&book.id).unwrap_or_default();
            book.collection_ids = collections.remove(&book.id).unwrap_or_default();
            book.collection_ids.sort_unstable();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
