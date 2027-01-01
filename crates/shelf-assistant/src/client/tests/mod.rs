//! Tests for the client, against recorded replies. Nothing here reaches a real
//! provider.

mod checking;
mod endings;
mod recorded;
mod writing;

use std::future::pending;

use anthropic::Client;
use anthropic::transport::mock::{InstantSleep, MockHttpClient};
use serde_json::json;
use shelf_core::assistant::{Ending, Prompt};

use super::ProviderClient;
use crate::{Job, Problem, Provider, Reply};

fn client_for(provider: Provider, server: &MockHttpClient) -> ProviderClient {
    let builder = Client::builder()
        .http_client(server.clone())
        .async_sleep(InstantSleep::new());
    ProviderClient::build(builder, provider, "test-key").unwrap()
}

fn error_body(error_type: &str, message: &str) -> String {
    json!({ "type": "error", "error": { "type": error_type, "message": message } }).to_string()
}

fn prompt() -> Prompt {
    Prompt {
        instructions: "Be brief".into(),
        reference: "<campaign>".into(),
        earlier: vec![("Who?".into(), "Mira.".into())],
        question: "Where?".into(),
    }
}

/// Writes a reply, and returns it with the pieces that were passed on.
async fn write(server: &MockHttpClient) -> (Result<Reply, Problem>, Vec<String>) {
    let mut pieces = Vec::new();
    let reply = client_for(Provider::Claude, server)
        .write(
            "some-model",
            Job::Chat,
            &prompt(),
            |piece| pieces.push(piece.to_owned()),
            pending(),
        )
        .await;
    (reply, pieces)
}

fn reply(text: &str, ending: Ending) -> Result<Reply, Problem> {
    Ok(Reply {
        text: text.into(),
        ending,
    })
}
