//! Tests for how replies end, and what's kept when one doesn't finish.

use std::future::ready;

use anthropic::transport::TransportError;
use anthropic::transport::mock::MockHttpClient;
use serde_json::json;
use shelf_core::assistant::Ending;

use super::recorded::{reply_of, start, text, thinking};
use super::{client_for, error_body, prompt, reply, write};
use crate::{Job, Problem, Provider};

#[tokio::test]
async fn a_reply_says_when_it_was_cut_short_or_declined() {
    for (reason, ending) in [
        ("max_tokens", Ending::CutShort),
        ("model_context_window_exceeded", Ending::CutShort),
        ("refusal", Ending::Declined),
        ("stop_sequence", Ending::Finished),
    ] {
        let server = MockHttpClient::new();
        server.push_events(reply_of(&["Once"], reason));
        assert_eq!(write(&server).await.0, reply("Once", ending));
    }
    let server = MockHttpClient::new();
    server.push_events(reply_of(&[], "refusal"));
    assert_eq!(write(&server).await.0, reply("", Ending::Declined));
}

#[tokio::test]
async fn an_empty_reply_is_a_problem() {
    for reason in ["end_turn", "max_tokens"] {
        let server = MockHttpClient::new();
        server.push_events(reply_of(&[" \n"], reason));
        assert!(matches!(write(&server).await.0, Err(Problem::Other(_))));
    }
}

#[tokio::test]
async fn a_lost_connection_keeps_what_arrived() {
    let server = MockHttpClient::new();
    let mut events = vec![start()];
    events.extend(thinking());
    server.push_events_then_error(events.clone(), TransportError::io("reset"));
    assert_eq!(write(&server).await.0, Err(Problem::Offline));

    events.push(text("Half a"));
    server.push_events_then_error(events.clone(), TransportError::io("reset"));
    assert_eq!(write(&server).await.0, reply("Half a", Ending::Interrupted));

    // Ending early without an error is just as incomplete.
    server.push_events(events);
    assert_eq!(write(&server).await.0, reply("Half a", Ending::Interrupted));
}

#[tokio::test]
async fn a_problem_before_any_text_is_reported() {
    let server = MockHttpClient::new();
    server.push_json(401, error_body("authentication_error", "no"));
    assert_eq!(write(&server).await.0, Err(Problem::KeyRefused));

    let overloaded = json!({
        "type": "error", "error": { "type": "overloaded_error", "message": "Overloaded" },
    });
    server.push_events([start(), ("error", overloaded)]);
    assert_eq!(write(&server).await.0, Err(Problem::Busy));
}

#[tokio::test]
async fn stopping_keeps_what_arrived() {
    let server = MockHttpClient::new();
    server.push_stall();
    let client = client_for(Provider::Claude, &server);
    let stopped = client
        .write("m", Job::Chat, &prompt(), |_| {}, ready(()))
        .await;
    assert_eq!(stopped, reply("", Ending::Stopped));

    server.push_events(reply_of(&["Half ", "a reply"], "end_turn"));
    let (press_stop, stop_pressed) = tokio::sync::oneshot::channel();
    let mut press_stop = Some(press_stop);
    let stopped = client
        .write(
            "m",
            Job::Chat,
            &prompt(),
            |_| {
                press_stop.take().map(|press| press.send(()));
            },
            async { stop_pressed.await.unwrap() },
        )
        .await;
    assert_eq!(stopped, reply("Half ", Ending::Stopped));
}
