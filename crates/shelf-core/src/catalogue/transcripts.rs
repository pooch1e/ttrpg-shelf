//! Transcripts — what was said in a session, as text made by another app. Each
//! session has at most one. They can be very long, so the interface only ever
//! gets a summary.

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use super::{Catalogue, Error, Result, ensure_row_changed};

/// Enough about a transcript to recognise it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptSummary {
    pub file_name: String,
    pub word_count: i64,
    pub imported_at: i64,
}

impl Catalogue {
    pub fn transcript(&self, session: i64) -> Result<Option<TranscriptSummary>> {
        let summary = self
            .conn
            .query_row(
                "SELECT file_name, word_count, imported_at FROM transcripts WHERE session_id = ?1",
                params![session],
                |row| {
                    Ok(TranscriptSummary {
                        file_name: row.get(0)?,
                        word_count: row.get(1)?,
                        imported_at: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(summary)
    }

    pub fn transcript_text(&self, session: i64) -> Result<String> {
        self.conn
            .query_row(
                "SELECT text FROM transcripts WHERE session_id = ?1",
                params![session],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::NoTranscript)
    }

    /// Saves a transcript in place of any other for that session.
    pub fn save_transcript(
        &self,
        session: i64,
        file_name: &str,
        contents: &[u8],
        now: i64,
    ) -> Result<()> {
        self.ensure_session_exists(session)?;
        let text = read_text(contents)?;
        self.conn.execute(
            "REPLACE INTO transcripts (session_id, file_name, text, word_count, imported_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                session,
                file_name,
                text,
                text.split_whitespace().count() as i64,
                now
            ],
        )?;
        Ok(())
    }

    pub fn delete_transcript(&self, session: i64) -> Result<()> {
        let deleted = self.conn.execute(
            "DELETE FROM transcripts WHERE session_id = ?1",
            params![session],
        )?;
        ensure_row_changed(deleted, Error::NoTranscript)
    }
}

/// Some files that aren't text are still valid UTF-8, but text never has a zero byte.
fn read_text(contents: &[u8]) -> Result<&str> {
    let text = std::str::from_utf8(contents).map_err(|_| Error::NotText)?;
    if text.contains('\0') {
        return Err(Error::NotText);
    }
    let text = text.trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return Err(Error::EmptyTranscript);
    }
    Ok(text)
}

#[cfg(test)]
mod tests;
