//! A temporary library folder with its own catalogue, for tests that scan files.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::{BookQuery, Catalogue, SortKey};

pub struct Fixture {
    pub dir: TempDir,
    pub cat: Catalogue,
}

impl Fixture {
    pub fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let cat = Catalogue::open_in_memory().unwrap();
        cat.add_root(dir.path(), 0).unwrap();
        Self { dir, cat }
    }

    pub fn write(&self, rel: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    pub fn titles(&self, sort: SortKey) -> Vec<String> {
        self.cat
            .books(&BookQuery::sorted(sort))
            .unwrap()
            .into_iter()
            .map(|b| b.title)
            .collect()
    }
}
