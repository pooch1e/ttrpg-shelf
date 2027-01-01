//! Tests for book queries: each filter alone, and together.

use super::*;
use std::fs;

use crate::catalogue::test_library::{TestLibrary, id_of};

/// A library of four books: "Alien" and "Borg" tagged `scifi`,
/// "Borg" and "Cthulhu" tagged `horror`, and "Dragons" untagged.
struct TaggedLibrary {
    files: TestLibrary,
    scifi: i64,
    horror: i64,
}

impl TaggedLibrary {
    fn new() -> Self {
        let files =
            TestLibrary::with_files(&["Alien.pdf", "Borg.pdf", "Cthulhu.pdf", "Dragons.pdf"]);
        let mut library = Self {
            files,
            scifi: 0,
            horror: 0,
        };
        library.scifi = library.tag(&["Alien", "Borg"], "scifi");
        library.horror = library.tag(&["Borg", "Cthulhu"], "horror");
        library
    }

    fn tag(&self, titles: &[&str], name: &str) -> i64 {
        let tag = self.files.catalogue.tag_books(&self.ids(titles), name);
        tag.unwrap().id
    }

    fn ids(&self, titles: &[&str]) -> Vec<String> {
        titles
            .iter()
            .map(|title| id_of(&self.files.catalogue, title))
            .collect()
    }

    fn titles(&self, query: BookQuery) -> Vec<String> {
        self.files
            .catalogue
            .books(&query)
            .unwrap()
            .into_iter()
            .map(|book| book.title)
            .collect()
    }
}

#[test]
fn default_query_lists_present_books_by_title() {
    let library = TaggedLibrary::new();
    assert_eq!(
        library.titles(BookQuery::default()),
        ["Alien", "Borg", "Cthulhu", "Dragons"]
    );
}

#[test]
fn text_matches_title_substrings_ignoring_case() {
    let library = TaggedLibrary::new();
    let query = BookQuery {
        text: Some("  ORG ".into()),
        ..BookQuery::default()
    };
    assert_eq!(library.titles(query), ["Borg"]);
}

#[test]
fn text_with_like_wildcards_is_matched_literally() {
    let library = TaggedLibrary::new();
    let query = BookQuery {
        text: Some("%".into()),
        ..BookQuery::default()
    };
    assert!(library.titles(query).is_empty());
}

#[test]
fn match_all_tags_needs_every_tag() {
    let library = TaggedLibrary::new();
    let query = BookQuery {
        tags: vec![library.scifi, library.horror],
        tag_mode: TagMode::All,
        ..BookQuery::default()
    };
    assert_eq!(library.titles(query), ["Borg"]);
}

#[test]
fn match_any_tag_needs_one() {
    let library = TaggedLibrary::new();
    let query = BookQuery {
        tags: vec![library.scifi, library.horror],
        tag_mode: TagMode::Any,
        ..BookQuery::default()
    };
    assert_eq!(library.titles(query), ["Alien", "Borg", "Cthulhu"]);
}

#[test]
fn repeated_tag_ids_do_not_break_match_all() {
    let library = TaggedLibrary::new();
    let query = BookQuery {
        tags: vec![library.scifi, library.scifi],
        ..BookQuery::default()
    };
    assert_eq!(library.titles(query), ["Alien", "Borg"]);
}

#[test]
fn collection_filter_includes_subcollections() {
    let library = TaggedLibrary::new();
    let rpg = library
        .files
        .catalogue
        .create_collection("RPGs", None)
        .unwrap()
        .id;
    let horror = library
        .files
        .catalogue
        .create_collection("Horror", Some(rpg))
        .unwrap()
        .id;
    library
        .files
        .catalogue
        .add_to_collection(&library.ids(&["Alien"]), rpg)
        .unwrap();
    library
        .files
        .catalogue
        .add_to_collection(&library.ids(&["Cthulhu"]), horror)
        .unwrap();

    let in_rpg = BookQuery {
        collection: Some(rpg),
        ..BookQuery::default()
    };
    assert_eq!(library.titles(in_rpg), ["Alien", "Cthulhu"]);
    let in_horror = BookQuery {
        collection: Some(horror),
        ..BookQuery::default()
    };
    assert_eq!(library.titles(in_horror), ["Cthulhu"]);
}

#[test]
fn filters_combine() {
    let library = TaggedLibrary::new();
    let query = BookQuery {
        text: Some("o".into()),
        tags: vec![library.horror],
        ..BookQuery::default()
    };
    assert_eq!(library.titles(query), ["Borg"]);
}

#[test]
fn books_carry_their_tags_and_collections() {
    let library = TaggedLibrary::new();
    let shelf = library
        .files
        .catalogue
        .create_collection("Shelf", None)
        .unwrap()
        .id;
    library
        .files
        .catalogue
        .add_to_collection(&library.ids(&["Borg"]), shelf)
        .unwrap();
    let borg = library
        .files
        .catalogue
        .book(&library.ids(&["Borg"])[0])
        .unwrap();
    let names: Vec<_> = borg.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(names, ["horror", "scifi"]);
    assert!(borg.collection_ids.contains(&shelf));
}

#[test]
fn missing_query_lists_only_missing_books() {
    let library = TaggedLibrary::new();
    fs::remove_file(library.files.dir.path().join("Dragons.pdf")).unwrap();
    let mut catalogue = library.files.catalogue;
    catalogue.rescan(2).unwrap();
    let missing: Vec<_> = catalogue
        .books(&BookQuery {
            missing: true,
            ..BookQuery::default()
        })
        .unwrap()
        .into_iter()
        .map(|book| book.title)
        .collect();
    assert_eq!(missing, ["Dragons"]);
}
