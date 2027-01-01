//! Tests for roots: removing one, and adding the same one twice.

use crate::catalogue::BookQuery;
use crate::catalogue::test_library::Fixture;

#[test]
fn removing_a_root_hides_its_books_but_keeps_their_state() {
    let mut fx = Fixture::new();
    fx.write("a.pdf", b"a");
    fx.cat.rescan(1).unwrap();
    let id = fx.cat.books(&BookQuery::default()).unwrap()[0].id.clone();
    fx.cat.set_last_page(&id, 7).unwrap();

    let root = fx.cat.roots().unwrap()[0].id;
    fx.cat.remove_root(root).unwrap();
    assert!(fx.cat.roots().unwrap().is_empty());
    assert!(fx.cat.books(&BookQuery::default()).unwrap().is_empty());

    fx.cat.add_root(fx.dir.path(), 5).unwrap();
    fx.cat.rescan(6).unwrap();
    assert_eq!(fx.cat.book(&id).unwrap().last_page, Some(7));
}

#[test]
fn adding_the_same_root_twice_is_a_no_op() {
    let fx = Fixture::new();
    let again = fx.cat.add_root(fx.dir.path(), 9).unwrap();
    assert_eq!(fx.cat.roots().unwrap(), [again]);
}
