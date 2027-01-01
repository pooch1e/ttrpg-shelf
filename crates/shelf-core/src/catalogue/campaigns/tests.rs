//! Tests for campaigns: naming them, and what deleting one takes with it.

use rusqlite::params;

use crate::catalogue::test_records::session_on;
use crate::catalogue::{Campaign, Catalogue, Error};

#[test]
fn create_rename_and_list_campaigns() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    // Created in neither alphabetical nor ASCII order, so the list has to sort them.
    catalogue.create_campaign("Gamma").unwrap();
    let renamed = catalogue.create_campaign(" beta ").unwrap();
    catalogue.rename_campaign(renamed, "alpha").unwrap();
    let names: Vec<_> = catalogue
        .campaigns()
        .unwrap()
        .into_iter()
        .map(|campaign| campaign.name)
        .collect();
    assert_eq!(names, ["alpha", "Gamma"]);
    assert!(matches!(
        catalogue.create_campaign("  "),
        Err(Error::EmptyName)
    ));
    assert!(matches!(
        catalogue.rename_campaign(99, "x"),
        Err(Error::CampaignNotFound(99))
    ));
}

#[test]
fn deleting_a_campaign_takes_its_sessions_and_notes_only() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let doomed = catalogue.create_campaign("doomed").unwrap();
    let kept = catalogue.create_campaign("kept").unwrap();
    for campaign in [doomed, kept] {
        let session = catalogue
            .create_session(campaign, &session_on(1, "2026-12-01"))
            .unwrap();
        catalogue.create_note(campaign, Some(session), 1).unwrap();
        catalogue.create_note(campaign, None, 1).unwrap();
    }
    let counts = |campaign: &Campaign| (campaign.session_count, campaign.note_count);
    assert_eq!(counts(&catalogue.campaigns().unwrap()[0]), (1, 2));

    catalogue.delete_campaign(doomed).unwrap();
    let remaining = catalogue.campaigns().unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!((remaining[0].id, counts(&remaining[0])), (kept, (1, 2)));
    let orphans: i64 = catalogue
        .conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM notes WHERE campaign_id = ?1)
                  + (SELECT COUNT(*) FROM sessions WHERE campaign_id = ?1)",
            params![doomed],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 0);
}
