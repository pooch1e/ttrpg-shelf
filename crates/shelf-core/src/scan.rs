//! Folder scanner — walks a library root and lists every PDF beneath it,
//! skipping hidden files and folders and never following symlinks (so a
//! link back up the tree can't make the walk loop forever).

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use walkdir::{DirEntry, WalkDir};

/// A PDF found on disk, before it has been hashed or catalogued.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    pub path: PathBuf,
    pub size: u64,
    /// Modification time in whole seconds since the Unix epoch.
    pub mtime: i64,
}

/// Lists every `.pdf` (any letter case) under `root`, sorted by path.
///
/// Fails only if `root` itself can't be read. Unreadable entries deeper in the
/// tree are skipped, because one bad folder on a synced drive shouldn't hide
/// the rest of the library.
pub fn find_pdfs(root: &Path) -> io::Result<Vec<FoundFile>> {
    if !std::fs::metadata(root)?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            format!("{} is not a folder", root.display()),
        ));
    }

    let mut found: Vec<FoundFile> = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| entry.depth() == 0 || !is_hidden(entry))
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file() && has_pdf_extension(entry.path()))
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            Some(FoundFile {
                path: entry.into_path(),
                size: meta.len(),
                mtime,
            })
        })
        .collect();

    found.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(found)
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}

fn has_pdf_extension(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn touch(root: &Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn names(found: &[FoundFile], root: &Path) -> Vec<String> {
        found
            .iter()
            .map(|f| {
                f.path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    #[test]
    fn finds_pdfs_recursively_in_path_order() {
        let dir = TempDir::new().unwrap();
        touch(dir.path(), "b.pdf", b"b");
        touch(dir.path(), "Mothership/Core.pdf", b"core");
        touch(dir.path(), "a.pdf", b"a");
        let found = find_pdfs(dir.path()).unwrap();
        assert_eq!(
            names(&found, dir.path()),
            ["Mothership/Core.pdf", "a.pdf", "b.pdf"]
        );
    }

    #[test]
    fn extension_match_ignores_case() {
        let dir = TempDir::new().unwrap();
        touch(dir.path(), "LOUD.PDF", b"x");
        touch(dir.path(), "Mixed.Pdf", b"x");
        assert_eq!(find_pdfs(dir.path()).unwrap().len(), 2);
    }

    #[test]
    fn skips_non_pdfs_and_hidden_entries() {
        let dir = TempDir::new().unwrap();
        touch(dir.path(), "notes.txt", b"x");
        touch(dir.path(), "pdf", b"x");
        touch(dir.path(), ".hidden.pdf", b"x");
        touch(dir.path(), ".trash/old.pdf", b"x");
        touch(dir.path(), "keep.pdf", b"x");
        assert_eq!(
            names(&find_pdfs(dir.path()).unwrap(), dir.path()),
            ["keep.pdf"]
        );
    }

    #[test]
    fn a_hidden_root_is_still_scanned() {
        let dir = TempDir::new().unwrap();
        let root = dir.path().join(".library");
        touch(&root, "book.pdf", b"x");
        assert_eq!(find_pdfs(&root).unwrap().len(), 1);
    }

    #[test]
    fn records_size() {
        let dir = TempDir::new().unwrap();
        touch(dir.path(), "book.pdf", b"12345");
        assert_eq!(find_pdfs(dir.path()).unwrap()[0].size, 5);
    }

    #[test]
    fn missing_root_is_an_error() {
        let dir = TempDir::new().unwrap();
        assert!(find_pdfs(&dir.path().join("gone")).is_err());
    }

    #[test]
    fn a_file_as_root_is_an_error() {
        let dir = TempDir::new().unwrap();
        touch(dir.path(), "book.pdf", b"x");
        assert!(find_pdfs(&dir.path().join("book.pdf")).is_err());
    }
}
