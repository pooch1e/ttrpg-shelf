//! Notes — Markdown text that belongs to a campaign, or to one of its sessions.

use rusqlite::types::Value;
use rusqlite::{OptionalExtension, Row, params, params_from_iter};
use serde::{Deserialize, Serialize};

use super::campaigns::found;
use super::{Catalogue, Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: i64,
    pub campaign_id: i64,
    /// `None` when the note belongs to the campaign as a whole.
    pub session_id: Option<i64>,
    pub title: String,
    pub body: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteQuery {
    pub campaign: i64,
    /// Only notes from this session.
    pub session: Option<i64>,
    /// Case-insensitive substring of the title or body.
    pub text: Option<String>,
}

impl NoteQuery {
    pub fn campaign(campaign: i64) -> Self {
        Self {
            campaign,
            session: None,
            text: None,
        }
    }
}

const NOTE_COLUMNS: &str = "id, campaign_id, session_id, title, body, updated_at";

impl Catalogue {
    /// The matching notes, newest edit first.
    pub fn notes(&self, query: &NoteQuery) -> Result<Vec<Note>> {
        let mut sql = format!("SELECT {NOTE_COLUMNS} FROM notes WHERE campaign_id = ?");
        let mut values = vec![Value::from(query.campaign)];
        if let Some(session) = query.session {
            sql.push_str(" AND session_id = ?");
            values.push(Value::from(session));
        }
        if let Some(text) = query
            .text
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        {
            // The newline keeps a match from spanning the title and the body.
            sql.push_str(" AND instr(lower(title || char(10) || body), lower(?)) > 0");
            values.push(Value::from(text.to_owned()));
        }
        sql.push_str(" ORDER BY updated_at DESC, id DESC");
        let mut stmt = self.conn.prepare(&sql)?;
        let notes = stmt
            .query_map(params_from_iter(values), note_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(notes)
    }

    pub fn note(&self, id: i64) -> Result<Note> {
        self.conn
            .query_row(
                &format!("SELECT {NOTE_COLUMNS} FROM notes WHERE id = ?1"),
                params![id],
                note_from_row,
            )
            .optional()?
            .ok_or(Error::NoteNotFound(id))
    }

    /// Creates an empty note, ready to be written in.
    pub fn create_note(&self, campaign: i64, session: Option<i64>, now: i64) -> Result<Note> {
        self.ensure_campaign_exists(campaign)?;
        self.ensure_session_in(session, campaign)?;
        self.conn.execute(
            "INSERT INTO notes (campaign_id, session_id, title, body, updated_at)
             VALUES (?1, ?2, '', '', ?3)",
            params![campaign, session, now],
        )?;
        self.note(self.conn.last_insert_rowid())
    }

    pub fn update_note(&self, id: i64, title: &str, body: &str, now: i64) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE notes SET title = ?2, body = ?3, updated_at = ?4 WHERE id = ?1",
            params![id, title, body, now],
        )?;
        found(changed, Error::NoteNotFound(id))
    }

    /// Moves a note to another session of its campaign, or to the campaign
    /// itself with `None`. This isn't an edit, so the note keeps its place in
    /// the list.
    pub fn move_note(&self, id: i64, session: Option<i64>) -> Result<()> {
        self.ensure_session_in(session, self.note(id)?.campaign_id)?;
        self.conn.execute(
            "UPDATE notes SET session_id = ?2 WHERE id = ?1",
            params![id, session],
        )?;
        Ok(())
    }

    pub fn delete_note(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        found(deleted, Error::NoteNotFound(id))
    }

    /// A note's session must be one of its own campaign's.
    fn ensure_session_in(&self, session: Option<i64>, campaign: i64) -> Result<()> {
        let Some(session) = session else {
            return Ok(());
        };
        self.conn
            .query_row(
                "SELECT 1 FROM sessions WHERE id = ?1 AND campaign_id = ?2",
                params![session, campaign],
                |_| Ok(()),
            )
            .optional()?
            .ok_or(Error::SessionNotFound(session))
    }
}

fn note_from_row(row: &Row) -> rusqlite::Result<Note> {
    Ok(Note {
        id: row.get(0)?,
        campaign_id: row.get(1)?,
        session_id: row.get(2)?,
        title: row.get(3)?,
        body: row.get(4)?,
        updated_at: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::SessionDetails;

    fn campaign_with_session(cat: &Catalogue) -> (i64, i64) {
        let campaign = cat.create_campaign("c").unwrap();
        let details = SessionDetails {
            number: 1,
            date: "2026-12-01".into(),
            title: String::new(),
        };
        (campaign, cat.create_session(campaign, &details).unwrap())
    }

    fn ids(cat: &Catalogue, query: &NoteQuery) -> Vec<i64> {
        cat.notes(query)
            .unwrap()
            .into_iter()
            .map(|n| n.id)
            .collect()
    }

    #[test]
    fn lists_newest_edit_first() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let a = cat.create_note(campaign, None, 1).unwrap().id;
        let b = cat.create_note(campaign, None, 2).unwrap().id;
        assert_eq!(ids(&cat, &NoteQuery::campaign(campaign)), [b, a]);
        cat.update_note(a, "Title", "Body", 3).unwrap();
        assert_eq!(ids(&cat, &NoteQuery::campaign(campaign)), [a, b]);
        let note = cat.note(a).unwrap();
        assert_eq!((note.title.as_str(), note.body.as_str()), ("Title", "Body"));
    }

    #[test]
    fn filters_by_session_and_by_text_in_title_or_body() {
        let cat = Catalogue::open_in_memory().unwrap();
        let (campaign, session) = campaign_with_session(&cat);
        let a = cat.create_note(campaign, Some(session), 1).unwrap().id;
        let b = cat.create_note(campaign, None, 2).unwrap().id;
        cat.update_note(a, "The Vault", "100% gold", 1).unwrap();
        cat.update_note(b, "Tavern", "Behind the vault", 2).unwrap();

        let search = |session, text: &str| {
            ids(
                &cat,
                &NoteQuery {
                    campaign,
                    session,
                    text: Some(text.into()),
                },
            )
        };
        assert_eq!(search(None, " VAULT "), [b, a]);
        assert_eq!(search(Some(session), "vault"), [a]);
        // Not a wildcard, and no match across the title and body.
        assert_eq!(search(None, "%"), [a]);
        assert!(search(None, "vault100").is_empty());
        assert_eq!(search(None, "  "), [b, a]);
    }

    #[test]
    fn a_note_moves_only_within_its_campaign() {
        let cat = Catalogue::open_in_memory().unwrap();
        let (campaign, session) = campaign_with_session(&cat);
        let (_, elsewhere) = campaign_with_session(&cat);
        let note = cat.create_note(campaign, None, 1).unwrap().id;
        cat.move_note(note, Some(session)).unwrap();
        assert_eq!(cat.note(note).unwrap().session_id, Some(session));
        assert!(matches!(
            cat.move_note(note, Some(elsewhere)),
            Err(Error::SessionNotFound(_))
        ));
        assert!(matches!(
            cat.create_note(campaign, Some(elsewhere), 1),
            Err(Error::SessionNotFound(_))
        ));
        cat.move_note(note, None).unwrap();
        assert_eq!(cat.note(note).unwrap().session_id, None);
    }

    #[test]
    fn a_deleted_note_is_gone() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let note = cat.create_note(campaign, None, 1).unwrap().id;
        cat.delete_note(note).unwrap();
        for result in [
            cat.delete_note(note),
            cat.update_note(note, "", "", 1),
            cat.move_note(note, None),
        ] {
            assert!(matches!(result, Err(Error::NoteNotFound(_))));
        }
    }
}
