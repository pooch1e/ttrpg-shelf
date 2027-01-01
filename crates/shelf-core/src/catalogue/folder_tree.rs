//! Folder trees — turns a root's folders into collections on its first scan.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};

use super::Result;

/// The folders of a root seen during its first scan, waiting to become
/// collections.
pub(super) struct FolderTree {
    pub root_id: i64,
    pub root_path: PathBuf,
    /// Each book's containing folder.
    pub placements: Vec<(PathBuf, String)>,
}

/// Mirrors a root's folder structure as collections: the root becomes a
/// top-level collection named after its folder, with each subfolder that holds
/// PDFs nested beneath it, and every book placed in its own folder's
/// collection. This runs once per root and only ever writes to the catalogue;
/// later changes on either side are not synced.
///
/// Collections are matched by their source folder, so removing a root and
/// adding it back reuses the existing tree instead of duplicating it. A root
/// with no PDFs yet stays pending, so its tree is built once books appear.
pub(super) fn build_folder_tree(conn: &Connection, tree: &FolderTree, now: i64) -> Result<()> {
    if tree.placements.is_empty() {
        return Ok(());
    }
    for (folder, book_id) in &tree.placements {
        let Ok(relative) = folder.strip_prefix(&tree.root_path) else {
            continue;
        };
        let mut current = ensure_folder_collection(conn, None, &tree.root_path)?;
        let mut path = tree.root_path.clone();
        for part in relative.components() {
            path.push(part);
            current = ensure_folder_collection(conn, Some(current), &path)?;
        }
        conn.execute(
            "INSERT OR IGNORE INTO book_collections (book_id, collection_id) VALUES (?1, ?2)",
            params![book_id, current],
        )?;
    }
    conn.execute(
        "UPDATE roots SET tree_built_at = ?2 WHERE id = ?1",
        params![tree.root_id, now],
    )?;
    Ok(())
}

fn ensure_folder_collection(conn: &Connection, parent: Option<i64>, folder: &Path) -> Result<i64> {
    let source = folder.to_string_lossy();
    if let Some(id) = conn
        .query_row(
            "SELECT id FROM collections WHERE source_path = ?1",
            params![source],
            |row| row.get(0),
        )
        .optional()?
    {
        return Ok(id);
    }
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| source.clone().into_owned());
    conn.execute(
        "INSERT INTO collections (parent_id, name, source_path) VALUES (?1, ?2, ?3)",
        params![parent, name, source],
    )?;
    Ok(conn.last_insert_rowid())
}

#[cfg(test)]
mod tests;
