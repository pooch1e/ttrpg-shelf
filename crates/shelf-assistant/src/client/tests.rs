//! Tests for the client, against recorded replies. Nothing here reaches a
//! real provider.

use anthropic::Client;
use anthropic::transport::TransportError;
use anthropic::transport::mock::{InstantSleep, MockHttpClient};
use serde_json::json;

use super::ProviderClient;
use crate::{Problem, Provider};

fn client_for(provider: Provider, server: &MockHttpClient) -> ProviderClient {
    let builder = Client::builder()
        .http_client(server.clone())
        .async_sleep(InstantSleep::new());
    ProviderClient::build(builder, provider, "test-key").unwrap()
}

fn error_body(error_type: &str, message: &str) -> String {
    json!({ "type": "error", "error": { "type": error_type, "message": message } }).to_string()
}

/// What a check reports when the provider answers with this error, however often it's asked.
async fn problem_for(status: u16, error_type: &str, message: &str) -> Problem {
    let server = MockHttpClient::new();
    for _ in 0..2 {
        server.push_json(status, error_body(error_type, message));
    }
    client_for(Provider::Claude, &server)
        .check("any-model")
        .await
        .unwrap_err()
}

#[tokio::test]
async fn a_check_sends_the_key_to_the_right_company() {
    let addresses = [
        (Provider::Claude, "https://api.anthropic.com/v1/messages"),
        (
            Provider::DeepSeek,
            "https://api.deepseek.com/anthropic/v1/messages",
        ),
    ];
    for (provider, address) in addresses {
        let server = MockHttpClient::new();
        let reply = json!({
            "id": "1", "type": "message", "role": "assistant", "model": "any-model",
            "content": [], "stop_reason": "max_tokens", "stop_sequence": null,
            "usage": { "input_tokens": 1, "output_tokens": 1 },
        });
        server.push_json(200, reply.to_string());
        client_for(provider, &server)
            .check("any-model")
            .await
            .unwrap();
        let requests = server.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].uri.to_string(), address);
        assert_eq!(requests[0].headers["authorization"], "Bearer test-key");
    }
}

#[tokio::test]
async fn a_refused_key_is_its_own_problem() {
    let refused = problem_for(401, "authentication_error", "invalid x-api-key").await;
    assert_eq!(refused, Problem::KeyRefused);
    let forbidden = problem_for(403, "permission_error", "not allowed").await;
    assert_eq!(forbidden, Problem::KeyRefused);
}

#[tokio::test]
async fn running_out_of_credit_is_its_own_problem() {
    let billing = problem_for(402, "billing_error", "Insufficient Balance").await;
    assert_eq!(billing, Problem::NoCredit);
    // Claude has also reported it as a bad request.
    let message = "Your credit balance is too low to access the Anthropic API.";
    let bad_request = problem_for(400, "invalid_request_error", message).await;
    assert_eq!(bad_request, Problem::NoCredit);
}

#[tokio::test]
async fn a_busy_provider_is_its_own_problem() {
    for (status, error_type) in [
        (429, "rate_limit_error"),
        (500, "api_error"),
        (503, "overloaded_error"),
        (529, "overloaded_error"),
    ] {
        assert_eq!(problem_for(status, error_type, "").await, Problem::Busy);
    }
}

#[tokio::test]
async fn too_much_text_is_its_own_problem() {
    let message = "prompt is too long: 1000001 tokens > 1000000 maximum";
    let too_long = problem_for(400, "invalid_request_error", message).await;
    assert_eq!(too_long, Problem::TooLong);
    let too_large = problem_for(413, "request_too_large", "").await;
    assert_eq!(too_large, Problem::TooLong);
}

#[tokio::test]
async fn anything_else_shows_what_the_provider_said() {
    let missing = problem_for(404, "not_found_error", "model: any-model").await;
    assert_eq!(missing, Problem::Other("model: any-model".into()));
}

#[tokio::test]
async fn no_connection_is_its_own_problem() {
    let server = MockHttpClient::new();
    for _ in 0..2 {
        server.push_error(TransportError::connect("no route"));
    }
    let problem = client_for(Provider::Claude, &server)
        .check("any-model")
        .await;
    assert_eq!(problem, Err(Problem::Offline));
}

#[test]
fn a_key_that_cannot_be_sent_is_refused() {
    let client = ProviderClient::new(Provider::Claude, "two\nlines");
    assert!(matches!(client, Err(Problem::KeyRefused)));
}
