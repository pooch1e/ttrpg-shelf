//! Sessions — the times a campaign was played. Deleting one keeps its notes,
//! which then belong to the campaign as a whole.

use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use super::{Catalogue, Error, Result, ensure_row_changed};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: i64,
    pub campaign_id: i64,
    #[serde(flatten)]
    pub details: SessionDetails,
    /// A transcript or an unsaved recap, which would go if this were deleted.
    pub has_recap_material: bool,
}

/// The parts of a session people fill in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDetails {
    /// Not unique, so sessions can be renumbered in any order.
    pub number: i64,
    /// The day it was played, as `YYYY-MM-DD`.
    pub date: String,
    /// Empty when the session has no title.
    pub title: String,
}

impl Catalogue {
    /// A campaign's sessions, latest first.
    pub fn sessions(&self, campaign: i64) -> Result<Vec<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, campaign_id, number, date, title,
                    EXISTS (SELECT 1 FROM transcripts WHERE session_id = sessions.id)
                    OR EXISTS (SELECT 1 FROM recap_drafts WHERE session_id = sessions.id)
             FROM sessions
             WHERE campaign_id = ?1 ORDER BY number DESC, date DESC, id DESC",
        )?;
        let sessions = stmt
            .query_map(params![campaign], session_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(sessions)
    }

    /// Adds a session and returns its id.
    pub fn create_session(&self, campaign: i64, details: &SessionDetails) -> Result<i64> {
        self.ensure_campaign_exists(campaign)?;
        self.ensure_date(&details.date)?;
        self.conn.execute(
            "INSERT INTO sessions (campaign_id, number, date, title) VALUES (?1, ?2, ?3, ?4)",
            params![campaign, details.number, details.date, details.title.trim()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_session(&self, id: i64, details: &SessionDetails) -> Result<()> {
        self.ensure_date(&details.date)?;
        let changed = self.conn.execute(
            "UPDATE sessions SET number = ?2, date = ?3, title = ?4 WHERE id = ?1",
            params![id, details.number, details.date, details.title.trim()],
        )?;
        ensure_row_changed(changed, Error::SessionNotFound(id))
    }

    /// Deletes a session. Its notes stay, and belong to the campaign instead.
    pub fn delete_session(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
        ensure_row_changed(deleted, Error::SessionNotFound(id))
    }

    pub(super) fn ensure_session_exists(&self, id: i64) -> Result<()> {
        self.conn
            .query_row("SELECT 1 FROM sessions WHERE id = ?1", params![id], |_| {
                Ok(())
            })
            .optional()?
            .ok_or(Error::SessionNotFound(id))
    }

    /// SQLite turns a day that doesn't exist, such as 30 February, into one
    /// that does, so a real date is one it leaves unchanged.
    fn ensure_date(&self, date: &str) -> Result<()> {
        let real: bool = self
            .conn
            .query_row("SELECT date(?1) IS ?1", params![date], |row| row.get(0))?;
        if real {
            Ok(())
        } else {
            Err(Error::InvalidDate)
        }
    }
}

fn session_from_row(row: &Row) -> rusqlite::Result<Session> {
    Ok(Session {
        id: row.get(0)?,
        campaign_id: row.get(1)?,
        details: SessionDetails {
            number: row.get(2)?,
            date: row.get(3)?,
            title: row.get(4)?,
        },
        has_recap_material: row.get(5)?,
    })
}

#[cfg(test)]
mod tests;
