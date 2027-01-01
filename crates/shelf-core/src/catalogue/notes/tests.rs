//! Tests for notes: their order, filters, moves and deletion.

use crate::catalogue::test_records::session_on;
use crate::catalogue::{Catalogue, Error, NoteQuery};

fn campaign_with_session(catalogue: &Catalogue) -> (i64, i64) {
    let campaign = catalogue.create_campaign("c").unwrap();
    let session = catalogue
        .create_session(campaign, &session_on(1, "2026-12-01"))
        .unwrap();
    (campaign, session)
}

fn ids(catalogue: &Catalogue, query: &NoteQuery) -> Vec<i64> {
    catalogue
        .notes(query)
        .unwrap()
        .into_iter()
        .map(|note| note.id)
        .collect()
}

#[test]
fn lists_newest_edit_first() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let older = catalogue.create_note(campaign, None, None, 1).unwrap().id;
    let newer = catalogue.create_note(campaign, None, None, 2).unwrap().id;
    assert_eq!(
        ids(&catalogue, &NoteQuery::campaign(campaign)),
        [newer, older]
    );
    catalogue.update_note(older, "Title", "Body", 3).unwrap();
    assert_eq!(
        ids(&catalogue, &NoteQuery::campaign(campaign)),
        [older, newer]
    );
    let note = catalogue.note(older).unwrap();
    assert_eq!((note.title.as_str(), note.body.as_str()), ("Title", "Body"));
}

#[test]
fn filters_by_session_and_by_text_in_title_or_body() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    let older = catalogue
        .create_note(campaign, Some(session), None, 1)
        .unwrap()
        .id;
    let newer = catalogue.create_note(campaign, None, None, 2).unwrap().id;
    catalogue
        .update_note(older, "The Vault", "100% gold", 1)
        .unwrap();
    catalogue
        .update_note(newer, "Tavern", "Behind the vault", 2)
        .unwrap();

    let search = |session, text: &str| {
        ids(
            &catalogue,
            &NoteQuery {
                campaign,
                session,
                character: None,
                text: Some(text.into()),
            },
        )
    };
    assert_eq!(search(None, " VAULT "), [newer, older]);
    assert_eq!(search(Some(session), "vault"), [older]);
    // Not older wildcard, and no match across the title and body.
    assert_eq!(search(None, "%"), [older]);
    assert!(search(None, "vault100").is_empty());
    assert_eq!(search(None, "  "), [newer, older]);
}

#[test]
fn a_note_moves_only_within_its_campaign() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    let (_, elsewhere) = campaign_with_session(&catalogue);
    let note = catalogue.create_note(campaign, None, None, 1).unwrap().id;
    catalogue.move_note(note, Some(session), None).unwrap();
    assert_eq!(catalogue.note(note).unwrap().session_id, Some(session));
    assert!(matches!(
        catalogue.move_note(note, Some(elsewhere), None),
        Err(Error::SessionNotFound(_))
    ));
    assert!(matches!(
        catalogue.create_note(campaign, Some(elsewhere), None, 1),
        Err(Error::SessionNotFound(_))
    ));
    catalogue.move_note(note, None, None).unwrap();
    assert_eq!(catalogue.note(note).unwrap().session_id, None);
}

#[test]
fn a_note_can_be_about_a_character_of_its_campaign() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&catalogue);
    let (other, _) = campaign_with_session(&catalogue);
    let details = Default::default();
    let character = catalogue.create_character(campaign, &details).unwrap();
    let stranger = catalogue.create_character(other, &details).unwrap();

    let about = catalogue
        .create_note(campaign, None, Some(character), 1)
        .unwrap()
        .id;
    let plain = catalogue.create_note(campaign, None, None, 2).unwrap().id;
    let query = NoteQuery {
        character: Some(character),
        ..NoteQuery::campaign(campaign)
    };
    assert_eq!(ids(&catalogue, &query), [about]);
    catalogue
        .move_note(plain, Some(session), Some(character))
        .unwrap();
    assert_eq!(ids(&catalogue, &query), [plain, about]);
    assert!(matches!(
        catalogue.move_note(plain, None, Some(stranger)),
        Err(Error::CharacterNotFound(_))
    ));
    assert_eq!(catalogue.note(plain).unwrap().session_id, Some(session));
}

#[test]
fn a_deleted_note_is_gone() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let note = catalogue.create_note(campaign, None, None, 1).unwrap().id;
    catalogue.delete_note(note).unwrap();
    for result in [
        catalogue.delete_note(note),
        catalogue.update_note(note, "", "", 1),
        catalogue.move_note(note, None, None),
    ] {
        assert!(matches!(result, Err(Error::NoteNotFound(_))));
    }
}

#[test]
fn a_note_can_be_made_private_without_moving_in_the_list() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let campaign = catalogue.create_campaign("c").unwrap();
    let older = catalogue.create_note(campaign, None, None, 1).unwrap();
    let newer = catalogue.create_note(campaign, None, None, 2).unwrap();
    assert!(!older.is_private);

    catalogue.set_note_private(older.id, true).unwrap();
    assert!(catalogue.note(older.id).unwrap().is_private);
    assert!(!catalogue.note(newer.id).unwrap().is_private);
    assert_eq!(
        ids(&catalogue, &NoteQuery::campaign(campaign)),
        [newer.id, older.id]
    );
    catalogue.update_note(older.id, "Title", "Body", 3).unwrap();
    assert!(catalogue.note(older.id).unwrap().is_private);
    catalogue.set_note_private(older.id, false).unwrap();
    assert!(!catalogue.note(older.id).unwrap().is_private);
    assert!(matches!(
        catalogue.set_note_private(99, true),
        Err(Error::NoteNotFound(99))
    ));
}
