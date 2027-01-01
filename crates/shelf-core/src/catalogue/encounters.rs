//! Encounters — each campaign's initiative order, turn and round, so a fight
//! survives closing the module or the app. The rules for running one are in
//! the frontend (`src/lib/initiative.ts`); this only keeps it.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::{Catalogue, Result, json_column};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Encounter {
    /// 0 until the encounter starts.
    pub round: u32,
    /// Whose turn it is, by combatant id.
    pub turn_id: Option<i64>,
    /// In turn order.
    pub combatants: Vec<Combatant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Combatant {
    /// Unique within the encounter.
    pub id: i64,
    pub name: String,
    pub score: Option<i64>,
    /// `None` for quick entries such as monsters.
    pub character_id: Option<i64>,
}

impl Catalogue {
    /// The campaign's encounter, empty if it has none.
    pub fn encounter(&self, campaign: i64) -> Result<Encounter> {
        self.ensure_campaign_exists(campaign)?;
        let saved = self
            .conn
            .query_row(
                "SELECT state FROM encounters WHERE campaign_id = ?1",
                params![campaign],
                |row| json_column(row, 0),
            )
            .optional()?;
        Ok(saved.unwrap_or_default())
    }

    pub fn save_encounter(&self, campaign: i64, encounter: &Encounter) -> Result<()> {
        self.ensure_campaign_exists(campaign)?;
        self.conn.execute(
            "INSERT INTO encounters (campaign_id, state) VALUES (?1, ?2)
             ON CONFLICT(campaign_id) DO UPDATE SET state = excluded.state",
            params![campaign, serde_json::to_string(encounter)?],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
