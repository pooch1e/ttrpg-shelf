//! Tests for book queries: each filter alone, and together.

use super::*;
use std::fs;
use tempfile::TempDir;

/// A library of four books: "Alien" and "Borg" tagged `scifi`,
/// "Borg" and "Cthulhu" tagged `horror`, and "Dragons" untagged.
struct Library {
    _dir: TempDir,
    cat: Catalogue,
    scifi: i64,
    horror: i64,
}

impl Library {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        for (name, bytes) in [
            ("Alien.pdf", "a"),
            ("Borg.pdf", "b"),
            ("Cthulhu.pdf", "c"),
            ("Dragons.pdf", "d"),
        ] {
            fs::write(dir.path().join(name), bytes).unwrap();
        }
        let mut cat = Catalogue::open_in_memory().unwrap();
        cat.add_root(dir.path(), 0).unwrap();
        cat.rescan(1).unwrap();
        let lib = Self {
            cat,
            _dir: dir,
            scifi: 0,
            horror: 0,
        };
        let scifi = lib
            .cat
            .tag_books(&lib.ids(&["Alien", "Borg"]), "scifi")
            .unwrap()
            .id;
        let horror = lib
            .cat
            .tag_books(&lib.ids(&["Borg", "Cthulhu"]), "horror")
            .unwrap()
            .id;
        Self {
            scifi,
            horror,
            ..lib
        }
    }

    fn ids(&self, titles: &[&str]) -> Vec<String> {
        let all = self.cat.books(&BookQuery::default()).unwrap();
        titles
            .iter()
            .map(|t| all.iter().find(|b| b.title == *t).unwrap().id.clone())
            .collect()
    }

    fn titles(&self, query: BookQuery) -> Vec<String> {
        self.cat
            .books(&query)
            .unwrap()
            .into_iter()
            .map(|b| b.title)
            .collect()
    }
}

#[test]
fn default_query_lists_present_books_by_title() {
    let lib = Library::new();
    assert_eq!(
        lib.titles(BookQuery::default()),
        ["Alien", "Borg", "Cthulhu", "Dragons"]
    );
}

#[test]
fn text_matches_title_substrings_ignoring_case() {
    let lib = Library::new();
    let query = BookQuery {
        text: Some("  ORG ".into()),
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(query), ["Borg"]);
}

#[test]
fn text_with_like_wildcards_is_matched_literally() {
    let lib = Library::new();
    let query = BookQuery {
        text: Some("%".into()),
        ..BookQuery::default()
    };
    assert!(lib.titles(query).is_empty());
}

#[test]
fn match_all_tags_needs_every_tag() {
    let lib = Library::new();
    let query = BookQuery {
        tags: vec![lib.scifi, lib.horror],
        tag_mode: TagMode::All,
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(query), ["Borg"]);
}

#[test]
fn match_any_tag_needs_one() {
    let lib = Library::new();
    let query = BookQuery {
        tags: vec![lib.scifi, lib.horror],
        tag_mode: TagMode::Any,
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(query), ["Alien", "Borg", "Cthulhu"]);
}

#[test]
fn repeated_tag_ids_do_not_break_match_all() {
    let lib = Library::new();
    let query = BookQuery {
        tags: vec![lib.scifi, lib.scifi],
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(query), ["Alien", "Borg"]);
}

#[test]
fn collection_filter_includes_subcollections() {
    let lib = Library::new();
    let rpg = lib.cat.create_collection("RPGs", None).unwrap().id;
    let horror = lib.cat.create_collection("Horror", Some(rpg)).unwrap().id;
    lib.cat
        .add_to_collection(&lib.ids(&["Alien"]), rpg)
        .unwrap();
    lib.cat
        .add_to_collection(&lib.ids(&["Cthulhu"]), horror)
        .unwrap();

    let in_rpg = BookQuery {
        collection: Some(rpg),
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(in_rpg), ["Alien", "Cthulhu"]);
    let in_horror = BookQuery {
        collection: Some(horror),
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(in_horror), ["Cthulhu"]);
}

#[test]
fn filters_combine() {
    let lib = Library::new();
    let query = BookQuery {
        text: Some("o".into()),
        tags: vec![lib.horror],
        ..BookQuery::default()
    };
    assert_eq!(lib.titles(query), ["Borg"]);
}

#[test]
fn books_carry_their_tags_and_collections() {
    let lib = Library::new();
    let shelf = lib.cat.create_collection("Shelf", None).unwrap().id;
    lib.cat
        .add_to_collection(&lib.ids(&["Borg"]), shelf)
        .unwrap();
    let borg = lib.cat.book(&lib.ids(&["Borg"])[0]).unwrap();
    let names: Vec<_> = borg.tags.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["horror", "scifi"]);
    assert!(borg.collection_ids.contains(&shelf));
}

#[test]
fn missing_query_lists_only_missing_books() {
    let lib = Library::new();
    fs::remove_file(lib._dir.path().join("Dragons.pdf")).unwrap();
    let mut cat = lib.cat;
    cat.rescan(2).unwrap();
    let missing: Vec<_> = cat
        .books(&BookQuery {
            missing: true,
            ..BookQuery::default()
        })
        .unwrap()
        .into_iter()
        .map(|b| b.title)
        .collect();
    assert_eq!(missing, ["Dragons"]);
}
