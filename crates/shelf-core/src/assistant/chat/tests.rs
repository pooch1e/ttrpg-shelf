//! Tests for chat requests: what goes in, and what goes first when it doesn't
//! all fit.

use super::chat_prompt;
use crate::RecapAudience;
use crate::assistant::test_campaign::{character, exchange, glass_waste, note, recap, session};
use crate::assistant::{CampaignRecords, Ending, Exchange, Prompt, Sources, TooLong};

const PLENTY: usize = 90_000;

/// About a thousand tokens.
fn long_text(word: &str) -> String {
    format!("{word} {}", "x".repeat(3_000))
}

/// The smallest limit, in tens of tokens, that leaves this much out.
fn prompt_with_room_for(
    thousands: usize,
    records: &CampaignRecords,
    conversation: &[Exchange],
    question: &str,
) -> (Prompt, Sources) {
    let empty = CampaignRecords {
        name: records.name.clone(),
        ..CampaignRecords::default()
    };
    let (smallest, _) = chat_prompt(&empty, &[], question, PLENTY).unwrap();
    let bare_size = (smallest.instructions.len() + smallest.reference.len() + question.len()) / 3;
    let limit = bare_size + thousands * 1_100 + 50;
    chat_prompt(records, conversation, question, limit).unwrap()
}

#[test]
fn a_request_has_the_campaign_the_conversation_and_the_question() {
    let mut records = glass_waste();
    records.brief = "Grim desert horror".into();
    records.characters = vec![character(1, "Vex"), character(2, "")];
    records.sessions = vec![session(7, 1, "")];
    records.notes = vec![
        note(2, "", "Mira runs the ferry"),
        recap(1, 7, RecapAudience::Players, "You met Mira."),
    ];
    let conversation = [exchange("Who is Mira?", "She runs the ferry.")];
    let (prompt, sources) =
        chat_prompt(&records, &conversation, "Describe her boat", PLENTY).unwrap();

    assert!(prompt.instructions.contains("game master"));
    assert!(prompt.reference.contains("Grim desert horror"));
    assert!(prompt.reference.contains("Mira runs the ferry"));
    assert_eq!(
        prompt.earlier,
        [("Who is Mira?".into(), "She runs the ferry.".into())]
    );
    assert_eq!(prompt.question, "Describe her boat");
    assert_eq!(
        sources,
        Sources {
            has_brief: true,
            characters: vec!["Vex".into(), "Unnamed character".into()],
            recaps: vec!["Recap 1".into()],
            notes: vec!["Untitled note".into()],
            left_out: vec![],
            earlier_left_out: 0,
        }
    );
}

#[test]
fn replies_that_say_nothing_are_not_repeated() {
    let conversation = [
        exchange("Stopped at once", ""),
        Exchange {
            ending: Ending::Declined,
            ..exchange("Declined", "I can't")
        },
        Exchange {
            ending: Ending::Stopped,
            ..exchange("Stopped later", "Half a")
        },
    ];
    let (prompt, sources) = chat_prompt(&glass_waste(), &conversation, "Next", PLENTY).unwrap();
    assert_eq!(prompt.earlier, [("Stopped later".into(), "Half a".into())]);
    assert_eq!(sources.earlier_left_out, 0);
}

#[test]
fn unrelated_notes_go_first_and_the_oldest_of_those_before_newer_ones() {
    let mut records = glass_waste();
    records.notes = vec![
        note(1, "Ferry", &long_text("Mira")),
        note(2, "Old", &long_text("rain")),
        note(3, "New", &long_text("snow")),
        note(4, "Newest", &long_text("hail")),
    ];
    let conversation = [exchange("Earlier question", &long_text("reply"))];
    let (prompt, sources) = prompt_with_room_for(3, &records, &conversation, "Where is Mira?");
    assert_eq!(sources.left_out, ["Old", "New"]);
    assert_eq!(sources.notes, ["Ferry", "Newest"]);
    assert_eq!(sources.earlier_left_out, 0);
    assert!(!prompt.reference.contains("rain"));
    assert!(prompt.reference.contains("Mira"));
}

#[test]
fn old_messages_go_next_then_related_notes() {
    let mut records = glass_waste();
    records.notes = vec![
        note(1, "Ferry", &long_text("Mira")),
        note(2, "Old", &long_text("rain")),
        note(3, "Boat", &long_text("Mira's boat")),
        note(4, "New", &long_text("snow")),
    ];
    let conversation = [
        exchange("First", &long_text("one")),
        exchange("Second", &long_text("two")),
    ];
    let (prompt, sources) = prompt_with_room_for(3, &records, &conversation, "Where is Mira?");
    assert_eq!(sources.left_out, ["Old", "New"]);
    assert_eq!(sources.earlier_left_out, 1);
    assert_eq!(prompt.earlier.len(), 1);
    assert_eq!(prompt.earlier[0].0, "Second");

    let (prompt, sources) = prompt_with_room_for(1, &records, &conversation, "Where is Mira?");
    assert_eq!(sources.left_out, ["Ferry", "Old", "New"]);
    assert_eq!(sources.earlier_left_out, 2);
    assert!(prompt.earlier.is_empty());
}

#[test]
fn recaps_go_last_and_the_latest_stay() {
    let mut records = glass_waste();
    records.sessions = vec![session(8, 2, ""), session(7, 1, "")];
    records.notes = vec![
        recap(2, 8, RecapAudience::Gm, &long_text("second")),
        recap(1, 7, RecapAudience::Gm, &long_text("first")),
        note(3, "Ferry", &long_text("Mira")),
    ];
    let (_, sources) = prompt_with_room_for(1, &records, &[], "Mira");
    assert_eq!(sources.recaps, ["Recap 2"]);
    assert_eq!(sources.left_out, ["Ferry", "Recap 1"]);
}

#[test]
fn a_brief_and_characters_too_big_to_send_are_an_error() {
    let mut records = glass_waste();
    records.brief = long_text("grim");
    assert_eq!(chat_prompt(&records, &[], "Hi", 900), Err(TooLong));
}
