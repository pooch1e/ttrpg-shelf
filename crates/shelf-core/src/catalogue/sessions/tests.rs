//! Tests for sessions: their order, dates, and what deleting one leaves behind.

use crate::catalogue::{Catalogue, Error, NoteQuery, SessionDetails};

fn day(number: i64, date: &str) -> SessionDetails {
    SessionDetails {
        number,
        date: date.into(),
        title: String::new(),
    }
}

#[test]
fn sessions_list_latest_first_and_can_be_edited() {
    let cat = Catalogue::open_in_memory().unwrap();
    let campaign = cat.create_campaign("c").unwrap();
    let one = cat.create_session(campaign, &day(1, "2026-12-01")).unwrap();
    cat.create_session(campaign, &day(2, "2026-12-08")).unwrap();
    cat.update_session(
        one,
        &SessionDetails {
            number: 3,
            date: "2026-12-15".into(),
            title: " The vault ".into(),
        },
    )
    .unwrap();
    let all = cat.sessions(campaign).unwrap();
    assert_eq!(
        all.iter().map(|s| s.details.number).collect::<Vec<_>>(),
        [3, 2]
    );
    assert_eq!(all[0].details.title, "The vault");
    assert!(matches!(
        cat.create_session(99, &day(1, "2026-12-01")),
        Err(Error::CampaignNotFound(99))
    ));
}

#[test]
fn sessions_need_a_real_date() {
    let cat = Catalogue::open_in_memory().unwrap();
    let campaign = cat.create_campaign("c").unwrap();
    for bad in ["", "soon", "2026-02-30", "2026-1-1", "now"] {
        assert!(
            matches!(
                cat.create_session(campaign, &day(1, bad)),
                Err(Error::InvalidDate)
            ),
            "{bad:?} was accepted"
        );
    }
    cat.create_session(campaign, &day(1, "2028-02-29")).unwrap();
}

#[test]
fn deleting_a_session_moves_its_notes_to_the_campaign() {
    let cat = Catalogue::open_in_memory().unwrap();
    let campaign = cat.create_campaign("c").unwrap();
    let session = cat.create_session(campaign, &day(1, "2026-12-01")).unwrap();
    let note = cat.create_note(campaign, Some(session), 1).unwrap();
    cat.delete_session(session).unwrap();
    assert!(cat.sessions(campaign).unwrap().is_empty());
    let notes = cat.notes(&NoteQuery::campaign(campaign)).unwrap();
    assert_eq!((notes[0].id, notes[0].session_id), (note.id, None));
    assert!(matches!(
        cat.delete_session(session),
        Err(Error::SessionNotFound(_))
    ));
}
