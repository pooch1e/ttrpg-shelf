//! Tests for encounters: each campaign keeps its own, and takes it when it goes.

use crate::catalogue::{Catalogue, Combatant, Encounter, Error};

#[test]
fn each_campaign_keeps_its_own_encounter() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let other = catalogue.create_campaign("other").unwrap();
    assert_eq!(catalogue.encounter(campaign).unwrap(), Encounter::default());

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
    catalogue.save_encounter(campaign, &fight).unwrap();
    fight.round = 3;
    catalogue.save_encounter(campaign, &fight).unwrap();
    assert_eq!(catalogue.encounter(campaign).unwrap(), fight);
    assert_eq!(catalogue.encounter(other).unwrap(), Encounter::default());
}

#[test]
fn it_goes_with_its_campaign() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    catalogue
        .save_encounter(campaign, &Encounter::default())
        .unwrap();
    catalogue.delete_campaign(campaign).unwrap();
    for result in [
        catalogue.encounter(campaign).map(|_| ()),
        catalogue.save_encounter(campaign, &Encounter::default()),
    ] {
        assert!(matches!(result, Err(Error::CampaignNotFound(_))));
    }
    let left: i64 = catalogue
        .conn
        .query_row("SELECT COUNT(*) FROM encounters", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 0);
}
