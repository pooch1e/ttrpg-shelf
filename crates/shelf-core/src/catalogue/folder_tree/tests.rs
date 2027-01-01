//! Tests for folder trees: what the first scan of a folder turns into collections.

use std::fs;

use tempfile::TempDir;

use crate::catalogue::Catalogue;
use crate::catalogue::test_library::{TestLibrary, by_name, id_of, root_name};

#[test]
fn first_scan_mirrors_folders_as_collections() {
    let TestLibrary { dir, catalogue } = TestLibrary::with_files(&[
        "Loose.pdf",
        "Mothership/Core.pdf",
        "Mothership/Modules/Gradient.pdf",
    ]);
    let collections = catalogue.collections().unwrap();
    assert_eq!(collections.len(), 3);

    let root = by_name(&collections, &root_name(&dir));
    let mothership = by_name(&collections, "Mothership");
    let modules = by_name(&collections, "Modules");
    assert_eq!(root.parent_id, None);
    assert_eq!(mothership.parent_id, Some(root.id));
    assert_eq!(modules.parent_id, Some(mothership.id));
    assert_eq!(
        (root.book_count, mothership.book_count, modules.book_count),
        (1, 1, 1)
    );

    assert_eq!(
        catalogue
            .book(&id_of(&catalogue, "Gradient"))
            .unwrap()
            .collection_ids,
        [modules.id]
    );
}

#[test]
fn the_folder_tree_is_built_only_once() {
    let TestLibrary { dir, mut catalogue } = TestLibrary::with_files(&["Mothership/Core.pdf"]);
    let mothership = by_name(&catalogue.collections().unwrap(), "Mothership").id;
    catalogue.delete_collection(mothership).unwrap();

    fs::create_dir(dir.path().join("Later")).unwrap();
    fs::write(dir.path().join("Later/New.pdf"), "new").unwrap();
    catalogue.rescan(2).unwrap();

    let names: Vec<_> = catalogue
        .collections()
        .unwrap()
        .into_iter()
        .map(|collection| collection.name)
        .collect();
    assert_eq!(names, [root_name(&dir)]);
}

#[test]
fn a_root_with_no_pdfs_builds_its_tree_once_books_appear() {
    let TestLibrary { dir, mut catalogue } = TestLibrary::with_files(&[]);
    assert!(catalogue.collections().unwrap().is_empty());
    fs::create_dir(dir.path().join("Mork Borg")).unwrap();
    fs::write(dir.path().join("Mork Borg/Core.pdf"), "x").unwrap();
    catalogue.rescan(2).unwrap();
    assert_eq!(catalogue.collections().unwrap().len(), 2);
}

#[test]
fn re_adding_a_root_reuses_its_tree() {
    let TestLibrary { dir, mut catalogue } = TestLibrary::with_files(&["Mothership/Core.pdf"]);
    let before = catalogue.collections().unwrap();
    let root = catalogue.roots().unwrap()[0].id;
    catalogue.remove_root(root).unwrap();
    catalogue.add_root(dir.path(), 5).unwrap();
    catalogue.rescan(6).unwrap();
    assert_eq!(catalogue.collections().unwrap(), before);
}

#[test]
fn every_folder_holding_a_duplicate_gets_the_book() {
    let dir = TempDir::new().unwrap();
    for folder in ["A", "B"] {
        fs::create_dir(dir.path().join(folder)).unwrap();
        fs::write(dir.path().join(folder).join("same.pdf"), "same bytes").unwrap();
    }
    let mut catalogue = Catalogue::open_in_memory().unwrap();
    catalogue.add_root(dir.path(), 0).unwrap();
    catalogue.rescan(1).unwrap();
    let collections = catalogue.collections().unwrap();
    assert_eq!(by_name(&collections, "A").book_count, 1);
    assert_eq!(by_name(&collections, "B").book_count, 1);
}
