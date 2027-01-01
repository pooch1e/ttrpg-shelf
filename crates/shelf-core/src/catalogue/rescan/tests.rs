//! Tests for rescanning: new, renamed, deleted, duplicate and unreachable files.

use std::fs;

use crate::catalogue::test_library::TestLibrary;
use crate::catalogue::{BookQuery, Catalogue, SortKey};

#[test]
fn first_scan_adds_every_pdf() {
    let mut library = TestLibrary::new();
    library.write("Mothership.pdf", b"mothership");
    library.write("Mork Borg/Core.pdf", b"mork borg");
    let report = library.catalogue.rescan(100).unwrap();
    assert_eq!(report.added, 2);
    assert_eq!(library.titles(SortKey::Title), ["Core", "Mothership"]);
    assert!(
        library
            .catalogue
            .books(&BookQuery::default())
            .unwrap()
            .iter()
            .all(|book| book.added_at == 100)
    );
}

#[test]
fn rescanning_an_unchanged_library_changes_nothing() {
    let mut library = TestLibrary::new();
    library.write("a.pdf", b"a");
    library.catalogue.rescan(1).unwrap();
    let report = library.catalogue.rescan(2).unwrap();
    assert_eq!((report.added, report.updated, report.missing), (0, 0, 0));
}

#[test]
fn a_renamed_file_keeps_its_id_and_reading_state() {
    let mut library = TestLibrary::new();
    let old = library.write("Mothership.pdf", b"mothership");
    library.catalogue.rescan(1).unwrap();
    let id = library.catalogue.books(&BookQuery::default()).unwrap()[0]
        .id
        .clone();
    library.catalogue.set_last_page(&id, 42).unwrap();

    fs::rename(&old, library.dir.path().join("Mothership Core 1e.pdf")).unwrap();
    let report = library.catalogue.rescan(2).unwrap();

    assert_eq!((report.added, report.updated, report.missing), (0, 1, 0));
    let book = library.catalogue.book(&id).unwrap();
    assert_eq!(book.title, "Mothership Core 1e");
    assert_eq!(book.last_page, Some(42));
    assert_eq!(book.added_at, 1);
}

#[test]
fn a_deleted_file_is_marked_missing_and_restored_when_it_returns() {
    let mut library = TestLibrary::new();
    let path = library.write("a.pdf", b"a");
    library.catalogue.rescan(1).unwrap();
    let id = library.catalogue.books(&BookQuery::default()).unwrap()[0]
        .id
        .clone();

    fs::remove_file(&path).unwrap();
    assert_eq!(library.catalogue.rescan(2).unwrap().missing, 1);
    assert!(
        library
            .catalogue
            .books(&BookQuery::default())
            .unwrap()
            .is_empty()
    );
    assert!(library.catalogue.book(&id).unwrap().missing);

    library.write("moved/a.pdf", b"a");
    assert_eq!(library.catalogue.rescan(3).unwrap().updated, 1);
    assert!(!library.catalogue.book(&id).unwrap().missing);
}

#[test]
fn an_unreachable_root_does_not_mark_its_books_missing() {
    let mut library = TestLibrary::new();
    let drive = library.dir.path().join("drive");
    library.write("drive/a.pdf", b"a");
    let catalogue = Catalogue::open_in_memory().unwrap();
    catalogue.add_root(&drive, 0).unwrap();
    library.catalogue = catalogue;
    library.catalogue.rescan(1).unwrap();

    fs::rename(&drive, library.dir.path().join("unmounted")).unwrap();
    let report = library.catalogue.rescan(2).unwrap();
    assert_eq!(report.missing, 0);
    assert_eq!(report.unreachable_roots, [drive]);
    assert_eq!(
        library
            .catalogue
            .books(&BookQuery::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn duplicate_files_are_catalogued_once() {
    let mut library = TestLibrary::new();
    library.write("a.pdf", b"same");
    library.write("copy/a.pdf", b"same");
    assert_eq!(library.catalogue.rescan(1).unwrap().added, 1);
    assert_eq!(library.catalogue.rescan(2).unwrap().updated, 0);
}
