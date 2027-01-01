//! The assistant — decides what text goes to a language model, and makes sense
//! of what comes back. Nothing here touches the network or the database, so
//! every rule about what may be sent can be tested directly.

mod campaign_text;
mod chat;
mod instructions;
mod recap;
mod relevance;
mod size;
mod sources;
#[cfg(test)]
mod test_campaign;

pub use campaign_text::CampaignRecords;
pub use chat::chat_prompt;
pub use recap::{RecapParts, recap_prompt, split_recap};
pub use sources::Sources;

use serde::{Deserialize, Serialize};

/// The most tokens in one question, by our own guess. Claude's cheapest model
/// costs five times as much once a request passes 100,000.
pub const CHAT_LIMIT: usize = 90_000;

/// The most tokens in one recap. Every model offered takes a million, and this
/// leaves room for the guess to be wrong.
pub const RECAP_LIMIT: usize = 600_000;

/// Everything to send with one request, in the order it's sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// What the assistant is for. The same every time.
    pub instructions: String,
    /// What it can look things up in. Empty when there's nothing to send.
    pub reference: String,
    /// The conversation so far, oldest first. Each is a question and its reply.
    pub earlier: Vec<(String, String)>,
    pub question: String,
}

/// One question and what came back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exchange {
    pub id: i64,
    pub question: String,
    /// Empty when the assistant declined or was stopped before it wrote anything.
    pub reply: String,
    pub ending: Ending,
    /// Which provider replied, by its ID.
    pub provider: String,
    pub sources: Sources,
}

/// How a reply ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Ending {
    Finished,
    /// Someone pressed Stop.
    Stopped,
    /// It reached the length limit.
    CutShort,
    /// The connection failed part-way through.
    Interrupted,
    /// The provider wouldn't answer.
    Declined,
}

/// The text can't be made to fit, whatever is left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooLong;
