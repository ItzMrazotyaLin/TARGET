//! Events streamed from the agent loop to the interface.

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatEvent {
    UserMessage {
        message: Value,
    },
    TurnStart {
        step: usize,
    },
    Delta {
        text: String,
    },
    Reasoning {
        text: String,
    },
    AssistantDone {
        message: Value,
    },
    ToolStart {
        id: String,
        name: String,
        args: Value,
        step: usize,
    },
    ToolEnd {
        id: String,
        name: String,
        ok: bool,
        output: String,
        duration_ms: u64,
    },
    Approval {
        id: String,
        tool: String,
        title: String,
        detail: String,
    },
    Usage {
        prompt_tokens: u64,
        completion_tokens: u64,
        context_used: u64,
        context_max: u64,
    },
    Done {
        session: Value,
        context_used: u64,
        context_max: u64,
    },
    Notice {
        message: String,
    },
    Cancelled,
    Error {
        message: String,
    },
}
