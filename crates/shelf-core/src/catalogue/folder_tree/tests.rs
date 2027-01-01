//! Tests for folder trees: what the first scan of a folder turns into collections.

use std::fs;

use tempfile::TempDir;

use crate::catalogue::Catalogue;
use crate::catalogue::test_library::{by_name, id_of, library, root_name};

#[test]
fn first_scan_mirrors_folders_as_collections() {
    let (dir, cat) = library(&[
        "Loose.pdf",
        "Mothership/Core.pdf",
        "Mothership/Modules/Gradient.pdf",
    ]);
    let all = cat.collections().unwrap();
    assert_eq!(all.len(), 3);

    let root = by_name(&all, &root_name(&dir));
    let mothership = by_name(&all, "Mothership");
    let modules = by_name(&all, "Modules");
    assert_eq!(root.parent_id, None);
    assert_eq!(mothership.parent_id, Some(root.id));
    assert_eq!(modules.parent_id, Some(mothership.id));
    assert_eq!(
        (root.book_count, mothership.book_count, modules.book_count),
        (1, 1, 1)
    );

    assert_eq!(
        cat.book(&id_of(&cat, "Gradient")).unwrap().collection_ids,
        [modules.id]
    );
}

#[test]
fn the_folder_tree_is_built_only_once() {
    let (dir, mut cat) = library(&["Mothership/Core.pdf"]);
    let mothership = by_name(&cat.collections().unwrap(), "Mothership").id;
    cat.delete_collection(mothership).unwrap();

    fs::create_dir(dir.path().join("Later")).unwrap();
    fs::write(dir.path().join("Later/New.pdf"), "new").unwrap();
    cat.rescan(2).unwrap();

    let names: Vec<_> = cat
        .collections()
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, [root_name(&dir)]);
}

#[test]
fn a_root_with_no_pdfs_builds_its_tree_once_books_appear() {
    let (dir, mut cat) = library(&[]);
    assert!(cat.collections().unwrap().is_empty());
    fs::create_dir(dir.path().join("Mork Borg")).unwrap();
    fs::write(dir.path().join("Mork Borg/Core.pdf"), "x").unwrap();
    cat.rescan(2).unwrap();
    assert_eq!(cat.collections().unwrap().len(), 2);
}

#[test]
fn re_adding_a_root_reuses_its_tree() {
    let (dir, mut cat) = library(&["Mothership/Core.pdf"]);
    let before = cat.collections().unwrap();
    let root = cat.roots().unwrap()[0].id;
    cat.remove_root(root).unwrap();
    cat.add_root(dir.path(), 5).unwrap();
    cat.rescan(6).unwrap();
    assert_eq!(cat.collections().unwrap(), before);
}

#[test]
fn every_folder_holding_a_duplicate_gets_the_book() {
    let dir = TempDir::new().unwrap();
    for folder in ["A", "B"] {
        fs::create_dir(dir.path().join(folder)).unwrap();
        fs::write(dir.path().join(folder).join("same.pdf"), "same bytes").unwrap();
    }
    let mut cat = Catalogue::open_in_memory().unwrap();
    cat.add_root(dir.path(), 0).unwrap();
    cat.rescan(1).unwrap();
    let all = cat.collections().unwrap();
    assert_eq!(by_name(&all, "A").book_count, 1);
    assert_eq!(by_name(&all, "B").book_count, 1);
}
