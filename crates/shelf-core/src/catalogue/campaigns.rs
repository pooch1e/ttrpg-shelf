//! Campaigns — what sessions, notes, and later modules, belong to. Deleting one
//! takes everything in it.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use super::{Catalogue, Error, Result, clean_name, ensure_row_changed};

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
        ensure_row_changed(changed, Error::CampaignNotFound(id))
    }

    /// Deletes a campaign with its sessions, notes, characters and encounter.
    pub fn delete_campaign(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM campaigns WHERE id = ?1", params![id])?;
        ensure_row_changed(deleted, Error::CampaignNotFound(id))
    }

    pub(super) fn ensure_campaign_exists(&self, id: i64) -> Result<()> {
        self.conn
            .query_row("SELECT 1 FROM campaigns WHERE id = ?1", params![id], |_| {
                Ok(())
            })
            .optional()?
            .ok_or(Error::CampaignNotFound(id))
    }
}

#[cfg(test)]
mod tests;
