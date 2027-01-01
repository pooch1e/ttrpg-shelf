//! Tests for recaps: what's sent with a transcript, and that only a clear split
//! puts anything in the part for players.

use super::{RecapParts, recap_prompt, split_recap};
use crate::RecapAudience;
use crate::assistant::TooLong;
use crate::assistant::test_campaign::{character, glass_waste, note, recap, session};

#[test]
fn a_transcript_goes_with_its_own_session_and_who_plays_whom() {
    let mut records = glass_waste();
    records.brief = "Grim desert horror".into();
    let mut vex = character(1, "Vex");
    vex.details.player = "Sam".into();
    let mut ash = character(2, "Ash");
    ash.details.player = "ash.player@example.com".into();
    records.characters = vec![vex, ash];
    records.sessions = vec![session(7, 1, ""), session(8, 2, "")];
    let mut ours = note(1, "Door", "Three locks");
    ours.session_id = Some(7);
    let mut secret = note(2, "Secret", "Hidden");
    secret.session_id = Some(7);
    secret.is_private = true;
    let mut later = note(3, "Later", "Another day");
    later.session_id = Some(8);
    records.notes = vec![
        ours,
        secret,
        later,
        note(4, "Unlinked", "Whenever"),
        recap(5, 7, RecapAudience::Gm, "An older recap"),
    ];

    let prompt = recap_prompt(&records, 7, "Sam: I open it", 90_000).unwrap();
    assert_eq!(
        prompt.reference,
        "\
<campaign name=\"Glass Waste\">
<brief>
Grim desert horror
</brief>
<character name=\"Vex\" player=\"Sam\">
</character>
<character name=\"Ash\">
</character>
<note title=\"Door\" session=\"Session 1, 2026-12-08\">
Three locks
</note>
</campaign>"
    );
    assert!(
        prompt
            .question
            .contains("<transcript>\nSam: I open it\n</transcript>")
    );
    assert!(prompt.instructions.contains("FOR PLAYERS"));
    assert!(prompt.instructions.contains("FOR THE GM"));
    assert!(prompt.earlier.is_empty());
}

#[test]
fn a_transcript_over_the_limit_is_refused() {
    let transcript = "word ".repeat(3_000);
    let records = glass_waste();
    assert_eq!(recap_prompt(&records, 7, &transcript, 5_000), Err(TooLong));
    assert!(recap_prompt(&records, 7, &transcript, 6_000).is_ok());
}

fn parts(players: &str, gm: &str) -> RecapParts {
    RecapParts {
        players: players.into(),
        gm: gm.into(),
    }
}

#[test]
fn a_clear_split_gives_both_parts() {
    assert_eq!(
        split_recap("FOR PLAYERS\n\nPreviously…\n\nFOR THE GM\nLoose ends\n"),
        parts("Previously…", "Loose ends")
    );
    // Models like to decorate their headings.
    assert_eq!(
        split_recap("\n## For players:\nPreviously…\n**For the GM**\r\nLoose ends"),
        parts("Previously…", "Loose ends")
    );
}

#[test]
fn a_heading_has_to_be_a_line_of_its_own() {
    let reply = "FOR PLAYERS\nThe map is for the GM\nFOR THE GM\nA trap for players";
    assert_eq!(
        split_recap(reply),
        parts("The map is for the GM", "A trap for players")
    );
}

#[test]
fn anything_less_clear_goes_to_the_gm_untouched() {
    for reply in [
        "The party opened the vault.",
        "FOR PLAYERS\nPreviously… and then it stopped",
        "FOR THE GM\nLoose ends",
        "FOR THE GM\nSecrets\nFOR THE GM\nMore secrets",
        "FOR THE GM\nSecrets\nFOR PLAYERS\nPreviously…",
        "Mira is the killer.\nFOR PLAYERS\nPreviously…\nFOR THE GM\nLoose ends",
        "FOR PLAYERS\nA\nFOR THE GM\nB\nFOR PLAYERS\nC",
        "FOR PLAYERS\nA\nFOR THE GM\nB\nFOR THE GM\nC",
    ] {
        assert_eq!(split_recap(reply), parts("", reply));
    }
}
