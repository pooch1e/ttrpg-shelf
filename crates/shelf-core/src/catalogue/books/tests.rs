//! Tests for books: sorting, finding their files, and unknown ids.

use std::fs;

use crate::catalogue::test_library::{TestLibrary, id_of};
use crate::catalogue::{BookQuery, Error, SortKey};

#[test]
fn sorts_by_each_key() {
    let mut library = TestLibrary::new();
    library.write("b.pdf", b"bb");
    library.write("A.pdf", b"a");
    library.catalogue.rescan(1).unwrap();
    library.write("c.pdf", b"ccc");
    library.catalogue.rescan(2).unwrap();

    assert_eq!(library.titles(SortKey::Title), ["A", "b", "c"]);
    assert_eq!(library.titles(SortKey::Size), ["c", "b", "A"]);
    assert_eq!(library.titles(SortKey::DateAdded), ["c", "A", "b"]);

    library
        .catalogue
        .mark_opened(&id_of(&library.catalogue, "b"), 10)
        .unwrap();
    library
        .catalogue
        .mark_opened(&id_of(&library.catalogue, "c"), 20)
        .unwrap();
    assert_eq!(library.titles(SortKey::LastOpened), ["c", "b", "A"]);
}

#[test]
fn unknown_ids_are_book_not_found() {
    let library = TestLibrary::new();
    assert!(matches!(
        library.catalogue.book("nope"),
        Err(Error::BookNotFound(_))
    ));
    assert!(matches!(
        library.catalogue.set_last_page("nope", 1),
        Err(Error::BookNotFound(_))
    ));
    assert!(matches!(
        library.catalogue.book_path("nope"),
        Err(Error::BookNotFound(_))
    ));
}

#[test]
fn book_path_points_at_the_file() {
    let mut library = TestLibrary::new();
    let path = library.write("a.pdf", b"a");
    library.catalogue.rescan(1).unwrap();
    let id = library.catalogue.books(&BookQuery::default()).unwrap()[0]
        .id
        .clone();
    assert_eq!(library.catalogue.book_path(&id).unwrap(), path);
}

#[test]
fn forgetting_a_missing_book_removes_its_links() {
    let TestLibrary { dir, mut catalogue } = TestLibrary::with_files(&["Gone.pdf"]);
    let id = id_of(&catalogue, "Gone");
    catalogue.tag_books(std::slice::from_ref(&id), "x").unwrap();
    assert!(matches!(
        catalogue.forget_book(&id),
        Err(Error::BookNotFound(_))
    ));

    fs::remove_file(dir.path().join("Gone.pdf")).unwrap();
    catalogue.rescan(2).unwrap();
    catalogue.forget_book(&id).unwrap();
    assert!(catalogue.book(&id).is_err());
    assert!(catalogue.tags().unwrap().is_empty());
}
