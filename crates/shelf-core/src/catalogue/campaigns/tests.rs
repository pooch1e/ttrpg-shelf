//! Tests for campaigns: naming them, and what deleting one takes with it.

use rusqlite::params;

use crate::catalogue::{Campaign, Catalogue, Error, SessionDetails};

fn day(number: i64, date: &str) -> SessionDetails {
    SessionDetails {
        number,
        date: date.into(),
        title: String::new(),
    }
}

#[test]
fn create_rename_and_list_campaigns() {
    let cat = Catalogue::open_in_memory().unwrap();
    let b = cat.create_campaign(" beta ").unwrap();
    cat.create_campaign("Gamma").unwrap();
    cat.rename_campaign(b, "Alpha").unwrap();
    let names: Vec<_> = cat
        .campaigns()
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["Alpha", "Gamma"]);
    assert!(matches!(cat.create_campaign("  "), Err(Error::EmptyName)));
    assert!(matches!(
        cat.rename_campaign(99, "x"),
        Err(Error::CampaignNotFound(99))
    ));
}

#[test]
fn deleting_a_campaign_takes_its_sessions_and_notes_only() {
    let cat = Catalogue::open_in_memory().unwrap();
    let doomed = cat.create_campaign("doomed").unwrap();
    let kept = cat.create_campaign("kept").unwrap();
    for campaign in [doomed, kept] {
        let session = cat.create_session(campaign, &day(1, "2026-12-01")).unwrap();
        cat.create_note(campaign, Some(session), 1).unwrap();
        cat.create_note(campaign, None, 1).unwrap();
    }
    let counts = |c: &Campaign| (c.session_count, c.note_count);
    assert_eq!(counts(&cat.campaigns().unwrap()[0]), (1, 2));

    cat.delete_campaign(doomed).unwrap();
    let left = cat.campaigns().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!((left[0].id, counts(&left[0])), (kept, (1, 2)));
    let orphans: i64 = cat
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
