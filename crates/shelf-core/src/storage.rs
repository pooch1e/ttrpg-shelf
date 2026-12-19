//! Ranged file reads — what lets the reader pull only the bytes pdf.js asks
//! for from a 300 MB book instead of loading the whole file.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Reads up to `len` bytes starting at `offset`. The result is shorter than
/// `len` only when the file ends first, and empty if `offset` is past the end.
pub fn read_range(path: &Path, offset: u64, len: usize) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut buf = Vec::with_capacity(len);
    file.take(len as u64).read_to_end(&mut buf)?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn ten_bytes() -> (TempDir, std::path::PathBuf) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("book.pdf");
        std::fs::write(&path, b"0123456789").unwrap();
        (dir, path)
    }

    #[test]
    fn reads_only_the_requested_bytes() {
        let (_dir, path) = ten_bytes();
        assert_eq!(read_range(&path, 2, 4).unwrap(), b"2345");
    }

    #[test]
    fn stops_at_the_end_of_the_file() {
        let (_dir, path) = ten_bytes();
        assert_eq!(read_range(&path, 8, 100).unwrap(), b"89");
    }

    #[test]
    fn offset_past_the_end_is_empty() {
        let (_dir, path) = ten_bytes();
        assert!(read_range(&path, 50, 4).unwrap().is_empty());
    }

    #[test]
    fn missing_file_is_an_error() {
        let dir = TempDir::new().unwrap();
        assert!(read_range(&dir.path().join("nope.pdf"), 0, 1).is_err());
    }
}
