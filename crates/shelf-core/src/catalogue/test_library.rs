//! A temporary library folder with its own catalogue, for tests that scan files.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::{BookQuery, Catalogue, SortKey};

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
