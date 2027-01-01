//! shelf-core — the Tauri-independent heart of ttrpg-shelf: file identity,
//! library scanning, the SQLite catalogue and ranged file reads. The desktop
//! shell in `src-tauri` (and later an R2/PWA server) depends on this crate.

pub mod assistant;
pub mod catalogue;
pub mod hash;
pub mod scan;
pub mod storage;

pub use catalogue::{
    Book, BookQuery, Campaign, Catalogue, Character, CharacterDetails, Collection, Combatant,
    Encounter, Error, Note, NoteQuery, RecapAudience, RecapDraft, Result, Root, ScanReport,
    Section, Session, SessionDetails, SortKey, Stat, Tag, TagMode, TagRef, TranscriptSummary,
};
