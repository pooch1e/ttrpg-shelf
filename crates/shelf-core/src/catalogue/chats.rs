//! Chats — each campaign's conversation with the assistant, and the brief that
//! goes with every question.

use rusqlite::{OptionalExtension, Row, params};

use super::{Catalogue, Error, NoteQuery, Result, ensure_row_changed, json_column};
use crate::assistant::{CampaignRecords, Exchange};

impl Catalogue {
    /// What the assistant should always know about a campaign. Empty to start with.
    pub fn brief(&self, campaign: i64) -> Result<String> {
        self.conn
            .query_row(
                "SELECT brief FROM campaigns WHERE id = ?1",
                params![campaign],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::CampaignNotFound(campaign))
    }

    pub fn set_brief(&self, campaign: i64, brief: &str) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE campaigns SET brief = ?2 WHERE id = ?1",
            params![campaign, brief],
        )?;
        ensure_row_changed(changed, Error::CampaignNotFound(campaign))
    }

    /// A campaign's conversation, oldest first.
    pub fn chat(&self, campaign: i64) -> Result<Vec<Exchange>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, question, reply, ending, provider, sources FROM chat_exchanges
             WHERE campaign_id = ?1 ORDER BY id",
        )?;
        let exchanges = stmt
            .query_map(params![campaign], exchange_from_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(exchanges)
    }

    /// Adds to the conversation, and returns it with its new ID.
    pub fn add_exchange(&self, campaign: i64, exchange: Exchange, now: i64) -> Result<Exchange> {
        self.ensure_campaign_exists(campaign)?;
        self.conn.execute(
            "INSERT INTO chat_exchanges
                 (campaign_id, question, reply, ending, provider, sources, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                campaign,
                exchange.question,
                exchange.reply,
                serde_json::to_string(&exchange.ending)?,
                exchange.provider,
                serde_json::to_string(&exchange.sources)?,
                now
            ],
        )?;
        Ok(Exchange {
            id: self.conn.last_insert_rowid(),
            ..exchange
        })
    }

    pub fn clear_chat(&self, campaign: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM chat_exchanges WHERE campaign_id = ?1",
            params![campaign],
        )?;
        Ok(())
    }

    /// Everything a request can be built from, private notes included.
    pub fn campaign_records(&self, campaign: i64) -> Result<CampaignRecords> {
        let name = self
            .conn
            .query_row(
                "SELECT name FROM campaigns WHERE id = ?1",
                params![campaign],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::CampaignNotFound(campaign))?;
        Ok(CampaignRecords {
            name,
            brief: self.brief(campaign)?,
            characters: self.characters(campaign)?,
            sessions: self.sessions(campaign)?,
            notes: self.notes(&NoteQuery::campaign(campaign))?,
        })
    }
}

fn exchange_from_row(row: &Row) -> rusqlite::Result<Exchange> {
    Ok(Exchange {
        id: row.get(0)?,
        question: row.get(1)?,
        reply: row.get(2)?,
        ending: json_column(row, 3)?,
        provider: row.get(4)?,
        sources: json_column(row, 5)?,
    })
}

#[cfg(test)]
mod tests;
