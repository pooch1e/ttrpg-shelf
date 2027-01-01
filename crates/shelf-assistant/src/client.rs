//! The client — sends requests to a provider. Both providers use the official
//! library for Claude, because DeepSeek accepts the same format.

use anthropic::types::messages::{MessageCreateParams, MessageParam};
use anthropic::{Client, ClientBuilder};

use crate::{Problem, Provider};

pub struct ProviderClient {
    client: Client,
}

/// Enough for a provider to start answering, which is all a check needs.
const CHECK_TOKENS: i64 = 16;

impl ProviderClient {
    pub fn new(provider: Provider, key: &str) -> Result<Self, Problem> {
        Self::build(Client::builder(), provider, key)
    }

    fn build(builder: ClientBuilder, provider: Provider, key: &str) -> Result<Self, Problem> {
        let client = builder
            .base_url(provider.url())
            .api_key(key)
            .max_retries(1)
            .build()
            // The address is ours, so it's the key that can't be sent.
            .map_err(|_| Problem::KeyRefused)?;
        Ok(Self { client })
    }

    /// Sends a very short message, which is the only way to find out about credit as well as the key.
    pub async fn check(&self, model: &str) -> Result<(), Problem> {
        let params = MessageCreateParams::new(model, [MessageParam::user("Hello")], CHECK_TOKENS);
        self.client.messages().create(params).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
