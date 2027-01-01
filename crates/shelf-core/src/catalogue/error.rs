//! Everything that can go wrong in the catalogue, worded for people to read.

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Migration(#[from] rusqlite_migration::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("no book with id {0}")]
    BookNotFound(String),
    #[error("no tag with id {0}")]
    TagNotFound(i64),
    #[error("no collection with id {0}")]
    CollectionNotFound(i64),
    #[error("names can't be empty")]
    EmptyName,
    #[error("a tag called \"{0}\" already exists")]
    TagNameTaken(String),
    #[error("a collection can't be moved inside itself")]
    CollectionCycle,
    #[error("no campaign with id {0}")]
    CampaignNotFound(i64),
    #[error("no session with id {0}")]
    SessionNotFound(i64),
    #[error("no note with id {0}")]
    NoteNotFound(i64),
    #[error("no character with id {0}")]
    CharacterNotFound(i64),
    #[error("a session needs a real date")]
    InvalidDate,
    #[error("that file isn't plain text")]
    NotText,
    #[error("there's no text in that transcript")]
    EmptyTranscript,
    #[error("this session has no transcript")]
    NoTranscript,
    #[error("this session has no recap to save")]
    NoRecapDraft,
}

pub type Result<T> = std::result::Result<T, Error>;
