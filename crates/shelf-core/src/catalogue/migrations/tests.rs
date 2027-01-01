//! Tests for migrations: a database from any older version keeps what's in it.

use std::fs;

use rusqlite::Connection;
use rusqlite_migration::Migrations;
use tempfile::TempDir;

use super::MIGRATIONS;
use crate::catalogue::{BookQuery, Catalogue};

#[test]
fn upgrading_a_slice_1_database_keeps_its_books() {
    let dir = TempDir::new().unwrap();
    let database_path = dir.path().join("shelf.db");
    {
        let mut conn = Connection::open(&database_path).unwrap();
        Migrations::from_slice(&MIGRATIONS[..1])
            .to_latest(&mut conn)
            .unwrap();
        conn.execute(
            "INSERT INTO books (id, path, title, size, mtime, added_at, last_page)
             VALUES ('abc', '/x.pdf', 'Old Book', 1, 1, 1, 12)",
            [],
        )
        .unwrap();
    }
    let catalogue = Catalogue::open(&database_path).unwrap();
    let book = catalogue.book("abc").unwrap();
    assert_eq!(
        (book.title.as_str(), book.last_page),
        ("Old Book", Some(12))
    );
    assert!(book.tags.is_empty());
}

#[test]
fn upgrading_a_slice_2_database_keeps_its_tags_and_collections() {
    let dir = TempDir::new().unwrap();
    let database_path = dir.path().join("shelf.db");
    {
        let mut conn = Connection::open(&database_path).unwrap();
        Migrations::from_slice(&MIGRATIONS[..2])
            .to_latest(&mut conn)
            .unwrap();
        conn.execute_batch(
            "INSERT INTO books (id, path, title, size, mtime, added_at)
                 VALUES ('abc', '/x.pdf', 'Old Book', 1, 1, 1);
             INSERT INTO tags (id, name) VALUES (1, 'horror');
             INSERT INTO book_tags VALUES ('abc', 1);
             INSERT INTO collections (id, name) VALUES (7, 'Shelf');
             INSERT INTO book_collections VALUES ('abc', 7);",
        )
        .unwrap();
    }
    let catalogue = Catalogue::open(&database_path).unwrap();
    let book = catalogue.book("abc").unwrap();
    assert_eq!(book.tags[0].name, "horror");
    assert_eq!(book.collection_ids, [7]);
    assert!(catalogue.campaigns().unwrap().is_empty());
}

#[test]
fn persists_across_reopen() {
    let dir = TempDir::new().unwrap();
    let database_path = dir.path().join("shelf.db");
    let library_folder = dir.path().join("lib");
    fs::create_dir(&library_folder).unwrap();
    fs::write(library_folder.join("a.pdf"), b"a").unwrap();
    {
        let mut catalogue = Catalogue::open(&database_path).unwrap();
        catalogue.add_root(&library_folder, 0).unwrap();
        catalogue.rescan(1).unwrap();
    }
    let catalogue = Catalogue::open(&database_path).unwrap();
    assert_eq!(catalogue.books(&BookQuery::default()).unwrap().len(), 1);
}
