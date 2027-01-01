//! Checks shared by every kind of record: that a name is usable, and that an
//! edit found something to change.

use super::{Error, Result};

/// Trims a user-supplied name, rejecting one that is empty.
pub(super) fn clean_name(name: &str) -> Result<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(Error::EmptyName);
    }
    Ok(trimmed)
}

/// Turns "no rows changed" into the error for a missing record.
pub(super) fn ensure_row_changed(changed_rows: usize, missing: Error) -> Result<()> {
    if changed_rows == 0 {
        Err(missing)
    } else {
        Ok(())
    }
}
