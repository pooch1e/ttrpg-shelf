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
    let db = dir.path().join("shelf.db");
    {
        let mut conn = Connection::open(&db).unwrap();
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
    let cat = Catalogue::open(&db).unwrap();
    let book = cat.book("abc").unwrap();
    assert_eq!(
        (book.title.as_str(), book.last_page),
        ("Old Book", Some(12))
    );
    assert!(book.tags.is_empty());
}

#[test]
fn upgrading_a_slice_2_database_keeps_its_tags_and_collections() {
    let dir = TempDir::new().unwrap();
    let db = dir.path().join("shelf.db");
    {
        let mut conn = Connection::open(&db).unwrap();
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
    let cat = Catalogue::open(&db).unwrap();
    let book = cat.book("abc").unwrap();
    assert_eq!(book.tags[0].name, "horror");
    assert_eq!(book.collection_ids, [7]);
    assert!(cat.campaigns().unwrap().is_empty());
}

#[test]
fn persists_across_reopen() {
    let dir = TempDir::new().unwrap();
    let db = dir.path().join("shelf.db");
    let lib = dir.path().join("lib");
    fs::create_dir(&lib).unwrap();
    fs::write(lib.join("a.pdf"), b"a").unwrap();
    {
        let mut cat = Catalogue::open(&db).unwrap();
        cat.add_root(&lib, 0).unwrap();
        cat.rescan(1).unwrap();
    }
    let cat = Catalogue::open(&db).unwrap();
    assert_eq!(cat.books(&BookQuery::default()).unwrap().len(), 1);
}
