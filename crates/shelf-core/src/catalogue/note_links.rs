//! Note links — which session and character a note belongs to. Both are
//! optional, and both must be from the note's own campaign.

use rusqlite::params;

use super::{Catalogue, Error, Result};

impl Catalogue {
    /// Sets which session and character of its campaign a note belongs to. This
    /// isn't an edit, so the note keeps its place in the list. A recap is only the
    /// recap of its own session, so moving it to another makes it an ordinary note.
    pub fn move_note(&self, id: i64, session: Option<i64>, character: Option<i64>) -> Result<()> {
        self.ensure_links_in(self.note(id)?.campaign_id, session, character)?;
        self.conn.execute(
            "UPDATE notes SET
                 recap_for = CASE WHEN session_id IS ?2 THEN recap_for END,
                 session_id = ?2, character_id = ?3
             WHERE id = ?1",
            params![id, session, character],
        )?;
        Ok(())
    }

    /// A note's session and character must belong to its own campaign.
    pub(super) fn ensure_links_in(
        &self,
        campaign: i64,
        session: Option<i64>,
        character: Option<i64>,
    ) -> Result<()> {
        let belongs = |table: &str, id: i64| -> rusqlite::Result<bool> {
            self.conn.query_row(
                &format!(
                    "SELECT EXISTS (SELECT 1 FROM {table} WHERE id = ?1 AND campaign_id = ?2)"
                ),
                params![id, campaign],
                |row| row.get(0),
            )
        };
        if let Some(id) = session
            && !belongs("sessions", id)?
        {
            return Err(Error::SessionNotFound(id));
        }
        if let Some(id) = character
            && !belongs("characters", id)?
        {
            return Err(Error::CharacterNotFound(id));
        }
        Ok(())
    }
}
