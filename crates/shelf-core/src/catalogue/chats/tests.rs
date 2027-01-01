//! Tests for chats: one conversation for each campaign, kept in order, and the
//! brief.

use crate::assistant::{Ending, Exchange, Sources};
use crate::catalogue::test_records::session_on;
use crate::catalogue::{Catalogue, CharacterDetails, Error};

fn exchange(question: &str) -> Exchange {
    Exchange {
        id: 0,
        question: question.into(),
        reply: "A reply".into(),
        ending: Ending::CutShort,
        provider: "deepseek".into(),
        sources: Sources {
            has_brief: true,
            notes: vec!["Door".into()],
            left_out: vec!["Old".into()],
            earlier_left_out: 2,
            ..Sources::default()
        },
    }
}

fn questions(catalogue: &Catalogue, campaign: i64) -> Vec<String> {
    catalogue
        .chat(campaign)
        .unwrap()
        .into_iter()
        .map(|exchange| exchange.question)
        .collect()
}

#[test]
fn an_exchange_comes_back_as_it_went_in() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let added = catalogue
        .add_exchange(campaign, exchange("Who?"), 1)
        .unwrap();
    assert_ne!(added.id, 0);
    assert_eq!(
        catalogue.chat(campaign).unwrap(),
        std::slice::from_ref(&added)
    );
    assert_eq!(Exchange { id: 0, ..added }, exchange("Who?"));
}

#[test]
fn each_campaign_has_its_own_chat_in_order() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let other = catalogue.create_campaign("d").unwrap();
    for (campaign, question) in [(campaign, "one"), (other, "theirs"), (campaign, "two")] {
        catalogue
            .add_exchange(campaign, exchange(question), 5)
            .unwrap();
    }
    assert_eq!(questions(&catalogue, campaign), ["one", "two"]);
    catalogue.clear_chat(campaign).unwrap();
    assert!(questions(&catalogue, campaign).is_empty());
    assert_eq!(questions(&catalogue, other), ["theirs"]);
}

#[test]
fn a_chat_goes_with_its_campaign() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    catalogue
        .add_exchange(campaign, exchange("one"), 1)
        .unwrap();
    catalogue.delete_campaign(campaign).unwrap();
    assert!(questions(&catalogue, campaign).is_empty());
    assert!(matches!(
        catalogue.add_exchange(campaign, exchange("late"), 2),
        Err(Error::CampaignNotFound(_))
    ));
}

#[test]
fn a_brief_is_kept_for_each_campaign() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let other = catalogue.create_campaign("d").unwrap();
    assert_eq!(catalogue.brief(campaign).unwrap(), "");
    catalogue.set_brief(campaign, "Grim horror").unwrap();
    assert_eq!(catalogue.brief(campaign).unwrap(), "Grim horror");
    assert_eq!(catalogue.brief(other).unwrap(), "");
    for result in [
        catalogue.brief(99).map(|_| ()),
        catalogue.set_brief(99, "x"),
    ] {
        assert!(matches!(result, Err(Error::CampaignNotFound(99))));
    }
}

#[test]
fn records_hold_everything_in_one_campaign_and_nothing_from_others() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("Glass Waste").unwrap();
    let other = catalogue.create_campaign("Other").unwrap();
    catalogue.set_brief(campaign, "Grim horror").unwrap();
    for campaign in [campaign, other] {
        catalogue
            .create_session(campaign, &session_on(1, "2026-12-01"))
            .unwrap();
        catalogue
            .create_character(campaign, &CharacterDetails::default())
            .unwrap();
        catalogue.create_note(campaign, None, None, 1).unwrap();
    }
    let records = catalogue.campaign_records(campaign).unwrap();
    assert_eq!(records.name, "Glass Waste");
    assert_eq!(records.brief, "Grim horror");
    let owners: Vec<i64> = records
        .sessions
        .iter()
        .map(|session| session.campaign_id)
        .chain(records.characters.iter().map(|one| one.campaign_id))
        .chain(records.notes.iter().map(|note| note.campaign_id))
        .collect();
    assert_eq!(owners, [campaign, campaign, campaign]);
    assert!(matches!(
        catalogue.campaign_records(99),
        Err(Error::CampaignNotFound(99))
    ));
}
