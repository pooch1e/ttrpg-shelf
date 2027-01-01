//! Characters — a campaign's player characters. Stats and sections are fields
//! people define themselves, so nothing here knows any game's rules.

use rusqlite::{Row, params};
use serde::{Deserialize, Serialize};

use super::campaigns::found;
use super::{Catalogue, Error, Result, json_column};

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
        found(changed, Error::CharacterNotFound(id))
    }

    /// Deletes a character. Its notes stay, and it keeps its place in an
    /// encounter under the name it had when it joined.
    pub fn delete_character(&self, id: i64) -> Result<()> {
        let deleted = self
            .conn
            .execute("DELETE FROM characters WHERE id = ?1", params![id])?;
        found(deleted, Error::CharacterNotFound(id))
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
mod tests {
    use super::*;
    use crate::catalogue::NoteQuery;

    fn marine() -> CharacterDetails {
        let stat = |label: &str, value: &str| Stat {
            label: label.into(),
            value: value.into(),
        };
        CharacterDetails {
            name: "Okafor".into(),
            player: "Sam".into(),
            stats: vec![stat("Stress", "3"), stat("Class", "Marine")],
            sections: vec![Section {
                title: "Inventory".into(),
                body: "Flamethrower".into(),
            }],
        }
    }

    #[test]
    fn keeps_stats_and_sections_in_order() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let id = cat.create_character(campaign, &marine()).unwrap();
        let mut edited = marine();
        edited.stats.swap(0, 1);
        cat.update_character(id, &edited).unwrap();
        assert_eq!(cat.characters(campaign).unwrap()[0].details, edited);
    }

    #[test]
    fn lists_one_campaign_by_name() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let other = cat.create_campaign("other").unwrap();
        for (campaign, name) in [(campaign, "zed"), (campaign, "Amy"), (other, "Bo")] {
            let details = CharacterDetails {
                name: name.into(),
                ..Default::default()
            };
            cat.create_character(campaign, &details).unwrap();
        }
        let names: Vec<_> = cat
            .characters(campaign)
            .unwrap()
            .into_iter()
            .map(|c| c.details.name)
            .collect();
        assert_eq!(names, ["Amy", "zed"]);
    }

    #[test]
    fn editing_a_duplicate_leaves_the_original_alone() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        cat.create_character(campaign, &marine()).unwrap();
        let copy = cat.create_character(campaign, &marine()).unwrap();
        cat.update_character(copy, &CharacterDetails::default())
            .unwrap();
        let all = cat.characters(campaign).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.iter().any(|c| c.details == marine()));
    }

    #[test]
    fn deleting_a_character_keeps_its_notes() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let id = cat.create_character(campaign, &marine()).unwrap();
        let note = cat.create_note(campaign, None, Some(id), 1).unwrap();
        cat.delete_character(id).unwrap();
        assert!(cat.characters(campaign).unwrap().is_empty());
        let notes = cat.notes(&NoteQuery::campaign(campaign)).unwrap();
        assert_eq!((notes[0].id, notes[0].character_id), (note.id, None));
        for result in [
            cat.delete_character(id),
            cat.update_character(id, &marine()),
        ] {
            assert!(matches!(result, Err(Error::CharacterNotFound(_))));
        }
    }

    /// Saved encounters refer to characters by id, so a new character must
    /// never be mistaken for a deleted one.
    #[test]
    fn a_deleted_characters_id_is_not_reused() {
        let cat = Catalogue::open_in_memory().unwrap();
        let campaign = cat.create_campaign("c").unwrap();
        let old = cat.create_character(campaign, &marine()).unwrap();
        cat.delete_character(old).unwrap();
        assert_ne!(cat.create_character(campaign, &marine()).unwrap(), old);
    }
}
