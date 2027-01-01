//! Campaigns and their sessions — what notes, and later modules, belong to.
//! Deleting a session keeps its notes, which move to the campaign; deleting a
//! campaign takes everything in it.

use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use super::{Catalogue, Error, Result, clean_name};

/// A campaign, with how much would go if it were deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Campaign {
    pub id: i64,
    pub name: String,
    pub session_count: u32,
    pub note_count: u32,
    pub character_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: i64,
    pub campaign_id: i64,
    #[serde(flatten)]
    pub details: SessionDetails,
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
    pub fn campaigns(&self) -> Result<Vec<Campaign>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name,
                    (SELECT COUNT(*) FROM sessions WHERE campaign_id = campaigns.id),
                    (SELECT COUNT(*) FROM notes WHERE campaign_id = campaigns.id),
                    (SELECT COUNT(*) FROM characters WHERE campaign_id = campaigns.id)
             FROM campaigns
             ORDER BY name COLLATE NOCASE, id",
        )?;
        let campaigns = stmt
            .query_map([], |row| {
                Ok(Campaign {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    session_count: row.get(2)?,
                    note_count: row.get(3)?,
                    character_count: row.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(campaigns)
    }

    /// Creates a campaign and returns its id.
    pub fn create_campaign(&self, name: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO campaigns (name) VALUES (?1)",
            params![clean_name(name)?],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn rename_campaign(&self, id: i64, name: &str) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE campaigns SET name = ?2 WHERE id = ?1",
            params![id, clean_name(name)?],
        )?;
        found(changed, Error::CampaignNotFound(id))
    }

    /// Deletes a campaign with its sessions, notes, characters and encounter.
    pub fn delete_campaign(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM campaigns WHERE id = ?1", params![id])?;
        found(deleted, Error::CampaignNotFound(id))
    }

    /// A campaign's sessions, latest first.
    pub fn sessions(&self, campaign: i64) -> Result<Vec<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, campaign_id, number, date, title FROM sessions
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
        found(changed, Error::SessionNotFound(id))
    }

    /// Deletes a session. Its notes stay, and belong to the campaign instead.
    pub fn delete_session(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
        found(deleted, Error::SessionNotFound(id))
    }

    pub(super) fn ensure_campaign_exists(&self, id: i64) -> Result<()> {
        self.conn
            .query_row("SELECT 1 FROM campaigns WHERE id = ?1", params![id], |_| {
                Ok(())
            })
            .optional()?
            .ok_or(Error::CampaignNotFound(id))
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

/// Turns "no rows changed" into the error for a missing record.
pub(super) fn found(changed: usize, missing: Error) -> Result<()> {
    if changed == 0 { Err(missing) } else { Ok(()) }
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::NoteQuery;

    fn day(number: i64, date: &str) -> SessionDetails {
        SessionDetails {
            number,
            date: date.into(),
            title: String::new(),
        }
    }

    #[test]
    fn create_rename_and_list_campaigns() {
        let cat = Catalogue::open_in_memory().unwrap();
        let b = cat.create_campaign(" beta ").unwrap();
        cat.create_campaign("Gamma").unwrap();
        cat.rename_campaign(b, "Alpha").unwrap();
        let names: Vec<_> = cat
            .campaigns()
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, ["Alpha", "Gamma"]);
        assert!(matches!(cat.create_campaign("  "), Err(Error::EmptyName)));
        assert!(matches!(
            cat.rename_campaign(99, "x"),
            Err(Error::CampaignNotFound(99))
        ));
    }

    #[test]
    fn sessions_list_latest_first_and_can_be_edited() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let one = cat.create_session(campaign, &day(1, "2026-12-01")).unwrap();
        cat.create_session(campaign, &day(2, "2026-12-08")).unwrap();
        cat.update_session(
            one,
            &SessionDetails {
                number: 3,
                date: "2026-12-15".into(),
                title: " The vault ".into(),
            },
        )
        .unwrap();
        let all = cat.sessions(campaign).unwrap();
        assert_eq!(
            all.iter().map(|s| s.details.number).collect::<Vec<_>>(),
            [3, 2]
        );
        assert_eq!(all[0].details.title, "The vault");
        assert!(matches!(
            cat.create_session(99, &day(1, "2026-12-01")),
            Err(Error::CampaignNotFound(99))
        ));
    }

    #[test]
    fn sessions_need_a_real_date() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        for bad in ["", "soon", "2026-02-30", "2026-1-1", "now"] {
            assert!(
                matches!(
                    cat.create_session(campaign, &day(1, bad)),
                    Err(Error::InvalidDate)
                ),
                "{bad:?} was accepted"
            );
        }
        cat.create_session(campaign, &day(1, "2028-02-29")).unwrap();
    }

    #[test]
    fn deleting_a_session_moves_its_notes_to_the_campaign() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let session = cat.create_session(campaign, &day(1, "2026-12-01")).unwrap();
        let note = cat.create_note(campaign, Some(session), None, 1).unwrap();
        cat.delete_session(session).unwrap();
        assert!(cat.sessions(campaign).unwrap().is_empty());
        let notes = cat.notes(&NoteQuery::campaign(campaign)).unwrap();
        assert_eq!((notes[0].id, notes[0].session_id), (note.id, None));
        assert!(matches!(
            cat.delete_session(session),
            Err(Error::SessionNotFound(_))
        ));
    }

    #[test]
    fn deleting_a_campaign_takes_everything_in_it_and_nothing_else() {
        let cat = Catalogue::open_in_memory().unwrap();
        let doomed = cat.create_campaign("doomed").unwrap();
        let kept = cat.create_campaign("kept").unwrap();
        for campaign in [doomed, kept] {
            let session = cat.create_session(campaign, &day(1, "2026-12-01")).unwrap();
            cat.create_note(campaign, Some(session), None, 1).unwrap();
            cat.create_note(campaign, None, None, 1).unwrap();
            cat.create_character(campaign, &Default::default()).unwrap();
        }
        let counts = |c: &Campaign| (c.session_count, c.note_count, c.character_count);
        assert_eq!(counts(&cat.campaigns().unwrap()[0]), (1, 2, 1));

        cat.delete_campaign(doomed).unwrap();
        let left = cat.campaigns().unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!((left[0].id, counts(&left[0])), (kept, (1, 2, 1)));
        let orphans: i64 = cat
            .conn
            .query_row(
                "SELECT (SELECT COUNT(*) FROM notes WHERE campaign_id = ?1)
                      + (SELECT COUNT(*) FROM sessions WHERE campaign_id = ?1)
                      + (SELECT COUNT(*) FROM characters WHERE campaign_id = ?1)",
                params![doomed],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(orphans, 0);
    }
}
