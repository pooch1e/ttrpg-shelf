//! Tests for collections: nesting, moving, deleting, and the books in them.

use super::*;
use crate::catalogue::test_library::{by_name, id_of, library};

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
