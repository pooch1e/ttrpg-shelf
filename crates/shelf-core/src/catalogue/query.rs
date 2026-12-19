//! Book queries — filtering the catalogue by title text, tags (match all or
//! any), collection (including its subcollections) and missing status, then
//! attaching each book's tags and collections.

use std::collections::HashMap;

use rusqlite::params_from_iter;
use rusqlite::types::Value;
use serde::Deserialize;

use super::{BOOK_COLUMNS, Book, Catalogue, Result, SortKey, TagRef, book_from_row};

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
            .filter(|t| !t.is_empty())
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
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    /// A library of four books: "Alien" and "Borg" tagged `scifi`,
    /// "Borg" and "Cthulhu" tagged `horror`, and "Dragons" untagged.
    struct Library {
        _dir: TempDir,
        cat: Catalogue,
        scifi: i64,
        horror: i64,
    }

    impl Library {
        fn new() -> Self {
            let dir = TempDir::new().unwrap();
            for (name, bytes) in [
                ("Alien.pdf", "a"),
                ("Borg.pdf", "b"),
                ("Cthulhu.pdf", "c"),
                ("Dragons.pdf", "d"),
            ] {
                fs::write(dir.path().join(name), bytes).unwrap();
            }
            let mut cat = Catalogue::open_in_memory().unwrap();
            cat.add_root(dir.path(), 0).unwrap();
            cat.rescan(1).unwrap();
            let lib = Self {
                cat,
                _dir: dir,
                scifi: 0,
                horror: 0,
            };
            let scifi = lib
                .cat
                .tag_books(&lib.ids(&["Alien", "Borg"]), "scifi")
                .unwrap()
                .id;
            let horror = lib
                .cat
                .tag_books(&lib.ids(&["Borg", "Cthulhu"]), "horror")
                .unwrap()
                .id;
            Self {
                scifi,
                horror,
                ..lib
            }
        }

        fn ids(&self, titles: &[&str]) -> Vec<String> {
            let all = self.cat.books(&BookQuery::default()).unwrap();
            titles
                .iter()
                .map(|t| all.iter().find(|b| b.title == *t).unwrap().id.clone())
                .collect()
        }

        fn titles(&self, query: BookQuery) -> Vec<String> {
            self.cat
                .books(&query)
                .unwrap()
                .into_iter()
                .map(|b| b.title)
                .collect()
        }
    }

    #[test]
    fn default_query_lists_present_books_by_title() {
        let lib = Library::new();
        assert_eq!(
            lib.titles(BookQuery::default()),
            ["Alien", "Borg", "Cthulhu", "Dragons"]
        );
    }

    #[test]
    fn text_matches_title_substrings_ignoring_case() {
        let lib = Library::new();
        let query = BookQuery {
            text: Some("  ORG ".into()),
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(query), ["Borg"]);
    }

    #[test]
    fn text_with_like_wildcards_is_matched_literally() {
        let lib = Library::new();
        let query = BookQuery {
            text: Some("%".into()),
            ..BookQuery::default()
        };
        assert!(lib.titles(query).is_empty());
    }

    #[test]
    fn match_all_tags_needs_every_tag() {
        let lib = Library::new();
        let query = BookQuery {
            tags: vec![lib.scifi, lib.horror],
            tag_mode: TagMode::All,
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(query), ["Borg"]);
    }

    #[test]
    fn match_any_tag_needs_one() {
        let lib = Library::new();
        let query = BookQuery {
            tags: vec![lib.scifi, lib.horror],
            tag_mode: TagMode::Any,
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(query), ["Alien", "Borg", "Cthulhu"]);
    }

    #[test]
    fn repeated_tag_ids_do_not_break_match_all() {
        let lib = Library::new();
        let query = BookQuery {
            tags: vec![lib.scifi, lib.scifi],
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(query), ["Alien", "Borg"]);
    }

    #[test]
    fn collection_filter_includes_subcollections() {
        let lib = Library::new();
        let rpg = lib.cat.create_collection("RPGs", None).unwrap().id;
        let horror = lib.cat.create_collection("Horror", Some(rpg)).unwrap().id;
        lib.cat
            .add_to_collection(&lib.ids(&["Alien"]), rpg)
            .unwrap();
        lib.cat
            .add_to_collection(&lib.ids(&["Cthulhu"]), horror)
            .unwrap();

        let in_rpg = BookQuery {
            collection: Some(rpg),
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(in_rpg), ["Alien", "Cthulhu"]);
        let in_horror = BookQuery {
            collection: Some(horror),
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(in_horror), ["Cthulhu"]);
    }

    #[test]
    fn filters_combine() {
        let lib = Library::new();
        let query = BookQuery {
            text: Some("o".into()),
            tags: vec![lib.horror],
            ..BookQuery::default()
        };
        assert_eq!(lib.titles(query), ["Borg"]);
    }

    #[test]
    fn books_carry_their_tags_and_collections() {
        let lib = Library::new();
        let shelf = lib.cat.create_collection("Shelf", None).unwrap().id;
        lib.cat
            .add_to_collection(&lib.ids(&["Borg"]), shelf)
            .unwrap();
        let borg = lib.cat.book(&lib.ids(&["Borg"])[0]).unwrap();
        let names: Vec<_> = borg.tags.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["horror", "scifi"]);
        assert!(borg.collection_ids.contains(&shelf));
    }

    #[test]
    fn missing_query_lists_only_missing_books() {
        let lib = Library::new();
        fs::remove_file(lib._dir.path().join("Dragons.pdf")).unwrap();
        let mut cat = lib.cat;
        cat.rescan(2).unwrap();
        let missing: Vec<_> = cat
            .books(&BookQuery {
                missing: true,
                ..BookQuery::default()
            })
            .unwrap()
            .into_iter()
            .map(|b| b.title)
            .collect();
        assert_eq!(missing, ["Dragons"]);
    }
}
