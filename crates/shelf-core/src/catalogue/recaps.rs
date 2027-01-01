//! Recaps — a draft for each session while it's being edited, and the two notes
//! it becomes when it's saved.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::{Catalogue, Error, RecapAudience, Result, ensure_row_changed, json_column};
use crate::assistant::Ending;

/// A recap nobody has saved as notes yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecapDraft {
    pub players: String,
    pub gm: String,
    /// How the assistant's writing ended, in case some is missing.
    pub ending: Ending,
}

impl Catalogue {
    pub fn recap_draft(&self, session: i64) -> Result<Option<RecapDraft>> {
        let draft = self
            .conn
            .query_row(
                "SELECT players, gm, ending FROM recap_drafts WHERE session_id = ?1",
                params![session],
                |row| {
                    Ok(RecapDraft {
                        players: row.get(0)?,
                        gm: row.get(1)?,
                        ending: json_column(row, 2)?,
                    })
                },
            )
            .optional()?;
        Ok(draft)
    }

    /// Saves a draft in place of any other for that session.
    pub fn save_recap_draft(&self, session: i64, draft: &RecapDraft) -> Result<()> {
        self.ensure_session_exists(session)?;
        self.conn.execute(
            "REPLACE INTO recap_drafts (session_id, players, gm, ending) VALUES (?1, ?2, ?3, ?4)",
            params![
                session,
                draft.players,
                draft.gm,
                serde_json::to_string(&draft.ending)?
            ],
        )?;
        Ok(())
    }

    pub fn delete_recap_draft(&self, session: i64) -> Result<()> {
        let deleted = self.conn.execute(
            "DELETE FROM recap_drafts WHERE session_id = ?1",
            params![session],
        )?;
        ensure_row_changed(deleted, Error::NoRecapDraft)
    }

    /// Whether a recap of this session has been saved as a note.
    pub fn has_recap(&self, session: i64) -> Result<bool> {
        let has_recap = self.conn.query_row(
            "SELECT EXISTS (
                 SELECT 1 FROM notes WHERE session_id = ?1 AND recap_for IS NOT NULL
             )",
            params![session],
            |row| row.get(0),
        )?;
        Ok(has_recap)
    }

    /// Turns the session's draft into a note for each audience, in place of any
    /// saved before. An empty part is skipped, and leaves an older note alone.
    pub fn save_recap(&mut self, session: i64, now: i64) -> Result<()> {
        let draft = self.recap_draft(session)?.ok_or(Error::NoRecapDraft)?;
        let tx = self.conn.transaction()?;
        for (audience, readers, body) in [
            (RecapAudience::Players, "players", draft.players.trim()),
            (RecapAudience::Gm, "the GM", draft.gm.trim()),
        ] {
            if body.is_empty() {
                continue;
            }
            tx.execute(
                "INSERT INTO notes (campaign_id, session_id, recap_for, title, body, updated_at)
                 SELECT campaign_id, id, ?2, 'Session ' || number || ' recap for ' || ?3, ?4, ?5
                 FROM sessions WHERE id = ?1
                 ON CONFLICT (session_id, recap_for) WHERE recap_for IS NOT NULL
                 DO UPDATE SET body = excluded.body, updated_at = excluded.updated_at",
                params![session, audience.as_sql(), readers, body, now],
            )?;
        }
        tx.execute(
            "DELETE FROM recap_drafts WHERE session_id = ?1",
            params![session],
        )?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
