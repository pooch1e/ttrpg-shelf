//! Ready-made campaign records for the assistant's tests.

use super::{CampaignRecords, Ending, Exchange, Sources};
use crate::{Character, CharacterDetails, Note, RecapAudience, Session, SessionDetails};

/// A campaign with a name and nothing else.
pub fn glass_waste() -> CampaignRecords {
    CampaignRecords {
        name: "Glass Waste".into(),
        ..CampaignRecords::default()
    }
}

/// A note last edited at a time equal to its ID, so higher IDs are newer.
pub fn note(id: i64, title: &str, body: &str) -> Note {
    Note {
        id,
        campaign_id: 1,
        session_id: None,
        character_id: None,
        title: title.into(),
        body: body.into(),
        updated_at: id,
        is_private: false,
        recap_for: None,
    }
}

pub fn recap(id: i64, session: i64, audience: RecapAudience, body: &str) -> Note {
    Note {
        session_id: Some(session),
        recap_for: Some(audience),
        ..note(id, &format!("Recap {id}"), body)
    }
}

pub fn session(id: i64, number: i64, title: &str) -> Session {
    Session {
        id,
        campaign_id: 1,
        details: SessionDetails {
            number,
            date: "2026-12-08".into(),
            title: title.into(),
        },
        has_recap_material: false,
    }
}

pub fn character(id: i64, name: &str) -> Character {
    Character {
        id,
        campaign_id: 1,
        details: CharacterDetails {
            name: name.into(),
            ..CharacterDetails::default()
        },
    }
}

pub fn exchange(question: &str, reply: &str) -> Exchange {
    Exchange {
        id: 0,
        question: question.into(),
        reply: reply.into(),
        ending: Ending::Finished,
        provider: "claude".into(),
        sources: Sources::default(),
    }
}
