//! Tests for characters: their order, copies, and what deleting one leaves behind.

use crate::catalogue::{Catalogue, CharacterDetails, Error, NoteQuery, Section, Stat};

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
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let id = catalogue.create_character(campaign, &marine()).unwrap();
    let mut edited = marine();
    edited.stats.swap(0, 1);
    catalogue.update_character(id, &edited).unwrap();
    assert_eq!(catalogue.characters(campaign).unwrap()[0].details, edited);
}

#[test]
fn lists_one_campaign_by_name() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let other = catalogue.create_campaign("other").unwrap();
    for (campaign, name) in [(campaign, "Zed"), (campaign, "amy"), (other, "Bo")] {
        let details = CharacterDetails {
            name: name.into(),
            ..Default::default()
        };
        catalogue.create_character(campaign, &details).unwrap();
    }
    let names: Vec<_> = catalogue
        .characters(campaign)
        .unwrap()
        .into_iter()
        .map(|character| character.details.name)
        .collect();
    assert_eq!(names, ["amy", "Zed"]);
}

#[test]
fn editing_a_duplicate_leaves_the_original_alone() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    catalogue.create_character(campaign, &marine()).unwrap();
    let copy = catalogue.create_character(campaign, &marine()).unwrap();
    catalogue
        .update_character(copy, &CharacterDetails::default())
        .unwrap();
    let characters = catalogue.characters(campaign).unwrap();
    assert_eq!(characters.len(), 2);
    assert!(
        characters
            .iter()
            .any(|character| character.details == marine())
    );
}

#[test]
fn deleting_a_character_keeps_its_notes() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let id = catalogue.create_character(campaign, &marine()).unwrap();
    let note = catalogue.create_note(campaign, None, Some(id), 1).unwrap();
    catalogue.delete_character(id).unwrap();
    assert!(catalogue.characters(campaign).unwrap().is_empty());
    let notes = catalogue.notes(&NoteQuery::campaign(campaign)).unwrap();
    assert_eq!((notes[0].id, notes[0].character_id), (note.id, None));
    for result in [
        catalogue.delete_character(id),
        catalogue.update_character(id, &marine()),
    ] {
        assert!(matches!(result, Err(Error::CharacterNotFound(_))));
    }
}

/// Saved encounters refer to characters by id, so a new character must
/// never be mistaken for a deleted one.
#[test]
fn a_deleted_characters_id_is_not_reused() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let old = catalogue.create_character(campaign, &marine()).unwrap();
    catalogue.delete_character(old).unwrap();
    assert_ne!(
        catalogue.create_character(campaign, &marine()).unwrap(),
        old
    );
}
