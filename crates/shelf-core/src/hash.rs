//! File identity — computes a stable ID for a PDF from its size plus a hash of
//! its first and last megabyte, so tags survive renames and moves without
//! reading 300 MB files end to end.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Bytes read from each end of a file.
pub const CHUNK: u64 = 1024 * 1024;

/// Returns the file's ID as 64 lowercase hex characters (a BLAKE3 digest).
///
/// The digest covers, in order:
/// 1. the file size as 8 little-endian bytes (`u64::to_le_bytes`),
/// 2. if the file is at most `2 * CHUNK` bytes: the whole file,
///    otherwise: the first `CHUNK` bytes, then the last `CHUNK` bytes.
pub fn file_id(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();

    let mut hasher = blake3::Hasher::new();
    hasher.update(&size.to_le_bytes());

    if size <= 2 * CHUNK {
        let mut whole = Vec::with_capacity(size as usize);
        file.read_to_end(&mut whole)?;
        hasher.update(&whole);
    } else {
        let mut buf = vec![0u8; CHUNK as usize];
        file.read_exact(&mut buf)?;
        hasher.update(&buf);
        file.seek(SeekFrom::End(-(CHUNK as i64)))?;
        file.read_exact(&mut buf)?;
        hasher.update(&buf);
    }

    Ok(hasher.finalize().to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    const MB: usize = CHUNK as usize;

    fn write(dir: &TempDir, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    fn patterned(len: usize) -> Vec<u8> {
        (0..len).map(|i| (i % 251) as u8).collect()
    }

    #[test]
    fn id_is_64_lowercase_hex_chars() {
        let dir = TempDir::new().unwrap();
        let id = file_id(&write(&dir, "a.pdf", b"hello")).unwrap();
        assert_eq!(id.len(), 64);
        assert!(
            id.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn empty_file_has_an_id() {
        let dir = TempDir::new().unwrap();
        let id = file_id(&write(&dir, "empty.pdf", b"")).unwrap();
        assert_eq!(id.len(), 64);
    }

    #[test]
    fn same_bytes_with_different_names_share_an_id() {
        let dir = TempDir::new().unwrap();
        let bytes = patterned(3 * MB);
        let a = file_id(&write(&dir, "Mothership Core.pdf", &bytes)).unwrap();
        let b = file_id(&write(&dir, "mothership-renamed.pdf", &bytes)).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn missing_file_is_a_not_found_error() {
        let dir = TempDir::new().unwrap();
        let err = file_id(&dir.path().join("nope.pdf")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn a_change_in_the_first_byte_changes_the_id() {
        let dir = TempDir::new().unwrap();
        let original = patterned(3 * MB);
        let mut edited = original.clone();
        edited[0] ^= 0xFF;
        let a = file_id(&write(&dir, "a.pdf", &original)).unwrap();
        let b = file_id(&write(&dir, "b.pdf", &edited)).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn a_change_in_the_last_byte_changes_the_id() {
        let dir = TempDir::new().unwrap();
        let original = patterned(3 * MB);
        let mut edited = original.clone();
        *edited.last_mut().unwrap() ^= 0xFF;
        let a = file_id(&write(&dir, "a.pdf", &original)).unwrap();
        let b = file_id(&write(&dir, "b.pdf", &edited)).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn size_is_part_of_the_id_even_when_head_and_tail_match() {
        let dir = TempDir::new().unwrap();
        let a = file_id(&write(&dir, "a.pdf", &vec![0u8; 3 * MB])).unwrap();
        let b = file_id(&write(&dir, "b.pdf", &vec![0u8; 4 * MB])).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn small_files_are_hashed_whole_so_a_middle_change_counts() {
        let dir = TempDir::new().unwrap();
        let original = patterned(MB + MB / 2);
        let mut edited = original.clone();
        edited[MB * 3 / 4] ^= 0xFF;
        let a = file_id(&write(&dir, "a.pdf", &original)).unwrap();
        let b = file_id(&write(&dir, "b.pdf", &edited)).unwrap();
        assert_ne!(a, b);
    }

    /// Documents the accepted trade-off: a large file's middle is never read.
    #[test]
    fn large_files_ignore_a_change_in_the_middle() {
        let dir = TempDir::new().unwrap();
        let original = patterned(5 * MB);
        let mut edited = original.clone();
        edited[5 * MB / 2] ^= 0xFF;
        let a = file_id(&write(&dir, "a.pdf", &original)).unwrap();
        let b = file_id(&write(&dir, "b.pdf", &edited)).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn matches_the_documented_recipe_for_a_large_file() {
        let dir = TempDir::new().unwrap();
        let bytes = patterned(3 * MB);
        let mut hasher = blake3::Hasher::new();
        hasher.update(&(bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes[..MB]);
        hasher.update(&bytes[bytes.len() - MB..]);
        let expected = hasher.finalize().to_hex().to_string();
        assert_eq!(file_id(&write(&dir, "a.pdf", &bytes)).unwrap(), expected);
    }

    #[test]
    fn matches_the_documented_recipe_for_a_small_file() {
        let dir = TempDir::new().unwrap();
        let bytes = patterned(MB + 7);
        let mut hasher = blake3::Hasher::new();
        hasher.update(&(bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
        let expected = hasher.finalize().to_hex().to_string();
        assert_eq!(file_id(&write(&dir, "a.pdf", &bytes)).unwrap(), expected);
    }
}
