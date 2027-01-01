//! Characters — a campaign's player characters. Stats and sections are fields
//! people define themselves, so nothing here knows any game's rules.

use rusqlite::{Row, params};
use serde::{Deserialize, Serialize};

use super::{Catalogue, Error, Result, ensure_row_changed, json_column};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    pub id: i64,
    pub campaign_id: i64,
    #[serde(flatten)]
    pub details: CharacterDetails,
}

/// The parts of a character people fill in. Any of it can be empty, since it
/// saves while it's being typed.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterDetails {
    pub name: String,
    pub player: String,
    /// In the order shown.
    pub stats: Vec<Stat>,
    /// In the order shown.
    pub sections: Vec<Section>,
}

/// A short labelled value, such as `STR` and `14` or `Class` and `Marine`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stat {
    pub label: String,
    pub value: String,
}

/// A titled block of text, such as an inventory or backstory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub title: String,
    pub body: String,
}

impl Catalogue {
    /// A campaign's characters by name.
    pub fn characters(&self, campaign: i64) -> Result<Vec<Character>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, campaign_id, name, player, stats, sections FROM characters
             WHERE campaign_id = ?1 ORDER BY name COLLATE NOCASE, id",
        )?;
        let characters = stmt
            .query_map(params![campaign], character_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(characters)
    }

    /// Adds a character and returns its id. Duplicating one is the same call
    /// with the original's details.
    pub fn create_character(&self, campaign: i64, details: &CharacterDetails) -> Result<i64> {
        self.ensure_campaign_exists(campaign)?;
        self.conn.execute(
            "INSERT INTO characters (campaign_id, name, player, stats, sections)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                campaign,
                details.name,
                details.player,
                serde_json::to_string(&details.stats)?,
                serde_json::to_string(&details.sections)?,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_character(&self, id: i64, details: &CharacterDetails) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE characters SET name = ?2, player = ?3, stats = ?4, sections = ?5
             WHERE id = ?1",
            params![
                id,
                details.name,
                details.player,
                serde_json::to_string(&details.stats)?,
                serde_json::to_string(&details.sections)?,
            ],
        )?;
        ensure_row_changed(changed, Error::CharacterNotFound(id))
    }

    /// Deletes a character. Its notes stay, and it keeps its place in an
    /// encounter under the name it had when it joined.
    pub fn delete_character(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM characters WHERE id = ?1", params![id])?;
        ensure_row_changed(deleted, Error::CharacterNotFound(id))
    }
}

fn character_from_row(row: &Row) -> rusqlite::Result<Character> {
    Ok(Character {
        id: row.get(0)?,
        campaign_id: row.get(1)?,
        details: CharacterDetails {
            name: row.get(2)?,
            player: row.get(3)?,
            stats: json_column(row, 4)?,
            sections: json_column(row, 5)?,
        },
    })
}

#[cfg(test)]
mod tests;
