//! Tests for tags: names, counts, and when a tag goes away.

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
