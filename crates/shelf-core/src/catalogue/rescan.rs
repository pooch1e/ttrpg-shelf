//! Rescanning — reconciles the catalogue with what's on disk. Books are keyed
//! by `file_id`, so a renamed or moved file keeps its reading state, and a file
//! that disappears is marked missing rather than deleted.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use super::folder_tree::{FolderTree, build_folder_tree};
use super::{Catalogue, Result};
use crate::hash::file_id;
use crate::scan::{FoundFile, find_pdfs};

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

impl Catalogue {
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
    ///
    /// The first successful scan of a root also mirrors its folders as a
    /// collection tree (see `build_folder_tree`).
    pub fn rescan(&mut self, now: i64) -> Result<ScanReport> {
        let mut report = ScanReport::default();
        let mut seen: HashSet<String> = HashSet::new();
        let mut scanned_roots: Vec<i64> = Vec::new();
        let mut identified: Vec<(i64, FoundFile, String)> = Vec::new();
        let mut trees_to_build: Vec<FolderTree> = Vec::new();

        let pending_trees: HashSet<i64> = self
            .conn
            .prepare("SELECT id FROM roots WHERE tree_built_at IS NULL")?
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;

        for root in self.roots()? {
            let Ok(found) = find_pdfs(&root.path) else {
                report.unreachable_roots.push(root.path);
                continue;
            };
            scanned_roots.push(root.id);
            let mut tree = pending_trees.contains(&root.id).then(|| FolderTree {
                root_id: root.id,
                root_path: root.path.clone(),
                placements: Vec::new(),
            });
            for file in found {
                let Some(id) = identify(&self.conn, &file)? else {
                    report.failed += 1;
                    continue;
                };
                // Duplicate copies are catalogued once, but every folder holding
                // a copy still gets the book in its collection.
                if let (Some(tree), Some(folder)) = (tree.as_mut(), file.path.parent()) {
                    tree.placements.push((folder.to_path_buf(), id.clone()));
                }
                if seen.insert(id.clone()) {
                    identified.push((root.id, file, id));
                }
            }
            trees_to_build.extend(tree);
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

        for tree in &trees_to_build {
            build_folder_tree(&tx, tree, now)?;
        }

        tx.commit()?;
        Ok(report)
    }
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
mod tests;
