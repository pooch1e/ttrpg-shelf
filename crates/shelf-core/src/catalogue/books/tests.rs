//! Tests for books: sorting, finding their files, and unknown ids.

use crate::catalogue::test_library::Fixture;
use crate::catalogue::{BookQuery, Error, SortKey};

#[test]
fn sorts_by_each_key() {
    let mut fx = Fixture::new();
    fx.write("b.pdf", b"bb");
    fx.write("A.pdf", b"a");
    fx.cat.rescan(1).unwrap();
    fx.write("c.pdf", b"ccc");
    fx.cat.rescan(2).unwrap();

    assert_eq!(fx.titles(SortKey::Title), ["A", "b", "c"]);
    assert_eq!(fx.titles(SortKey::Size), ["c", "b", "A"]);
    assert_eq!(fx.titles(SortKey::DateAdded), ["c", "A", "b"]);

    let id_of = |title: &str| {
        fx.cat
            .books(&BookQuery::default())
            .unwrap()
            .into_iter()
            .find(|b| b.title == title)
            .unwrap()
            .id
    };
    fx.cat.mark_opened(&id_of("b"), 10).unwrap();
    fx.cat.mark_opened(&id_of("c"), 20).unwrap();
    assert_eq!(fx.titles(SortKey::LastOpened), ["c", "b", "A"]);
}

#[test]
fn unknown_ids_are_book_not_found() {
    let fx = Fixture::new();
    assert!(matches!(fx.cat.book("nope"), Err(Error::BookNotFound(_))));
    assert!(matches!(
        fx.cat.set_last_page("nope", 1),
        Err(Error::BookNotFound(_))
    ));
    assert!(matches!(
        fx.cat.book_path("nope"),
        Err(Error::BookNotFound(_))
    ));
}

#[test]
fn book_path_points_at_the_file() {
    let mut fx = Fixture::new();
    let path = fx.write("a.pdf", b"a");
    fx.cat.rescan(1).unwrap();
    let id = fx.cat.books(&BookQuery::default()).unwrap()[0].id.clone();
    assert_eq!(fx.cat.book_path(&id).unwrap(), path);
}
