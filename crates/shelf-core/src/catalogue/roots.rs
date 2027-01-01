//! Roots — the folders on disk that the library is scanned from.

use std::path::{Path, PathBuf};

use rusqlite::params;
use serde::Serialize;

use super::{Catalogue, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Root {
    pub id: i64,
    pub path: PathBuf,
}

impl Catalogue {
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
}

#[cfg(test)]
mod tests;
