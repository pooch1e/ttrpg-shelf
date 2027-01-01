//! Tests for recaps: drafts, the notes they become, and when those notes stop
//! being recaps.

use super::RecapDraft;
use crate::assistant::Ending;
use crate::catalogue::test_records::{campaign_with_session, session_on};
use crate::catalogue::{Catalogue, Error, Note, NoteQuery, RecapAudience};

fn draft(players: &str, gm: &str) -> RecapDraft {
    RecapDraft {
        players: players.into(),
        gm: gm.into(),
        ending: Ending::Finished,
    }
}

/// A campaign's recaps as audience and body, players first.
fn recaps(catalogue: &Catalogue, campaign: i64) -> Vec<(RecapAudience, String)> {
    let mut notes: Vec<Note> = catalogue.notes(&NoteQuery::campaign(campaign)).unwrap();
    notes.sort_by_key(|note| note.recap_for == Some(RecapAudience::Gm));
    notes
        .into_iter()
        .filter_map(|note| Some((note.recap_for?, note.body)))
        .collect()
}

#[test]
fn a_draft_is_kept_until_replaced_or_deleted() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (_, session) = campaign_with_session(&catalogue);
    assert_eq!(catalogue.recap_draft(session).unwrap(), None);
    catalogue
        .save_recap_draft(session, &draft("one", "two"))
        .unwrap();
    let edited = RecapDraft {
        ending: Ending::CutShort,
        ..draft("edited", "two")
    };
    catalogue.save_recap_draft(session, &edited).unwrap();
    assert_eq!(catalogue.recap_draft(session).unwrap(), Some(edited));
    catalogue.delete_recap_draft(session).unwrap();
    assert_eq!(catalogue.recap_draft(session).unwrap(), None);
    assert!(matches!(
        catalogue.save_recap_draft(99, &draft("", "")),
        Err(Error::SessionNotFound(99))
    ));
}

#[test]
fn saving_makes_a_note_for_each_audience_and_removes_the_draft() {
    let mut catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    assert!(!catalogue.has_recap(session).unwrap());
    catalogue
        .save_recap_draft(session, &draft("Previously…", "Loose ends"))
        .unwrap();
    catalogue.save_recap(session, 5).unwrap();

    let notes = catalogue.notes(&NoteQuery::campaign(campaign)).unwrap();
    let titles: Vec<&str> = notes.iter().map(|note| note.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Session 1 recap for the GM", "Session 1 recap for players"]
    );
    for note in &notes {
        assert_eq!(note.session_id, Some(session));
        assert_eq!(note.updated_at, 5);
        assert!(!note.is_private);
    }
    assert_eq!(
        recaps(&catalogue, campaign),
        [
            (RecapAudience::Players, "Previously…".into()),
            (RecapAudience::Gm, "Loose ends".into()),
        ]
    );
    assert_eq!(catalogue.recap_draft(session).unwrap(), None);
    assert!(catalogue.has_recap(session).unwrap());
    assert!(matches!(
        catalogue.save_recap(session, 6),
        Err(Error::NoRecapDraft)
    ));
}

#[test]
fn saving_again_replaces_the_text_and_skips_empty_parts() {
    let mut catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    for (players, gm, now) in [("old", "old", 1), (" \n", "new", 2)] {
        catalogue
            .save_recap_draft(session, &draft(players, gm))
            .unwrap();
        catalogue.save_recap(session, now).unwrap();
    }
    let newest = &catalogue.notes(&NoteQuery::campaign(campaign)).unwrap()[0];
    assert_eq!((newest.body.as_str(), newest.updated_at), ("new", 2));
    assert_eq!(
        recaps(&catalogue, campaign),
        [
            (RecapAudience::Players, "old".into()),
            (RecapAudience::Gm, "new".into()),
        ]
    );
}

#[test]
fn a_recap_moved_to_another_session_is_an_ordinary_note() {
    let mut catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    let later = catalogue
        .create_session(campaign, &session_on(2, "2026-12-08"))
        .unwrap();
    let character = catalogue
        .create_character(campaign, &Default::default())
        .unwrap();
    catalogue
        .save_recap_draft(session, &draft("", "GM only"))
        .unwrap();
    catalogue.save_recap(session, 1).unwrap();
    let recap = catalogue.notes(&NoteQuery::campaign(campaign)).unwrap()[0].id;

    catalogue
        .move_note(recap, Some(session), Some(character))
        .unwrap();
    assert!(catalogue.has_recap(session).unwrap());
    catalogue
        .move_note(recap, Some(later), Some(character))
        .unwrap();
    assert_eq!(catalogue.note(recap).unwrap().recap_for, None);
    assert!(!catalogue.has_recap(later).unwrap());
}

#[test]
fn recaps_stay_recaps_when_their_sessions_are_deleted() {
    let mut catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, first) = campaign_with_session(&catalogue);
    let second = catalogue
        .create_session(campaign, &session_on(2, "2026-12-08"))
        .unwrap();
    for session in [first, second] {
        catalogue
            .save_recap_draft(session, &draft("Previously…", ""))
            .unwrap();
        catalogue.save_recap(session, 1).unwrap();
        catalogue.delete_session(session).unwrap();
    }
    assert_eq!(recaps(&catalogue, campaign).len(), 2);
}

#[test]
fn a_session_says_whether_deleting_it_loses_a_transcript_or_draft() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    let has_recap_material = || catalogue.sessions(campaign).unwrap()[0].has_recap_material;
    assert!(!has_recap_material());
    catalogue.save_transcript(session, "a", b"Hi", 1).unwrap();
    assert!(has_recap_material());
    catalogue.delete_transcript(session).unwrap();
    assert!(!has_recap_material());
    catalogue.save_recap_draft(session, &draft("", "")).unwrap();
    assert!(has_recap_material());
}
