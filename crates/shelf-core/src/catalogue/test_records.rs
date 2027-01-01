//! Ready-made records for tests that need one but don't care what's in it.

use super::{Catalogue, SessionDetails};

/// The IDs of a campaign and its first session.
pub fn campaign_with_session(catalogue: &Catalogue) -> (i64, i64) {
    let campaign = catalogue.create_campaign("c").unwrap();
    let session = catalogue
        .create_session(campaign, &session_on(1, "2026-12-01"))
        .unwrap();
    (campaign, session)
}

/// An untitled session.
pub fn session_on(number: i64, date: &str) -> SessionDetails {
    SessionDetails {
        number,
        date: date.into(),
        title: String::new(),
    }
}
