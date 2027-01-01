//! Tests for roots: removing one, and adding the same one twice.

use crate::catalogue::BookQuery;
use crate::catalogue::test_library::TestLibrary;

#[test]
fn removing_a_root_hides_its_books_but_keeps_their_state() {
    let mut library = TestLibrary::new();
    library.write("a.pdf", b"a");
    library.catalogue.rescan(1).unwrap();
    let id = library.catalogue.books(&BookQuery::default()).unwrap()[0]
        .id
        .clone();
    library.catalogue.set_last_page(&id, 7).unwrap();

    let root = library.catalogue.roots().unwrap()[0].id;
    library.catalogue.remove_root(root).unwrap();
    assert!(library.catalogue.roots().unwrap().is_empty());
    assert!(
        library
            .catalogue
            .books(&BookQuery::default())
            .unwrap()
            .is_empty()
    );

    library.catalogue.add_root(library.dir.path(), 5).unwrap();
    library.catalogue.rescan(6).unwrap();
    assert_eq!(library.catalogue.book(&id).unwrap().last_page, Some(7));
}

#[test]
fn adding_the_same_root_twice_is_a_no_op() {
    let library = TestLibrary::new();
    let again = library.catalogue.add_root(library.dir.path(), 9).unwrap();
    assert_eq!(library.catalogue.roots().unwrap(), [again]);
}
