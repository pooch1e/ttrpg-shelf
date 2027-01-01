//! Ready-made records for tests that need one but don't care what's in it.

use super::SessionDetails;

/// An untitled session.
pub fn session_on(number: i64, date: &str) -> SessionDetails {
    SessionDetails {
        number,
        date: date.into(),
        title: String::new(),
    }
}
