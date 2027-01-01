//! Recorded replies, as the events a provider streams.

use serde_json::{Value, json};

pub fn start() -> (&'static str, Value) {
    let message = json!({
        "id": "1", "type": "message", "role": "assistant", "model": "m", "content": [],
        "stop_reason": null, "stop_sequence": null,
        "usage": { "input_tokens": 1, "output_tokens": 1 },
    });
    (
        "message_start",
        json!({ "type": "message_start", "message": message }),
    )
}

/// A reply always thinks first, and that must never be shown.
pub fn thinking() -> Vec<(&'static str, Value)> {
    vec![
        (
            "content_block_start",
            json!({
                "type": "content_block_start", "index": 0,
                "content_block": { "type": "thinking", "thinking": "", "signature": "" },
            }),
        ),
        (
            "content_block_delta",
            json!({
                "type": "content_block_delta", "index": 0,
                "delta": { "type": "thinking_delta", "thinking": "Hmm" },
            }),
        ),
        (
            "content_block_stop",
            json!({ "type": "content_block_stop", "index": 0 }),
        ),
        (
            "content_block_start",
            json!({
                "type": "content_block_start", "index": 1,
                "content_block": { "type": "text", "text": "" },
            }),
        ),
    ]
}

pub fn text(text: &str) -> (&'static str, Value) {
    (
        "content_block_delta",
        json!({
            "type": "content_block_delta", "index": 1,
            "delta": { "type": "text_delta", "text": text },
        }),
    )
}

pub fn end(reason: &str) -> Vec<(&'static str, Value)> {
    vec![
        (
            "content_block_stop",
            json!({ "type": "content_block_stop", "index": 1 }),
        ),
        (
            "message_delta",
            json!({
                "type": "message_delta",
                "delta": { "stop_reason": reason, "stop_sequence": null },
                "usage": { "output_tokens": 2 },
            }),
        ),
        ("message_stop", json!({ "type": "message_stop" })),
    ]
}

pub fn reply_of(pieces: &[&str], reason: &str) -> Vec<(&'static str, Value)> {
    let mut events = vec![start()];
    events.extend(thinking());
    events.extend(pieces.iter().map(|piece| text(piece)));
    events.extend(end(reason));
    events
}
