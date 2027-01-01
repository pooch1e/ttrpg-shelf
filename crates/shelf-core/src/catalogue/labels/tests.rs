//! Tests for labels: a book comes with its own tags and collections, in order.

use crate::catalogue::test_library::{TestLibrary, id_of};

#[test]
fn books_carry_their_tags_and_collections() {
    let TestLibrary {
        dir: _dir,
        catalogue,
    } = TestLibrary::with_files(&["Alien.pdf", "Borg.pdf"]);
    let borg = [id_of(&catalogue, "Borg")];
    catalogue.tag_books(&borg, "scifi").unwrap();
    catalogue.tag_books(&borg, "horror").unwrap();
    catalogue
        .tag_books(&[id_of(&catalogue, "Alien")], "aliens")
        .unwrap();
    let shelf = catalogue.create_collection("Shelf", None).unwrap().id;
    catalogue.add_to_collection(&borg, shelf).unwrap();

    let book = catalogue.book(&borg[0]).unwrap();
    let names: Vec<_> = book.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(names, ["horror", "scifi"]);
    assert!(book.collection_ids.contains(&shelf));
}
