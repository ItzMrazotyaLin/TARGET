//! Cheap token estimation used for the context meter.
//!
//! Exact tokenisation depends on the model, so the interface shows a stable
//! estimate: roughly four ASCII characters per token and two non-ASCII
//! characters per token (Cyrillic, CJK, and so on).

use crate::sessions::StoredMessage;

pub fn estimate(text: &str) -> u64 {
    let mut ascii = 0u64;
    let mut wide = 0u64;
    for ch in text.chars() {
        if ch.is_ascii() {
            ascii += 1;
        } else {
            wide += 1;
        }
    }
    ((ascii + 3) / 4 + (wide + 1) / 2 + 1).max(1)
}

pub fn estimate_messages(messages: &[StoredMessage]) -> u64 {
    messages
        .iter()
        .map(|message| {
            let mut total = estimate(&message.content) + 6;
            if let Some(tool_calls) = &message.tool_calls {
                total += estimate(&tool_calls.to_string());
            }
            total
        })
        .sum()
}

pub fn format_tokens(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}k", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}
