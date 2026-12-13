//! shelf-core — the Tauri-independent heart of ttrpg-shelf: file identity,
//! library scanning and the SQLite catalogue. The desktop shell in `src-tauri`
//! (and later an R2/PWA server) depends on this crate.

pub mod hash;
