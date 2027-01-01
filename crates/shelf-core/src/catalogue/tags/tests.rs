//! Tests for tags: names, counts, and when a tag goes away.

use super::*;
use crate::catalogue::BookQuery;
use crate::catalogue::test_library::TestLibrary;
use std::fs;
use tempfile::TempDir;

/// A library of one book per title, with the books' ids in title order.
fn library(titles: &[&str]) -> (TempDir, Catalogue, Vec<String>) {
    let files: Vec<_> = titles.iter().map(|title| format!("{title}.pdf")).collect();
    let files: Vec<_> = files.iter().map(String::as_str).collect();
    let TestLibrary { dir, catalogue } = TestLibrary::with_files(&files);
    let books = catalogue.books(&BookQuery::default()).unwrap();
    (
        dir,
        catalogue,
        books.into_iter().map(|book| book.id).collect(),
    )
}

#[test]
fn tagging_creates_the_tag_once_and_counts_books() {
    let (_dir, catalogue, ids) = library(&["a", "b"]);
    catalogue.tag_books(&ids, "Horror").unwrap();
    catalogue.tag_books(&ids[..1], "horror").unwrap();
    let tags = catalogue.tags().unwrap();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].name, "Horror");
    assert_eq!(tags[0].book_count, 2);
}

#[test]
fn names_are_trimmed_and_must_not_be_empty() {
    let (_dir, catalogue, ids) = library(&["a"]);
    assert_eq!(catalogue.tag_books(&ids, "  osr  ").unwrap().name, "osr");
    assert!(matches!(
        catalogue.tag_books(&ids, "   "),
        Err(Error::EmptyName)
    ));
}

#[test]
fn tagging_an_unknown_book_fails_without_creating_the_tag() {
    let (_dir, catalogue, _ids) = library(&["a"]);
    let error = catalogue.tag_books(&["nope".into()], "x").unwrap_err();
    assert!(matches!(error, Error::BookNotFound(_)));
    assert!(catalogue.tags().unwrap().is_empty());
}

#[test]
fn removing_the_last_use_of_a_tag_deletes_it() {
    let (_dir, catalogue, ids) = library(&["a", "b"]);
    let tag = catalogue.tag_books(&ids, "x").unwrap();
    catalogue.untag_books(&ids[..1], tag.id).unwrap();
    assert_eq!(catalogue.tags().unwrap()[0].book_count, 1);
    catalogue.untag_books(&ids[1..], tag.id).unwrap();
    assert!(catalogue.tags().unwrap().is_empty());
}

#[test]
fn renaming_to_a_taken_name_is_refused() {
    let (_dir, catalogue, ids) = library(&["a"]);
    let alpha = catalogue.tag_books(&ids, "alpha").unwrap();
    catalogue.tag_books(&ids, "beta").unwrap();
    assert!(matches!(
        catalogue.rename_tag(alpha.id, "BETA"),
        Err(Error::TagNameTaken(_))
    ));
    catalogue.rename_tag(alpha.id, "Alpha").unwrap();
    assert_eq!(catalogue.tags().unwrap()[0].name, "Alpha");
}

#[test]
fn deleting_a_tag_removes_it_from_books() {
    let (_dir, catalogue, ids) = library(&["a"]);
    let tag = catalogue.tag_books(&ids, "x").unwrap();
    catalogue.delete_tag(tag.id).unwrap();
    assert!(catalogue.book(&ids[0]).unwrap().tags.is_empty());
    assert!(matches!(
        catalogue.delete_tag(tag.id),
        Err(Error::TagNotFound(_))
    ));
}

#[test]
fn counts_ignore_missing_books() {
    let (dir, mut catalogue, ids) = library(&["a", "b"]);
    catalogue.tag_books(&ids, "x").unwrap();
    fs::remove_file(dir.path().join("a.pdf")).unwrap();
    catalogue.rescan(2).unwrap();
    assert_eq!(catalogue.tags().unwrap()[0].book_count, 1);
}

#[test]
fn renaming_an_unknown_tag_fails() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    assert!(matches!(
        catalogue.rename_tag(99, "horror"),
        Err(Error::TagNotFound(99))
    ));
}
