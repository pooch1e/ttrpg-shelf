//! Tests for transcripts: what counts as text, replacing one, and when it goes.

use super::TranscriptSummary;
use crate::catalogue::test_records::campaign_with_session;
use crate::catalogue::{Catalogue, Error};

#[test]
fn a_transcript_is_summarised_and_can_be_replaced() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (_, session) = campaign_with_session(&catalogue);
    assert_eq!(catalogue.transcript(session).unwrap(), None);

    catalogue
        .save_transcript(session, "first.md", b"Hello there", 1)
        .unwrap();
    catalogue
        .save_transcript(
            session,
            "second.txt",
            "Mira:  żółw\n\nSam: yes".as_bytes(),
            2,
        )
        .unwrap();
    assert_eq!(
        catalogue.transcript(session).unwrap(),
        Some(TranscriptSummary {
            file_name: "second.txt".into(),
            word_count: 4,
            imported_at: 2,
        })
    );
    assert_eq!(
        catalogue.transcript_text(session).unwrap(),
        "Mira:  żółw\n\nSam: yes"
    );
}

#[test]
fn a_transcript_goes_when_deleted_or_with_its_session() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (_, session) = campaign_with_session(&catalogue);
    catalogue.save_transcript(session, "a", b"Hi", 1).unwrap();
    catalogue.delete_transcript(session).unwrap();
    assert_eq!(catalogue.transcript(session).unwrap(), None);
    for result in [
        catalogue.delete_transcript(session),
        catalogue.transcript_text(session).map(|_| ()),
    ] {
        assert!(matches!(result, Err(Error::NoTranscript)));
    }

    catalogue.save_transcript(session, "a", b"Hi", 1).unwrap();
    catalogue.delete_session(session).unwrap();
    assert_eq!(catalogue.transcript(session).unwrap(), None);
    assert!(matches!(
        catalogue.save_transcript(session, "a", b"Hi", 1),
        Err(Error::SessionNotFound(_))
    ));
}

#[test]
fn a_file_that_is_not_text_is_refused_and_changes_nothing() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (_, session) = campaign_with_session(&catalogue);
    catalogue.save_transcript(session, "a", b"Keep", 1).unwrap();
    for not_text in [&b"\x89PNG\r\n\x1a\n"[..], b"ID3\x04\x00\x00", b"caf\xe9"] {
        assert!(matches!(
            catalogue.save_transcript(session, "b", not_text, 2),
            Err(Error::NotText)
        ));
    }
    for empty in [&b""[..], b" \n\t"] {
        assert!(matches!(
            catalogue.save_transcript(session, "b", empty, 2),
            Err(Error::EmptyTranscript)
        ));
    }
    assert_eq!(catalogue.transcript_text(session).unwrap(), "Keep");
}

#[test]
fn the_mark_some_apps_put_first_is_removed() {
    let catalogue = Catalogue::open_in_memory().unwrap();
    let (_, session) = campaign_with_session(&catalogue);
    catalogue
        .save_transcript(session, "a", b"\xef\xbb\xbfHello", 1)
        .unwrap();
    assert_eq!(catalogue.transcript_text(session).unwrap(), "Hello");
}
