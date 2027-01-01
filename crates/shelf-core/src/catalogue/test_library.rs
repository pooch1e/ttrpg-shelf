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

    /// A library that has scanned these files. Each holds its own path, so no two match.
    pub fn with_files(relative_paths: &[&str]) -> Self {
        let mut library = Self::new();
        for relative_path in relative_paths {
            library.write(relative_path, relative_path.as_bytes());
        }
        library.catalogue.rescan(1).unwrap();
        library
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

pub fn by_name<'a>(collections: &'a [Collection], name: &str) -> &'a Collection {
    collections
        .iter()
        .find(|collection| collection.name == name)
        .unwrap()
}

pub fn id_of(catalogue: &Catalogue, title: &str) -> String {
    catalogue
        .books(&BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|book| book.title == title)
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
