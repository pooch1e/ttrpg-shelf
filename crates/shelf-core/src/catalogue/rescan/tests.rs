//! Tests for rescanning: new, renamed, deleted, duplicate and unreachable files.

use std::fs;

use crate::catalogue::test_library::Fixture;
use crate::catalogue::{BookQuery, Catalogue, SortKey};

#[test]
fn first_scan_adds_every_pdf() {
    let mut fx = Fixture::new();
    fx.write("Mothership.pdf", b"mothership");
    fx.write("Mork Borg/Core.pdf", b"mork borg");
    let report = fx.cat.rescan(100).unwrap();
    assert_eq!(report.added, 2);
    assert_eq!(fx.titles(SortKey::Title), ["Core", "Mothership"]);
    assert!(
        fx.cat
            .books(&BookQuery::default())
            .unwrap()
            .iter()
            .all(|b| b.added_at == 100)
    );
}

#[test]
fn rescanning_an_unchanged_library_changes_nothing() {
    let mut fx = Fixture::new();
    fx.write("a.pdf", b"a");
    fx.cat.rescan(1).unwrap();
    let report = fx.cat.rescan(2).unwrap();
    assert_eq!((report.added, report.updated, report.missing), (0, 0, 0));
}

#[test]
fn a_renamed_file_keeps_its_id_and_reading_state() {
    let mut fx = Fixture::new();
    let old = fx.write("Mothership.pdf", b"mothership");
    fx.cat.rescan(1).unwrap();
    let id = fx.cat.books(&BookQuery::default()).unwrap()[0].id.clone();
    fx.cat.set_last_page(&id, 42).unwrap();

    fs::rename(&old, fx.dir.path().join("Mothership Core 1e.pdf")).unwrap();
    let report = fx.cat.rescan(2).unwrap();

    assert_eq!((report.added, report.updated, report.missing), (0, 1, 0));
    let book = fx.cat.book(&id).unwrap();
    assert_eq!(book.title, "Mothership Core 1e");
    assert_eq!(book.last_page, Some(42));
    assert_eq!(book.added_at, 1);
}

#[test]
fn a_deleted_file_is_marked_missing_and_restored_when_it_returns() {
    let mut fx = Fixture::new();
    let path = fx.write("a.pdf", b"a");
    fx.cat.rescan(1).unwrap();
    let id = fx.cat.books(&BookQuery::default()).unwrap()[0].id.clone();

    fs::remove_file(&path).unwrap();
    assert_eq!(fx.cat.rescan(2).unwrap().missing, 1);
    assert!(fx.cat.books(&BookQuery::default()).unwrap().is_empty());
    assert!(fx.cat.book(&id).unwrap().missing);

    fx.write("moved/a.pdf", b"a");
    assert_eq!(fx.cat.rescan(3).unwrap().updated, 1);
    assert!(!fx.cat.book(&id).unwrap().missing);
}

#[test]
fn an_unreachable_root_does_not_mark_its_books_missing() {
    let mut fx = Fixture::new();
    let sub = fx.dir.path().join("drive");
    fx.write("drive/a.pdf", b"a");
    let cat = Catalogue::open_in_memory().unwrap();
    cat.add_root(&sub, 0).unwrap();
    fx.cat = cat;
    fx.cat.rescan(1).unwrap();

    fs::rename(&sub, fx.dir.path().join("unmounted")).unwrap();
    let report = fx.cat.rescan(2).unwrap();
    assert_eq!(report.missing, 0);
    assert_eq!(report.unreachable_roots, [sub]);
    assert_eq!(fx.cat.books(&BookQuery::default()).unwrap().len(), 1);
}

#[test]
fn duplicate_files_are_catalogued_once() {
    let mut fx = Fixture::new();
    fx.write("a.pdf", b"same");
    fx.write("copy/a.pdf", b"same");
    assert_eq!(fx.cat.rescan(1).unwrap().added, 1);
    assert_eq!(fx.cat.rescan(2).unwrap().updated, 0);
}
