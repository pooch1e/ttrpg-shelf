//! Tests for collections: nesting, moving, deleting, and the books in them.

use super::*;
use crate::catalogue::test_library::{TestLibrary, by_name, id_of};

#[test]
fn create_rename_and_nest() {
    let TestLibrary {
        dir: _dir,
        catalogue,
    } = TestLibrary::with_files(&[]);
    let rpg = catalogue.create_collection(" RPGs ", None).unwrap();
    assert_eq!(rpg.name, "RPGs");
    let osr = catalogue.create_collection("OSR", Some(rpg.id)).unwrap();
    catalogue.rename_collection(osr.id, "Old School").unwrap();
    let collections = catalogue.collections().unwrap();
    assert_eq!(by_name(&collections, "Old School").parent_id, Some(rpg.id));
    assert!(matches!(
        catalogue.create_collection("", None),
        Err(Error::EmptyName)
    ));
    assert!(matches!(
        catalogue.create_collection("x", Some(999)),
        Err(Error::CollectionNotFound(999))
    ));
}

#[test]
fn moving_into_a_descendant_is_refused() {
    let TestLibrary {
        dir: _dir,
        catalogue,
    } = TestLibrary::with_files(&[]);
    let a = catalogue.create_collection("a", None).unwrap().id;
    let b = catalogue.create_collection("b", Some(a)).unwrap().id;
    let c = catalogue.create_collection("c", Some(b)).unwrap().id;
    assert!(matches!(
        catalogue.move_collection(a, Some(c)),
        Err(Error::CollectionCycle)
    ));
    assert!(matches!(
        catalogue.move_collection(a, Some(a)),
        Err(Error::CollectionCycle)
    ));
    catalogue.move_collection(c, None).unwrap();
    catalogue.move_collection(a, Some(c)).unwrap();
    assert_eq!(
        by_name(&catalogue.collections().unwrap(), "a").parent_id,
        Some(c)
    );
}

#[test]
fn deleting_a_collection_lifts_its_children_and_keeps_books() {
    let TestLibrary {
        dir: _dir,
        mut catalogue,
    } = TestLibrary::with_files(&["Book.pdf"]);
    let book = id_of(&catalogue, "Book");
    let top = catalogue.create_collection("top", None).unwrap().id;
    let middle = catalogue.create_collection("middle", Some(top)).unwrap().id;
    catalogue.create_collection("leaf", Some(middle)).unwrap();
    catalogue
        .add_to_collection(std::slice::from_ref(&book), middle)
        .unwrap();

    catalogue.delete_collection(middle).unwrap();
    let collections = catalogue.collections().unwrap();
    assert_eq!(by_name(&collections, "leaf").parent_id, Some(top));
    assert!(collections.iter().all(|collection| collection.id != middle));
    assert!(
        catalogue
            .book(&book)
            .unwrap()
            .collection_ids
            .iter()
            .all(|&collection| collection != middle)
    );
    assert!(matches!(
        catalogue.delete_collection(middle),
        Err(Error::CollectionNotFound(_))
    ));
}

#[test]
fn add_and_remove_books() {
    let TestLibrary {
        dir: _dir,
        catalogue,
    } = TestLibrary::with_files(&["a.pdf", "b.pdf"]);
    let ids = vec![id_of(&catalogue, "a"), id_of(&catalogue, "b")];
    let shelf = catalogue.create_collection("Shelf", None).unwrap().id;
    catalogue.add_to_collection(&ids, shelf).unwrap();
    catalogue.add_to_collection(&ids, shelf).unwrap();
    assert_eq!(
        by_name(&catalogue.collections().unwrap(), "Shelf").book_count,
        2
    );
    catalogue.remove_from_collection(&ids[..1], shelf).unwrap();
    assert_eq!(
        by_name(&catalogue.collections().unwrap(), "Shelf").book_count,
        1
    );
    assert!(matches!(
        catalogue.add_to_collection(&["nope".into()], shelf),
        Err(Error::BookNotFound(_))
    ));
}

#[test]
fn renaming_an_unknown_collection_fails() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    assert!(matches!(
        catalogue.rename_collection(99, "Zines"),
        Err(Error::CollectionNotFound(99))
    ));
}
