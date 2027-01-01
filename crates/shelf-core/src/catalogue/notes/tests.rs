//! Tests for notes: their order, filters, moves and deletion.

use crate::catalogue::{Catalogue, Error, NoteQuery, SessionDetails};

fn campaign_with_session(cat: &Catalogue) -> (i64, i64) {
    let campaign = cat.create_campaign("c").unwrap();
    let details = SessionDetails {
        number: 1,
        date: "2026-12-01".into(),
        title: String::new(),
    };
    (campaign, cat.create_session(campaign, &details).unwrap())
}

fn ids(cat: &Catalogue, query: &NoteQuery) -> Vec<i64> {
    cat.notes(query)
        .unwrap()
        .into_iter()
        .map(|n| n.id)
        .collect()
}

#[test]
fn lists_newest_edit_first() {
    let cat = Catalogue::open_in_memory().unwrap();
    let campaign = cat.create_campaign("c").unwrap();
    let a = cat.create_note(campaign, None, 1).unwrap().id;
    let b = cat.create_note(campaign, None, 2).unwrap().id;
    assert_eq!(ids(&cat, &NoteQuery::campaign(campaign)), [b, a]);
    cat.update_note(a, "Title", "Body", 3).unwrap();
    assert_eq!(ids(&cat, &NoteQuery::campaign(campaign)), [a, b]);
    let note = cat.note(a).unwrap();
    assert_eq!((note.title.as_str(), note.body.as_str()), ("Title", "Body"));
}

#[test]
fn filters_by_session_and_by_text_in_title_or_body() {
    let cat = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&cat);
    let a = cat.create_note(campaign, Some(session), 1).unwrap().id;
    let b = cat.create_note(campaign, None, 2).unwrap().id;
    cat.update_note(a, "The Vault", "100% gold", 1).unwrap();
    cat.update_note(b, "Tavern", "Behind the vault", 2).unwrap();

    let search = |session, text: &str| {
        ids(
            &cat,
            &NoteQuery {
                campaign,
                session,
                text: Some(text.into()),
            },
        )
    };
    assert_eq!(search(None, " VAULT "), [b, a]);
    assert_eq!(search(Some(session), "vault"), [a]);
    // Not a wildcard, and no match across the title and body.
    assert_eq!(search(None, "%"), [a]);
    assert!(search(None, "vault100").is_empty());
    assert_eq!(search(None, "  "), [b, a]);
}

#[test]
fn a_note_moves_only_within_its_campaign() {
    let cat = Catalogue::open_in_memory().unwrap();
    let (campaign, session) = campaign_with_session(&cat);
    let (_, elsewhere) = campaign_with_session(&cat);
    let note = cat.create_note(campaign, None, 1).unwrap().id;
    cat.move_note(note, Some(session)).unwrap();
    assert_eq!(cat.note(note).unwrap().session_id, Some(session));
    assert!(matches!(
        cat.move_note(note, Some(elsewhere)),
        Err(Error::SessionNotFound(_))
    ));
    assert!(matches!(
        cat.create_note(campaign, Some(elsewhere), 1),
        Err(Error::SessionNotFound(_))
    ));
    cat.move_note(note, None).unwrap();
    assert_eq!(cat.note(note).unwrap().session_id, None);
}

#[test]
fn a_deleted_note_is_gone() {
    let cat = Catalogue::open_in_memory().unwrap();
    let campaign = cat.create_campaign("c").unwrap();
    let note = cat.create_note(campaign, None, 1).unwrap().id;
    cat.delete_note(note).unwrap();
    for result in [
        cat.delete_note(note),
        cat.update_note(note, "", "", 1),
        cat.move_note(note, None),
    ] {
        assert!(matches!(result, Err(Error::NoteNotFound(_))));
    }
}
