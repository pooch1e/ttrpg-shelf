//! A temporary library folder with its own catalogue, for tests that scan files.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::{BookQuery, Catalogue, Collection, SortKey};

pub struct TestLibrary {
    pub dir: TempDir,
    pub catalogue: Catalogue,
}

impl TestLibrary {
    pub fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let catalogue = Catalogue::open_in_memory().unwrap();
        catalogue.add_root(dir.path(), 0).unwrap();
        Self { dir, catalogue }
    }

    pub fn write(&self, relative_path: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(relative_path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    pub fn titles(&self, sort: SortKey) -> Vec<String> {
        self.catalogue
            .books(&BookQuery::sorted(sort))
            .unwrap()
            .into_iter()
            .map(|book| book.title)
            .collect()
    }
}

pub fn library(files: &[&str]) -> (TempDir, Catalogue) {
    let dir = TempDir::new().unwrap();
    for rel in files {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, rel).unwrap();
    }
    let mut cat = Catalogue::open_in_memory().unwrap();
    cat.add_root(dir.path(), 0).unwrap();
    cat.rescan(1).unwrap();
    (dir, cat)
}

pub fn by_name<'a>(all: &'a [Collection], name: &str) -> &'a Collection {
    all.iter().find(|c| c.name == name).unwrap()
}

pub fn id_of(cat: &Catalogue, title: &str) -> String {
    cat.books(&BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|b| b.title == title)
        .unwrap()
        .id
}

pub fn root_name(dir: &TempDir) -> String {
    dir.path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned()
}
