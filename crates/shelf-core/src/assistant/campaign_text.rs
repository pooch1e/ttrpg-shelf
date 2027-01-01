//! Campaign text — writes a campaign's records out for a language model to
//! read. Private notes stop here: nothing later in the process sees them.

use std::fmt::Write;

use crate::{Character, Note, RecapAudience, Session};

/// What a request is built from, as it is in the database.
#[derive(Debug, Default, Clone)]
pub struct CampaignRecords {
    pub name: String,
    pub brief: String,
    pub characters: Vec<Character>,
    pub sessions: Vec<Session>,
    /// All of them, private ones included.
    pub notes: Vec<Note>,
}

/// The same records as text, in pieces so that some can be left out.
pub struct CampaignText {
    name: String,
    pub brief: String,
    pub characters: Vec<Piece>,
    /// Oldest session first.
    pub recaps: Vec<Piece>,
    /// In the order they were created, so that editing one doesn't move the rest.
    pub notes: Vec<Piece>,
}

/// One record, ready to send.
pub struct Piece {
    /// What to call it when listing what was sent.
    pub title: String,
    pub text: String,
    pub updated_at: i64,
}

impl CampaignText {
    pub fn new(records: &CampaignRecords) -> Self {
        let mut shareable: Vec<&Note> = records
            .notes
            .iter()
            .filter(|note| !note.is_private && !is_blank(note))
            .collect();
        shareable.sort_by_key(|note| note.id);
        let (mut recaps, notes): (Vec<_>, Vec<_>) = shareable
            .into_iter()
            .partition(|note| note.recap_for.is_some());
        recaps.sort_by_key(|note| {
            find_session(records, note)
                .map(|session| (session.details.number, session.details.date.clone()))
        });
        Self {
            name: records.name.clone(),
            brief: records.brief.trim().to_owned(),
            characters: records
                .characters
                .iter()
                .map(|character| character_piece(character, ""))
                .collect(),
            recaps: pieces(records, &recaps),
            notes: pieces(records, &notes),
        }
    }

    /// What helps with one session's recap: its own notes, and who plays whom. An
    /// older recap of it is left out, so that it isn't just repeated.
    pub fn for_recap(records: &CampaignRecords, session: i64) -> Self {
        let notes = records
            .notes
            .iter()
            .filter(|note| note.session_id == Some(session) && note.recap_for.is_none());
        Self {
            characters: records
                .characters
                .iter()
                .map(|character| character_piece(character, &character.details.player))
                .collect(),
            ..Self::new(&CampaignRecords {
                notes: notes.cloned().collect(),
                ..records.clone()
            })
        }
    }

    pub fn write(&self) -> String {
        let mut text = format!("<campaign name=\"{}\">\n", attribute(&self.name));
        if !self.brief.is_empty() {
            let _ = writeln!(text, "<brief>\n{}\n</brief>", self.brief);
        }
        for piece in self
            .characters
            .iter()
            .chain(&self.recaps)
            .chain(&self.notes)
        {
            text.push_str(&piece.text);
        }
        text.push_str("</campaign>");
        text
    }
}

fn is_blank(note: &Note) -> bool {
    note.title.trim().is_empty() && note.body.trim().is_empty()
}

fn find_session<'a>(records: &'a CampaignRecords, note: &Note) -> Option<&'a Session> {
    records
        .sessions
        .iter()
        .find(|session| Some(session.id) == note.session_id)
}

/// `player` is their own name, or nothing when it isn't needed. Some people type
/// an email address there instead, which is never sent.
fn character_piece(character: &Character, player: &str) -> Piece {
    let details = &character.details;
    let title = or_default(&details.name, "Unnamed character");
    let mut text = format!("<character name=\"{}\"", attribute(&title));
    if !player.is_empty() && !player.contains('@') {
        let _ = write!(text, " player=\"{}\"", attribute(player));
    }
    text.push_str(">\n");
    for stat in &details.stats {
        if !(stat.label.is_empty() && stat.value.is_empty()) {
            let _ = writeln!(text, "{}: {}", stat.label, stat.value);
        }
    }
    for section in &details.sections {
        if !(section.title.is_empty() && section.body.is_empty()) {
            let _ = writeln!(text, "{}:\n{}", section.title, section.body.trim());
        }
    }
    text.push_str("</character>\n");
    Piece {
        title,
        text,
        updated_at: 0,
    }
}

fn pieces(records: &CampaignRecords, notes: &[&Note]) -> Vec<Piece> {
    notes.iter().map(|note| note_piece(records, note)).collect()
}

fn note_piece(records: &CampaignRecords, note: &Note) -> Piece {
    let title = or_default(&note.title, "Untitled note");
    let (tag, mut opening) = match note.recap_for {
        None => ("note", format!("<note title=\"{}\"", attribute(&title))),
        Some(RecapAudience::Players) => ("recap", "<recap for=\"players\"".to_owned()),
        Some(RecapAudience::Gm) => ("recap", "<recap for=\"the game master\"".to_owned()),
    };
    if let Some(session) = find_session(records, note) {
        let label = attribute(&session_label(session));
        let _ = write!(opening, " session=\"{label}\"");
    }
    let subject = records
        .characters
        .iter()
        .find(|character| Some(character.id) == note.character_id);
    if let Some(character) = subject {
        let _ = write!(opening, " about=\"{}\"", attribute(&character.details.name));
    }
    let body = note.body.trim();
    let line_end = if body.is_empty() { "" } else { "\n" };
    Piece {
        text: format!("{opening}>\n{body}{line_end}</{tag}>\n"),
        title,
        updated_at: note.updated_at,
    }
}

fn session_label(session: &Session) -> String {
    let details = &session.details;
    let mut label = format!("Session {}, {}", details.number, details.date);
    if !details.title.is_empty() {
        let _ = write!(label, ", {}", details.title);
    }
    label
}

fn or_default(text: &str, default: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() { default } else { trimmed }.to_owned()
}

/// Makes text safe to put between double quotes.
fn attribute(text: &str) -> String {
    text.replace('"', "'")
}

#[cfg(test)]
mod tests;
