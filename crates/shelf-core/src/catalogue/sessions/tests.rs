//! Tests for sessions: their order, dates, and what deleting first leaves behind.

use crate::catalogue::test_records::session_on;
use crate::catalogue::{Catalogue, Error, NoteQuery, SessionDetails};

#[test]
fn sessions_list_latest_first_and_can_be_edited() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let first = catalogue
        .create_session(campaign, &session_on(1, "2026-12-01"))
        .unwrap();
    catalogue
        .create_session(campaign, &session_on(2, "2026-12-08"))
        .unwrap();
    catalogue
        .update_session(
            first,
            &SessionDetails {
                number: 3,
                date: "2026-12-15".into(),
                title: " The vault ".into(),
            },
        )
        .unwrap();
    let sessions = catalogue.sessions(campaign).unwrap();
    assert_eq!(
        sessions
            .iter()
            .map(|session| session.details.number)
            .collect::<Vec<_>>(),
        [3, 2]
    );
    assert_eq!(sessions[0].details.title, "The vault");
    assert!(matches!(
        catalogue.create_session(99, &session_on(1, "2026-12-01")),
        Err(Error::CampaignNotFound(99))
    ));
}

#[test]
fn sessions_need_a_real_date() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let leap_day = session_on(1, "2028-02-29");
    let session = catalogue.create_session(campaign, &leap_day).unwrap();
    for unreal_date in ["", "soon", "2026-02-30", "2026-1-1", "now"] {
        let details = session_on(1, unreal_date);
        for result in [
            catalogue.create_session(campaign, &details).map(|_| ()),
            catalogue.update_session(session, &details),
        ] {
            assert!(
                matches!(result, Err(Error::InvalidDate)),
                "{unreal_date:?} was accepted"
            );
        }
    }
    assert_eq!(catalogue.sessions(campaign).unwrap()[0].details, leap_day);
}

#[test]
fn deleting_a_session_moves_its_notes_to_the_campaign() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let session = catalogue
        .create_session(campaign, &session_on(1, "2026-12-01"))
        .unwrap();
    let note = catalogue
        .create_note(campaign, Some(session), None, 1)
        .unwrap();
    catalogue.delete_session(session).unwrap();
    assert!(catalogue.sessions(campaign).unwrap().is_empty());
    let notes = catalogue.notes(&NoteQuery::campaign(campaign)).unwrap();
    assert_eq!((notes[0].id, notes[0].session_id), (note.id, None));
    assert!(matches!(
        catalogue.delete_session(session),
        Err(Error::SessionNotFound(_))
    ));
}
