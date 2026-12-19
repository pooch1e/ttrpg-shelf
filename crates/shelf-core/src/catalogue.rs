//! Catalogue — the SQLite store of library roots and books, plus the rescan
//! that reconciles it with what's on disk. Books are keyed by `file_id`, so a
//! renamed or moved file keeps its reading state, and a file that disappears
//! is marked missing rather than deleted.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, Row, params};
use rusqlite_migration::{M, Migrations};
use serde::Serialize;

use crate::hash::file_id;
use crate::scan::{FoundFile, find_pdfs};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Migration(#[from] rusqlite_migration::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("no book with id {0}")]
    BookNotFound(String),
}

pub type Result<T> = std::result::Result<T, Error>;

const MIGRATIONS: &[M<'static>] = &[M::up(
    "CREATE TABLE roots (
        id       INTEGER PRIMARY KEY,
        path     TEXT    NOT NULL UNIQUE,
        added_at INTEGER NOT NULL
    );
    CREATE TABLE books (
        id             TEXT    PRIMARY KEY,
        root_id        INTEGER REFERENCES roots(id) ON DELETE SET NULL,
        path           TEXT    NOT NULL,
        title          TEXT    NOT NULL,
        size           INTEGER NOT NULL,
        mtime          INTEGER NOT NULL,
        added_at       INTEGER NOT NULL,
        last_opened_at INTEGER,
        last_page      INTEGER,
        missing        INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX books_path ON books(path);",
)];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Root {
    pub id: i64,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    pub size: u64,
    pub added_at: i64,
    pub last_opened_at: Option<i64>,
    pub last_page: Option<u32>,
    pub missing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SortKey {
    Title,
    DateAdded,
    LastOpened,
    Size,
}

impl SortKey {
    fn order_by(self) -> &'static str {
        match self {
            SortKey::Title => "title COLLATE NOCASE ASC",
            SortKey::DateAdded => "added_at DESC, title COLLATE NOCASE ASC",
            SortKey::LastOpened => {
                "last_opened_at IS NULL, last_opened_at DESC, title COLLATE NOCASE ASC"
            }
            SortKey::Size => "size DESC, title COLLATE NOCASE ASC",
        }
    }
}

/// What a rescan changed.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub added: usize,
    pub updated: usize,
    pub missing: usize,
    /// Files found on disk that couldn't be read for hashing.
    pub failed: usize,
    /// Roots that couldn't be read at all (e.g. an unmounted drive).
    pub unreachable_roots: Vec<PathBuf>,
}

pub struct Catalogue {
    conn: Connection,
}

impl Catalogue {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        Migrations::from_slice(MIGRATIONS).to_latest(&mut conn)?;
        Ok(Self { conn })
    }

    /// Adds a library root, or returns the existing one with the same path.
    pub fn add_root(&self, path: &Path, now: i64) -> Result<Root> {
        let path_str = path.to_string_lossy();
        self.conn.execute(
            "INSERT INTO roots (path, added_at) VALUES (?1, ?2) ON CONFLICT(path) DO NOTHING",
            params![path_str, now],
        )?;
        let id = self.conn.query_row(
            "SELECT id FROM roots WHERE path = ?1",
            params![path_str],
            |row| row.get(0),
        )?;
        Ok(Root {
            id,
            path: path.to_path_buf(),
        })
    }

    /// Forgets a root. Its books stay in the catalogue, marked missing, so
    /// their reading state survives if the folder is added back.
    pub fn remove_root(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE books SET missing = 1 WHERE root_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM roots WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn roots(&self) -> Result<Vec<Root>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, path FROM roots ORDER BY path")?;
        let roots = stmt
            .query_map([], |row| {
                Ok(Root {
                    id: row.get(0)?,
                    path: PathBuf::from(row.get::<_, String>(1)?),
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(roots)
    }

    /// Lists books that are currently on disk.
    pub fn books(&self, sort: SortKey) -> Result<Vec<Book>> {
        let sql = format!(
            "SELECT {BOOK_COLUMNS} FROM books WHERE missing = 0 ORDER BY {}",
            sort.order_by()
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let books = stmt
            .query_map([], book_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(books)
    }

    pub fn book(&self, id: &str) -> Result<Book> {
        self.conn
            .query_row(
                &format!("SELECT {BOOK_COLUMNS} FROM books WHERE id = ?1"),
                params![id],
                book_from_row,
            )
            .optional()?
            .ok_or_else(|| Error::BookNotFound(id.to_owned()))
    }

    pub fn mark_opened(&self, id: &str, now: i64) -> Result<()> {
        self.update_book(id, "last_opened_at = ?2", now)
    }

    pub fn set_last_page(&self, id: &str, page: u32) -> Result<()> {
        self.update_book(id, "last_page = ?2", page)
    }

    fn update_book(&self, id: &str, set: &str, value: impl rusqlite::ToSql) -> Result<()> {
        let changed = self.conn.execute(
            &format!("UPDATE books SET {set} WHERE id = ?1"),
            params![id, value],
        )?;
        if changed == 0 {
            return Err(Error::BookNotFound(id.to_owned()));
        }
        Ok(())
    }

    /// Reconciles the catalogue with every root on disk.
    ///
    /// Unchanged files (same path, size and mtime) reuse their stored ID
    /// instead of being re-hashed; on a cloud-synced folder, hashing can force
    /// an online-only file to download. Books under an unreachable root are
    /// left alone rather than marked missing, so an unmounted drive doesn't
    /// look like a deleted library.
    ///
    /// Walking and hashing happen before the write transaction opens, so other
    /// connections can keep saving reading progress during a long scan.
    pub fn rescan(&mut self, now: i64) -> Result<ScanReport> {
        let mut report = ScanReport::default();
        let mut seen: HashSet<String> = HashSet::new();
        let mut scanned_roots: Vec<i64> = Vec::new();
        let mut identified: Vec<(i64, FoundFile, String)> = Vec::new();

        for root in self.roots()? {
            let Ok(found) = find_pdfs(&root.path) else {
                report.unreachable_roots.push(root.path);
                continue;
            };
            scanned_roots.push(root.id);
            for file in found {
                match identify(&self.conn, &file)? {
                    Some(id) if seen.insert(id.clone()) => identified.push((root.id, file, id)),
                    Some(_) => {}
                    None => report.failed += 1,
                }
            }
        }

        let tx = self.conn.transaction()?;
        for (root_id, file, id) in identified {
            let title = title_from_path(&file.path);
            let path_str = file.path.to_string_lossy();
            let size = file.size as i64;
            let changed = tx.execute(
                    "UPDATE books
                     SET root_id = ?2, path = ?3, title = ?4, size = ?5, mtime = ?6, missing = 0
                     WHERE id = ?1
                       AND (root_id IS NOT ?2 OR path != ?3 OR size != ?5 OR mtime != ?6 OR missing != 0)",
                    params![id, root_id, path_str, title, size, file.mtime],
                )?;
            if changed > 0 {
                report.updated += 1;
                continue;
            }
            let inserted = tx.execute(
                "INSERT INTO books (id, root_id, path, title, size, mtime, added_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT(id) DO NOTHING",
                params![id, root_id, path_str, title, size, file.mtime, now],
            )?;
            report.added += inserted;
        }

        {
            let mut stmt = tx.prepare("SELECT id FROM books WHERE missing = 0 AND root_id = ?1")?;
            let mut mark = tx.prepare("UPDATE books SET missing = 1 WHERE id = ?1")?;
            for root_id in &scanned_roots {
                let ids: Vec<String> = stmt
                    .query_map(params![root_id], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                for id in ids.iter().filter(|id| !seen.contains(*id)) {
                    mark.execute(params![id])?;
                    report.missing += 1;
                }
            }
        }

        tx.commit()?;
        Ok(report)
    }

    /// The on-disk path of a book that is currently present.
    pub fn book_path(&self, id: &str) -> Result<PathBuf> {
        self.conn
            .query_row(
                "SELECT path FROM books WHERE id = ?1 AND missing = 0",
                params![id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
            .map(PathBuf::from)
            .ok_or_else(|| Error::BookNotFound(id.to_owned()))
    }
}

const BOOK_COLUMNS: &str = "id, path, title, size, added_at, last_opened_at, last_page, missing";

fn book_from_row(row: &Row) -> rusqlite::Result<Book> {
    Ok(Book {
        id: row.get(0)?,
        path: PathBuf::from(row.get::<_, String>(1)?),
        title: row.get(2)?,
        size: row.get::<_, i64>(3)? as u64,
        added_at: row.get(4)?,
        last_opened_at: row.get(5)?,
        last_page: row.get(6)?,
        missing: row.get(7)?,
    })
}

/// Returns the file's ID, reusing the stored one when nothing about the file
/// has changed, or `None` if the file couldn't be read.
fn identify(conn: &Connection, file: &FoundFile) -> Result<Option<String>> {
    let cached: Option<String> = conn
        .query_row(
            "SELECT id FROM books WHERE path = ?1 AND size = ?2 AND mtime = ?3",
            params![file.path.to_string_lossy(), file.size as i64, file.mtime],
            |row| row.get(0),
        )
        .optional()?;
    if cached.is_some() {
        return Ok(cached);
    }
    Ok(file_id(&file.path).ok())
}

fn title_from_path(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    struct Fixture {
        dir: TempDir,
        cat: Catalogue,
    }

    impl Fixture {
        fn new() -> Self {
            let dir = TempDir::new().unwrap();
            let cat = Catalogue::open_in_memory().unwrap();
            cat.add_root(dir.path(), 0).unwrap();
            Self { dir, cat }
        }

        fn write(&self, rel: &str, bytes: &[u8]) -> PathBuf {
            let path = self.dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, bytes).unwrap();
            path
        }

        fn titles(&self, sort: SortKey) -> Vec<String> {
            self.cat
                .books(sort)
                .unwrap()
                .into_iter()
                .map(|b| b.title)
                .collect()
        }
    }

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
                .books(SortKey::Title)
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
        let id = fx.cat.books(SortKey::Title).unwrap()[0].id.clone();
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
        let id = fx.cat.books(SortKey::Title).unwrap()[0].id.clone();

        fs::remove_file(&path).unwrap();
        assert_eq!(fx.cat.rescan(2).unwrap().missing, 1);
        assert!(fx.cat.books(SortKey::Title).unwrap().is_empty());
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
        assert_eq!(fx.cat.books(SortKey::Title).unwrap().len(), 1);
    }

    #[test]
    fn duplicate_files_are_catalogued_once() {
        let mut fx = Fixture::new();
        fx.write("a.pdf", b"same");
        fx.write("copy/a.pdf", b"same");
        assert_eq!(fx.cat.rescan(1).unwrap().added, 1);
        assert_eq!(fx.cat.rescan(2).unwrap().updated, 0);
    }

    #[test]
    fn sorts_by_each_key() {
        let mut fx = Fixture::new();
        fx.write("b.pdf", b"bb");
        fx.write("A.pdf", b"a");
        fx.cat.rescan(1).unwrap();
        fx.write("c.pdf", b"ccc");
        fx.cat.rescan(2).unwrap();

        assert_eq!(fx.titles(SortKey::Title), ["A", "b", "c"]);
        assert_eq!(fx.titles(SortKey::Size), ["c", "b", "A"]);
        assert_eq!(fx.titles(SortKey::DateAdded), ["c", "A", "b"]);

        let id_of = |title: &str| {
            fx.cat
                .books(SortKey::Title)
                .unwrap()
                .into_iter()
                .find(|b| b.title == title)
                .unwrap()
                .id
        };
        fx.cat.mark_opened(&id_of("b"), 10).unwrap();
        fx.cat.mark_opened(&id_of("c"), 20).unwrap();
        assert_eq!(fx.titles(SortKey::LastOpened), ["c", "b", "A"]);
    }

    #[test]
    fn removing_a_root_hides_its_books_but_keeps_their_state() {
        let mut fx = Fixture::new();
        fx.write("a.pdf", b"a");
        fx.cat.rescan(1).unwrap();
        let id = fx.cat.books(SortKey::Title).unwrap()[0].id.clone();
        fx.cat.set_last_page(&id, 7).unwrap();

        let root = fx.cat.roots().unwrap()[0].id;
        fx.cat.remove_root(root).unwrap();
        assert!(fx.cat.roots().unwrap().is_empty());
        assert!(fx.cat.books(SortKey::Title).unwrap().is_empty());

        fx.cat.add_root(fx.dir.path(), 5).unwrap();
        fx.cat.rescan(6).unwrap();
        assert_eq!(fx.cat.book(&id).unwrap().last_page, Some(7));
    }

    #[test]
    fn adding_the_same_root_twice_is_a_no_op() {
        let fx = Fixture::new();
        let again = fx.cat.add_root(fx.dir.path(), 9).unwrap();
        assert_eq!(fx.cat.roots().unwrap(), [again]);
    }

    #[test]
    fn unknown_ids_are_book_not_found() {
        let fx = Fixture::new();
        assert!(matches!(fx.cat.book("nope"), Err(Error::BookNotFound(_))));
        assert!(matches!(
            fx.cat.set_last_page("nope", 1),
            Err(Error::BookNotFound(_))
        ));
        assert!(matches!(
            fx.cat.book_path("nope"),
            Err(Error::BookNotFound(_))
        ));
    }

    #[test]
    fn book_path_points_at_the_file() {
        let mut fx = Fixture::new();
        let path = fx.write("a.pdf", b"a");
        fx.cat.rescan(1).unwrap();
        let id = fx.cat.books(SortKey::Title).unwrap()[0].id.clone();
        assert_eq!(fx.cat.book_path(&id).unwrap(), path);
    }

    #[test]
    fn persists_across_reopen() {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("shelf.db");
        let lib = dir.path().join("lib");
        fs::create_dir(&lib).unwrap();
        fs::write(lib.join("a.pdf"), b"a").unwrap();
        {
            let mut cat = Catalogue::open(&db).unwrap();
            cat.add_root(&lib, 0).unwrap();
            cat.rescan(1).unwrap();
        }
        let cat = Catalogue::open(&db).unwrap();
        assert_eq!(cat.books(SortKey::Title).unwrap().len(), 1);
    }
}
