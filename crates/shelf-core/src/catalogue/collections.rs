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
mod tests {
    use super::*;
    use crate::catalogue::BookQuery;
    use std::fs;
    use tempfile::TempDir;

    fn library(files: &[&str]) -> (TempDir, Catalogue) {
        let dir = TempDir::new().unwrap();
        for rel in files {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, rel).unwrap();
        }
        let mut cat = Catalogue::open_in_memory().unwrap();
        cat.add_root(dir.path(), 0).unwrap();
        cat.rescan(1).unwrap();
        (dir, cat)
    }

    fn by_name<'a>(all: &'a [Collection], name: &str) -> &'a Collection {
        all.iter().find(|c| c.name == name).unwrap()
    }

    fn id_of(cat: &Catalogue, title: &str) -> String {
        cat.books(&BookQuery::default())
            .unwrap()
            .into_iter()
            .find(|b| b.title == title)
            .unwrap()
            .id
    }

    fn root_name(dir: &TempDir) -> String {
        dir.path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn first_scan_mirrors_folders_as_collections() {
        let (dir, cat) = library(&[
            "Loose.pdf",
            "Mothership/Core.pdf",
            "Mothership/Modules/Gradient.pdf",
        ]);
        let all = cat.collections().unwrap();
        assert_eq!(all.len(), 3);

        let root = by_name(&all, &root_name(&dir));
        let mothership = by_name(&all, "Mothership");
        let modules = by_name(&all, "Modules");
        assert_eq!(root.parent_id, None);
        assert_eq!(mothership.parent_id, Some(root.id));
        assert_eq!(modules.parent_id, Some(mothership.id));
        assert_eq!(
            (root.book_count, mothership.book_count, modules.book_count),
            (1, 1, 1)
        );

        assert_eq!(
            cat.book(&id_of(&cat, "Gradient")).unwrap().collection_ids,
            [modules.id]
        );
    }

    #[test]
    fn the_folder_tree_is_built_only_once() {
        let (dir, mut cat) = library(&["Mothership/Core.pdf"]);
        let mothership = by_name(&cat.collections().unwrap(), "Mothership").id;
        cat.delete_collection(mothership).unwrap();

        fs::create_dir(dir.path().join("Later")).unwrap();
        fs::write(dir.path().join("Later/New.pdf"), "new").unwrap();
        cat.rescan(2).unwrap();

        let names: Vec<_> = cat
            .collections()
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, [root_name(&dir)]);
    }

    #[test]
    fn a_root_with_no_pdfs_builds_its_tree_once_books_appear() {
        let (dir, mut cat) = library(&[]);
        assert!(cat.collections().unwrap().is_empty());
        fs::create_dir(dir.path().join("Mork Borg")).unwrap();
        fs::write(dir.path().join("Mork Borg/Core.pdf"), "x").unwrap();
        cat.rescan(2).unwrap();
        assert_eq!(cat.collections().unwrap().len(), 2);
    }

    #[test]
    fn re_adding_a_root_reuses_its_tree() {
        let (dir, mut cat) = library(&["Mothership/Core.pdf"]);
        let before = cat.collections().unwrap();
        let root = cat.roots().unwrap()[0].id;
        cat.remove_root(root).unwrap();
        cat.add_root(dir.path(), 5).unwrap();
        cat.rescan(6).unwrap();
        assert_eq!(cat.collections().unwrap(), before);
    }

    #[test]
    fn every_folder_holding_a_duplicate_gets_the_book() {
        let dir = TempDir::new().unwrap();
        for folder in ["A", "B"] {
            fs::create_dir(dir.path().join(folder)).unwrap();
            fs::write(dir.path().join(folder).join("same.pdf"), "same bytes").unwrap();
        }
        let mut cat = Catalogue::open_in_memory().unwrap();
        cat.add_root(dir.path(), 0).unwrap();
        cat.rescan(1).unwrap();
        let all = cat.collections().unwrap();
        assert_eq!(by_name(&all, "A").book_count, 1);
        assert_eq!(by_name(&all, "B").book_count, 1);
    }

    #[test]
    fn create_rename_and_nest() {
        let (_dir, cat) = library(&[]);
        let rpg = cat.create_collection(" RPGs ", None).unwrap();
        assert_eq!(rpg.name, "RPGs");
        let osr = cat.create_collection("OSR", Some(rpg.id)).unwrap();
        cat.rename_collection(osr.id, "Old School").unwrap();
        let all = cat.collections().unwrap();
        assert_eq!(by_name(&all, "Old School").parent_id, Some(rpg.id));
        assert!(matches!(
            cat.create_collection("", None),
            Err(Error::EmptyName)
        ));
        assert!(matches!(
            cat.create_collection("x", Some(999)),
            Err(Error::CollectionNotFound(999))
        ));
    }

    #[test]
    fn moving_into_a_descendant_is_refused() {
        let (_dir, cat) = library(&[]);
        let a = cat.create_collection("a", None).unwrap().id;
        let b = cat.create_collection("b", Some(a)).unwrap().id;
        let c = cat.create_collection("c", Some(b)).unwrap().id;
        assert!(matches!(
            cat.move_collection(a, Some(c)),
            Err(Error::CollectionCycle)
        ));
        assert!(matches!(
            cat.move_collection(a, Some(a)),
            Err(Error::CollectionCycle)
        ));
        cat.move_collection(c, None).unwrap();
        cat.move_collection(a, Some(c)).unwrap();
        assert_eq!(by_name(&cat.collections().unwrap(), "a").parent_id, Some(c));
    }

    #[test]
    fn deleting_a_collection_lifts_its_children_and_keeps_books() {
        let (_dir, mut cat) = library(&["Book.pdf"]);
        let book = id_of(&cat, "Book");
        let top = cat.create_collection("top", None).unwrap().id;
        let mid = cat.create_collection("mid", Some(top)).unwrap().id;
        cat.create_collection("leaf", Some(mid)).unwrap();
        cat.add_to_collection(std::slice::from_ref(&book), mid)
            .unwrap();

        cat.delete_collection(mid).unwrap();
        let all = cat.collections().unwrap();
        assert_eq!(by_name(&all, "leaf").parent_id, Some(top));
        assert!(all.iter().all(|c| c.id != mid));
        assert!(
            cat.book(&book)
                .unwrap()
                .collection_ids
                .iter()
                .all(|&c| c != mid)
        );
        assert!(matches!(
            cat.delete_collection(mid),
            Err(Error::CollectionNotFound(_))
        ));
    }

    #[test]
    fn add_and_remove_books() {
        let (_dir, cat) = library(&["a.pdf", "b.pdf"]);
        let ids = vec![id_of(&cat, "a"), id_of(&cat, "b")];
        let shelf = cat.create_collection("Shelf", None).unwrap().id;
        cat.add_to_collection(&ids, shelf).unwrap();
        cat.add_to_collection(&ids, shelf).unwrap();
        assert_eq!(by_name(&cat.collections().unwrap(), "Shelf").book_count, 2);
        cat.remove_from_collection(&ids[..1], shelf).unwrap();
        assert_eq!(by_name(&cat.collections().unwrap(), "Shelf").book_count, 1);
        assert!(matches!(
            cat.add_to_collection(&["nope".into()], shelf),
            Err(Error::BookNotFound(_))
        ));
    }

    #[test]
    fn forgetting_a_missing_book_removes_its_links() {
        let (dir, mut cat) = library(&["Gone.pdf"]);
        let id = id_of(&cat, "Gone");
        cat.tag_books(std::slice::from_ref(&id), "x").unwrap();
        assert!(matches!(cat.forget_book(&id), Err(Error::BookNotFound(_))));

        fs::remove_file(dir.path().join("Gone.pdf")).unwrap();
        cat.rescan(2).unwrap();
        cat.forget_book(&id).unwrap();
        assert!(cat.book(&id).is_err());
        assert!(cat.tags().unwrap().is_empty());
    }
}
