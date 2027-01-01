//! Tests for campaign text: exactly what a language model gets to read.

use super::CampaignText;
use crate::assistant::test_campaign::{character, glass_waste, note, recap, session};
use crate::{RecapAudience, Section, Stat};

#[test]
fn everything_is_labelled_and_in_order() {
    let mut records = glass_waste();
    records.brief = " Grim desert horror. \n".into();
    let mut vex = character(5, "Vex");
    vex.details.player = "Sam".into();
    vex.details.stats = vec![
        Stat {
            label: "STR".into(),
            value: "14".into(),
        },
        Stat {
            label: String::new(),
            value: String::new(),
        },
    ];
    vex.details.sections = vec![Section {
        title: "Inventory".into(),
        body: "Rope".into(),
    }];
    records.characters = vec![vex];
    records.sessions = vec![session(8, 2, "The vault"), session(7, 1, "")];
    let mut door = note(3, "The \"door\"", "Three locks");
    door.session_id = Some(8);
    door.character_id = Some(5);
    records.notes = vec![
        note(4, "", "Torches last an hour"),
        door,
        recap(2, 8, RecapAudience::Gm, "They missed the key."),
        recap(1, 7, RecapAudience::Players, "You met Mira."),
    ];

    assert_eq!(
        CampaignText::new(&records).write(),
        "\
<campaign name=\"Glass Waste\">
<brief>
Grim desert horror.
</brief>
<character name=\"Vex\">
STR: 14
Inventory:
Rope
</character>
<recap for=\"players\" session=\"Session 1, 2026-12-08\">
You met Mira.
</recap>
<recap for=\"the game master\" session=\"Session 2, 2026-12-08, The vault\">
They missed the key.
</recap>
<note title=\"The 'door'\" session=\"Session 2, 2026-12-08, The vault\" about=\"Vex\">
Three locks
</note>
<note title=\"Untitled note\">
Torches last an hour
</note>
</campaign>"
    );
}

#[test]
fn private_notes_and_players_never_appear() {
    let mut records = glass_waste();
    let mut vex = character(5, "Vex");
    vex.details.player = "sam@example.com".into();
    records.characters = vec![vex];
    let mut secret = note(1, "Secret title", "Secret body");
    secret.is_private = true;
    let mut secret_recap = recap(2, 7, RecapAudience::Gm, "Secret recap");
    secret_recap.is_private = true;
    records.notes = vec![secret, secret_recap, note(3, "Door", "Open to all")];

    let text = CampaignText::new(&records).write();
    assert!(text.contains("Open to all"));
    assert!(!text.to_lowercase().contains("secret"), "{text}");
    assert!(!text.contains("sam@example.com"), "{text}");
}

#[test]
fn blank_notes_and_an_empty_brief_are_skipped() {
    let mut records = glass_waste();
    records.notes = vec![note(1, " ", "\n"), note(2, "Only a title", "")];
    assert_eq!(
        CampaignText::new(&records).write(),
        "\
<campaign name=\"Glass Waste\">
<note title=\"Only a title\">
</note>
</campaign>"
    );
}
