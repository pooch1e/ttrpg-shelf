//! Book queries — filtering the catalogue by title text, tags (match all or
//! any), collection (including its subcollections) and missing status.

use rusqlite::params_from_iter;
use rusqlite::types::Value;
use serde::Deserialize;

use super::{BOOK_COLUMNS, Book, Catalogue, Result, SortKey, book_from_row};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TagMode {
    /// Books carrying every selected tag.
    #[default]
    All,
    /// Books carrying at least one selected tag.
    Any,
}

/// Every field is optional when sent from the UI; the defaults list every
/// present book by title.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BookQuery {
    pub sort: SortKey,
    /// Case-insensitive substring of the title.
    pub text: Option<String>,
    pub tags: Vec<i64>,
    pub tag_mode: TagMode,
    /// Books in this collection or any collection nested inside it.
    pub collection: Option<i64>,
    /// List only missing books instead of only present ones.
    pub missing: bool,
}

impl BookQuery {
    pub fn sorted(sort: SortKey) -> Self {
        Self {
            sort,
            ..Self::default()
        }
    }
}

impl Catalogue {
    pub fn books(&self, query: &BookQuery) -> Result<Vec<Book>> {
        let mut sql = format!("SELECT {BOOK_COLUMNS} FROM books WHERE missing = ?");
        let mut values: Vec<Value> = vec![Value::from(query.missing)];

        if let Some(text) = query
            .text
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            sql.push_str(" AND instr(lower(title), lower(?)) > 0");
            values.push(Value::from(text.to_owned()));
        }

        if let Some(collection) = query.collection {
            sql.push_str(
                " AND id IN (
                    SELECT book_id FROM book_collections WHERE collection_id IN (
                        WITH RECURSIVE subtree(id) AS (
                            SELECT ?
                            UNION
                            SELECT c.id FROM collections c JOIN subtree ON c.parent_id = subtree.id
                        )
                        SELECT id FROM subtree
                    )
                )",
            );
            values.push(Value::from(collection));
        }

        let mut tags = query.tags.clone();
        tags.sort_unstable();
        tags.dedup();
        if !tags.is_empty() {
            let placeholders = vec!["?"; tags.len()].join(", ");
            let having = match query.tag_mode {
                TagMode::All => format!(" GROUP BY book_id HAVING COUNT(*) = {}", tags.len()),
                TagMode::Any => String::new(),
            };
            sql.push_str(&format!(
                " AND id IN (SELECT book_id FROM book_tags WHERE tag_id IN ({placeholders}){having})"
            ));
            values.extend(tags.into_iter().map(Value::from));
        }

        sql.push_str(" ORDER BY ");
        sql.push_str(query.sort.order_by());

        let mut stmt = self.conn.prepare(&sql)?;
        let mut books: Vec<Book> = stmt
            .query_map(params_from_iter(values), book_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        self.attach_labels(&mut books)?;
        Ok(books)
    }
}

#[cfg(test)]
mod tests;
