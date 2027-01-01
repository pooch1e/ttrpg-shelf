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
mod tests {
    use super::*;
    use crate::catalogue::Error;

    #[test]
    fn each_campaign_keeps_its_own_encounter() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let other = cat.create_campaign("other").unwrap();
        assert_eq!(cat.encounter(campaign).unwrap(), Encounter::default());

        let mut fight = Encounter {
            round: 2,
            turn_id: Some(1),
            combatants: [(2, Some(18)), (1, Some(-1)), (3, None)]
                .map(|(id, score)| Combatant {
                    id,
                    name: format!("Goblin {id}"),
                    score,
                    character_id: None,
                })
                .into(),
        };
        cat.save_encounter(campaign, &fight).unwrap();
        fight.round = 3;
        cat.save_encounter(campaign, &fight).unwrap();
        assert_eq!(cat.encounter(campaign).unwrap(), fight);
        assert_eq!(cat.encounter(other).unwrap(), Encounter::default());
    }

    #[test]
    fn it_goes_with_its_campaign() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        cat.save_encounter(campaign, &Encounter::default()).unwrap();
        cat.delete_campaign(campaign).unwrap();
        for result in [
            cat.encounter(campaign).map(|_| ()),
            cat.save_encounter(campaign, &Encounter::default()),
        ] {
            assert!(matches!(result, Err(Error::CampaignNotFound(_))));
        }
        let left: i64 = cat
            .conn
            .query_row("SELECT COUNT(*) FROM encounters", [], |row| row.get(0))
            .unwrap();
        assert_eq!(left, 0);
    }
}
