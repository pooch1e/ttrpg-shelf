//! Recap — builds the request that turns a transcript into a recap, and splits
//! the reply into the part for players and the part for the GM.

use super::campaign_text::CampaignText;
use super::size::estimate_tokens;
use super::{CampaignRecords, Prompt, TooLong, instructions};

const PLAYERS_HEADING: &str = "for players";
const GM_HEADING: &str = "for the gm";

/// Sends the transcript with the brief, the characters and who plays them, and
/// that session's own notes.
pub fn recap_prompt(
    records: &CampaignRecords,
    session: i64,
    transcript: &str,
    limit: usize,
) -> Result<Prompt, TooLong> {
    let prompt = Prompt {
        instructions: instructions::RECAP.to_owned(),
        reference: CampaignText::for_recap(records, session).write(),
        earlier: Vec::new(),
        question: format!("<transcript>\n{transcript}\n</transcript>\n\nWrite the recap."),
    };
    let size: usize = [&prompt.instructions, &prompt.reference, &prompt.question]
        .iter()
        .map(|text| estimate_tokens(text))
        .sum();
    if size > limit {
        return Err(TooLong);
    }
    Ok(prompt)
}

/// The two parts of a recap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecapParts {
    pub players: String,
    pub gm: String,
}

/// Anything short of a clear split goes to the GM, so that nothing secret can
/// reach the players by accident.
pub fn split_recap(reply: &str) -> RecapParts {
    let lines: Vec<&str> = reply.lines().collect();
    let headings: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| (index, heading_text(line)))
        .filter(|(_, text)| text == PLAYERS_HEADING || text == GM_HEADING)
        .collect();
    if let [(players_line, first), (gm_line, second)] = &headings[..]
        && first == PLAYERS_HEADING
        && second == GM_HEADING
        && lines[..*players_line]
            .iter()
            .all(|line| line.trim().is_empty())
    {
        let join = |lines: &[&str]| lines.join("\n").trim().to_owned();
        return RecapParts {
            players: join(&lines[players_line + 1..*gm_line]),
            gm: join(&lines[gm_line + 1..]),
        };
    }
    RecapParts {
        players: String::new(),
        gm: reply.to_owned(),
    }
}

/// A line without the decoration models put round headings.
fn heading_text(line: &str) -> String {
    line.trim_matches(|character: char| !character.is_alphanumeric())
        .to_lowercase()
}

#[cfg(test)]
mod tests;
