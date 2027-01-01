//! The client — sends requests to a provider. Both providers use the official
//! library for Claude, because DeepSeek accepts the same format.

use std::pin::pin;

use anthropic::types::messages::{
    CacheControl, EffortLevel, MessageCreateParams, MessageParam, OutputConfig, StopReason,
    TextBlockParam,
};
use anthropic::{Client, ClientBuilder};
use shelf_core::assistant::{Ending, Prompt};

use crate::{Problem, Provider};

pub struct ProviderClient {
    client: Client,
}

/// What a reply is for, which decides how long it may be and how hard to think.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Chat,
    Recap,
}

/// What came back, which can be less than was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub text: String,
    pub ending: Ending,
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

    /// Passes text on as it arrives, until the reply ends or `stop` does. Once
    /// any text has arrived it's kept, even if the connection then fails.
    pub async fn write(
        &self,
        model: &str,
        job: Job,
        prompt: &Prompt,
        mut on_text: impl FnMut(&str),
        stop: impl Future<Output = ()>,
    ) -> Result<Reply, Problem> {
        let params = message_params(model, job, prompt);
        let mut text = String::new();
        let outcome = self.receive(params, &mut text, &mut on_text, stop).await;
        let has_text = !text.trim().is_empty();
        let ending = match outcome {
            Ok(Outcome::Stopped) => Ending::Stopped,
            Ok(Outcome::Ended(Some(StopReason::Refusal))) => Ending::Declined,
            Err(problem) if !has_text => return Err(problem),
            _ if !has_text => return Err(Problem::Other("It sent an empty reply.".into())),
            Ok(Outcome::Ended(Some(
                StopReason::MaxTokens | StopReason::ModelContextWindowExceeded,
            ))) => Ending::CutShort,
            Ok(Outcome::Ended(Some(_))) => Ending::Finished,
            // A reply that simply ends is as incomplete as one whose connection failed.
            Ok(Outcome::Ended(None)) | Err(_) => Ending::Interrupted,
        };
        Ok(Reply { text, ending })
    }

    /// Adds the reply to `text` piece by piece, so that it's there even after a failure.
    async fn receive(
        &self,
        params: MessageCreateParams,
        text: &mut String,
        on_text: &mut impl FnMut(&str),
        stop: impl Future<Output = ()>,
    ) -> Result<Outcome, Problem> {
        let mut stop = pin!(stop);
        let call = self.client.messages().create_stream(params).accumulate();
        let mut stream = tokio::select! {
            biased;
            () = &mut stop => return Ok(Outcome::Stopped),
            started = call.into_future() => started?,
        };
        loop {
            let event = tokio::select! {
                biased;
                () = &mut stop => return Ok(Outcome::Stopped),
                event = stream.try_next() => event?,
            };
            let Some(event) = event else { break };
            if let Some(piece) = event.text_delta() {
                text.push_str(piece);
                on_text(piece);
            }
        }
        let message = stream.message_so_far();
        Ok(Outcome::Ended(
            message.and_then(|message| message.stop_reason.clone()),
        ))
    }
}

/// Why no more text is coming.
enum Outcome {
    Stopped,
    /// With the provider's reason, if it got as far as giving one.
    Ended(Option<StopReason>),
}

fn message_params(model: &str, job: Job, prompt: &Prompt) -> MessageCreateParams {
    let earlier = prompt.earlier.iter().flat_map(|(question, reply)| {
        [
            MessageParam::user(question.as_str()),
            MessageParam::assistant(reply.as_str()),
        ]
    });
    let messages: Vec<MessageParam> = earlier
        .chain([MessageParam::user(prompt.question.as_str())])
        .collect();
    // Hidden thinking counts towards the length too, so these are generous.
    let (longest_reply, effort) = match job {
        Job::Chat => (8_000, EffortLevel::Low),
        Job::Recap => (16_000, EffortLevel::Medium),
    };
    MessageCreateParams::new(model, messages, longest_reply)
        .system([
            TextBlockParam::new(prompt.instructions.as_str()),
            // Claude charges far less for text it remembers from the last few minutes.
            TextBlockParam::new(prompt.reference.as_str()).cache_control(CacheControl::ephemeral()),
        ])
        .output_config(OutputConfig::new().effort(effort))
}

#[cfg(test)]
mod tests;
