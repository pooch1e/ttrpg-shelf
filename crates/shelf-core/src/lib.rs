//! shelf-core — the Tauri-independent heart of ttrpg-shelf: file identity,
//! library scanning, the SQLite catalogue and ranged file reads. The desktop
//! shell in `src-tauri` (and later an R2/PWA server) depends on this crate.

pub mod catalogue;
pub mod hash;
pub mod scan;
pub mod storage;

pub use catalogue::{
    Book, BookQuery, Catalogue, Collection, Error, Result, Root, ScanReport, SortKey, Tag, TagMode,
    TagRef,
};
