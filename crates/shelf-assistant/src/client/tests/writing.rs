//! Tests for writing: what's sent, and text arriving piece by piece.

use std::future::pending;

use anthropic::transport::mock::MockHttpClient;
use serde_json::json;
use shelf_core::assistant::Ending;

use super::recorded::reply_of;
use super::{client_for, prompt, reply, write};
use crate::{Job, Provider};

#[tokio::test]
async fn text_is_passed_on_as_it_arrives() {
    let server = MockHttpClient::new();
    server.push_events(reply_of(&["On the ", "ferry."], "end_turn"));
    let (written, pieces) = write(&server).await;
    assert_eq!(written, reply("On the ferry.", Ending::Finished));
    assert_eq!(pieces, ["On the ", "ferry."]);
}

#[tokio::test]
async fn the_campaign_goes_before_the_conversation_and_is_marked_to_remember() {
    let server = MockHttpClient::new();
    server.push_events(reply_of(&["Hi"], "end_turn"));
    write(&server).await.0.unwrap();
    let request = server.requests()[0].json();
    assert_eq!(request["model"], "some-model");
    assert_eq!(request["stream"], true);
    assert_eq!(
        request["system"],
        json!([
            { "type": "text", "text": "Be brief" },
            { "type": "text", "text": "<campaign>", "cache_control": { "type": "ephemeral" } },
        ])
    );
    let messages: Vec<(&str, &str)> = request["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            let text = message["content"].as_str();
            let text = text.or_else(|| message["content"][0]["text"].as_str());
            (message["role"].as_str().unwrap(), text.unwrap())
        })
        .collect();
    assert_eq!(
        messages,
        [("user", "Who?"), ("assistant", "Mira."), ("user", "Where?")]
    );
}

#[tokio::test]
async fn a_recap_may_be_longer_and_gets_more_thought() {
    let server = MockHttpClient::new();
    let client = client_for(Provider::Claude, &server);
    for job in [Job::Chat, Job::Recap] {
        server.push_events(reply_of(&["Hi"], "end_turn"));
        client
            .write("m", job, &prompt(), |_| {}, pending())
            .await
            .unwrap();
    }
    let [chat, recap] = [0, 1].map(|index| server.requests()[index].json());
    assert_eq!(chat["output_config"]["effort"], "low");
    assert_eq!(recap["output_config"]["effort"], "medium");
    assert!(recap["max_tokens"].as_i64() > chat["max_tokens"].as_i64());
}
