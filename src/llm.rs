//! Client for OpenAI-compatible `/chat/completions` and `/models` endpoints.
//!
//! Generation is streamed over SSE. When a gateway rejects streaming, the
//! client falls back to one non-streaming request so unusual providers still
//! work.

use std::{collections::BTreeMap, time::Duration};

use anyhow::{anyhow, bail, Context, Result};
use futures_util::StreamExt;
use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedSender;
use tokio_util::sync::CancellationToken;

use crate::events::ChatEvent;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Default)]
pub struct AssistantTurn {
    pub content: String,
    pub reasoning: String,
    pub tool_calls: Vec<ToolCall>,
    pub usage: Usage,
}

#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    arguments: String,
}

/// Client bound to one endpoint. The model is supplied per request so the
/// user can switch models without rebuilding the client.
#[derive(Debug, Clone)]
pub struct LlmClient {
    http: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
}

impl LlmClient {
    pub fn new(base_url: &str, api_key: Option<&str>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .user_agent(concat!("TARGET/", env!("CARGO_PKG_VERSION")))
            .build()?;
        let api_key = api_key
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_string);
        Ok(Self {
            http,
            base_url: base_url.to_string(),
            api_key,
        })
    }

    fn endpoint(&self, suffix: &str) -> String {
        let mut base = self.base_url.trim().trim_end_matches('/').to_string();
        if let Some(stripped) = base.strip_suffix("/chat/completions") {
            base = stripped.trim_end_matches('/').to_string();
        }
        format!("{base}{suffix}")
    }

    fn authorize(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.api_key {
            Some(key) => request.bearer_auth(key),
            None => request,
        }
    }

    /// List model identifiers exposed by the endpoint.
    pub async fn list_models(&self) -> Result<Vec<String>> {
        let url = self.endpoint("/models");
        let response = self
            .authorize(self.http.get(&url))
            .send()
            .await
            .with_context(|| format!("Unable to reach {url}"))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .context("Unable to read the model list")?;
        if !status.is_success() {
            bail!("The endpoint returned HTTP {status}.\n{}", truncate(&text, 1200));
        }
        let value: Value = serde_json::from_str(&text)
            .with_context(|| format!("The model list is not valid JSON:\n{}", truncate(&text, 1200)))?;

        let mut ids = Vec::new();
        if let Some(items) = value
            .get("data")
            .and_then(Value::as_array)
            .or_else(|| value.get("models").and_then(Value::as_array))
            .or_else(|| value.as_array())
        {
            for item in items {
                let id = item
                    .get("id")
                    .and_then(Value::as_str)
                    .or_else(|| item.get("name").and_then(Value::as_str))
                    .or_else(|| item.as_str());
                if let Some(id) = id {
                    if !id.trim().is_empty() {
                        ids.push(id.trim().to_string());
                    }
                }
            }
        }
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            bail!("The endpoint returned an empty model list. Add the model manually instead.");
        }
        Ok(ids)
    }

    /// Stream one assistant turn, forwarding text deltas through `tx`.
    pub async fn stream_completion(
        &self,
        model: &str,
        messages: Vec<Value>,
        tools: Value,
        temperature: f32,
        cancel: &CancellationToken,
        tx: &UnboundedSender<ChatEvent>,
    ) -> Result<AssistantTurn> {
        let url = self.endpoint("/chat/completions");
        let body = json!({
            "model": model,
            "messages": messages.clone(),
            "tools": tools.clone(),
            "tool_choice": "auto",
            "temperature": temperature,
            "stream": true,
        });

        let response = self
            .authorize(
                self.http
                    .post(&url)
                    .header("Content-Type", "application/json")
                    .json(&body),
            )
            .send()
            .await
            .with_context(|| format!("Unable to reach the model endpoint: {url}"))?;

        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            if let Ok(turn) = self
                .complete_once(model, messages, tools, Some(temperature))
                .await
            {
                emit_whole_turn(tx, &turn);
                return Ok(turn);
            }
            bail!(
                "The model endpoint returned HTTP {status}.\n{}",
                truncate(&text, 4000)
            );
        }

        let mut stream = response.bytes_stream();
        let mut buffer: Vec<u8> = Vec::new();
        let mut content = String::new();
        let mut reasoning = String::new();
        let mut calls: BTreeMap<usize, PartialCall> = BTreeMap::new();
        let mut usage = Usage::default();

        'outer: loop {
            let next = tokio::select! {
                _ = cancel.cancelled() => bail!("cancelled"),
                item = stream.next() => item,
            };
            let Some(item) = next else { break };
            let chunk = item.context("The model stream was interrupted")?;
            buffer.extend_from_slice(&chunk);

            while let Some(position) = buffer.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = buffer.drain(..=position).collect();
                let line = String::from_utf8_lossy(&line);
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let Some(payload) = line.strip_prefix("data:") else {
                    continue;
                };
                let payload = payload.trim();
                if payload == "[DONE]" {
                    break 'outer;
                }
                let value: Value = match serde_json::from_str(payload) {
                    Ok(value) => value,
                    Err(_) => continue,
                };
                if let Some(error) = value.get("error").filter(|value| !value.is_null()) {
                    bail!("The model returned an error: {}", error);
                }
                if let Some(usage_value) = value.get("usage").filter(|value| !value.is_null()) {
                    usage.prompt_tokens = usage_value["prompt_tokens"]
                        .as_u64()
                        .unwrap_or(usage.prompt_tokens);
                    usage.completion_tokens = usage_value["completion_tokens"]
                        .as_u64()
                        .unwrap_or(usage.completion_tokens);
                }
                let Some(choice) = value["choices"].get(0) else {
                    continue;
                };
                let delta = &choice["delta"];

                if let Some(text) = delta["content"].as_str() {
                    if !text.is_empty() {
                        content.push_str(text);
                        let _ = tx.send(ChatEvent::Delta {
                            text: text.to_string(),
                        });
                    }
                }
                if let Some(text) = delta["reasoning_content"]
                    .as_str()
                    .or_else(|| delta["reasoning"].as_str())
                {
                    if !text.is_empty() {
                        reasoning.push_str(text);
                        let _ = tx.send(ChatEvent::Reasoning {
                            text: text.to_string(),
                        });
                    }
                }
                if let Some(tool_calls) = delta["tool_calls"].as_array() {
                    for call in tool_calls {
                        let index = call["index"].as_u64().unwrap_or(0) as usize;
                        let entry = calls.entry(index).or_default();
                        if let Some(id) = call["id"].as_str().filter(|id| !id.is_empty()) {
                            entry.id = id.to_string();
                        }
                        if let Some(name) =
                            call["function"]["name"].as_str().filter(|name| !name.is_empty())
                        {
                            entry.name = name.to_string();
                        }
                        if let Some(arguments) = call["function"]["arguments"].as_str() {
                            entry.arguments.push_str(arguments);
                        }
                    }
                }
            }
        }

        let mut tool_calls = Vec::new();
        for (_, call) in calls {
            if call.name.is_empty() {
                continue;
            }
            tool_calls.push(ToolCall {
                id: if call.id.is_empty() {
                    format!("call_{}", uuid::Uuid::new_v4().simple())
                } else {
                    call.id
                },
                name: call.name,
                arguments: if call.arguments.trim().is_empty() {
                    "{}".to_string()
                } else {
                    call.arguments
                },
            });
        }

        // Some gateways claim to stream but return an empty body. Retry once
        // without streaming rather than reporting a silent failure.
        if content.trim().is_empty() && reasoning.trim().is_empty() && tool_calls.is_empty() {
            if let Ok(turn) = self
                .complete_once(model, messages, tools, Some(temperature))
                .await
            {
                emit_whole_turn(tx, &turn);
                return Ok(turn);
            }
        }

        Ok(AssistantTurn {
            content,
            reasoning,
            tool_calls,
            usage,
        })
    }

    async fn complete_once(
        &self,
        model: &str,
        messages: Vec<Value>,
        tools: Value,
        temperature: Option<f32>,
    ) -> Result<AssistantTurn> {
        let url = self.endpoint("/chat/completions");
        let mut body = json!({
            "model": model,
            "messages": messages,
            "tools": tools,
            "tool_choice": "auto",
        });
        if let Some(temperature) = temperature {
            body["temperature"] = json!(temperature);
        }

        let response = self
            .authorize(
                self.http
                    .post(&url)
                    .header("Content-Type", "application/json")
                    .json(&body),
            )
            .send()
            .await
            .with_context(|| format!("Unable to reach the model endpoint: {url}"))?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!(
                "The model endpoint returned HTTP {status}.\n{}",
                truncate(&text, 4000)
            );
        }
        let value: Value = serde_json::from_str(&text)
            .with_context(|| format!("The model reply is not valid JSON:\n{}", truncate(&text, 2000)))?;
        if let Some(error) = value.get("error").filter(|value| !value.is_null()) {
            bail!("The model returned an error: {}", error);
        }
        let choice = value["choices"]
            .get(0)
            .ok_or_else(|| anyhow!("The model reply did not contain any choices"))?;
        let message = &choice["message"];

        let content = match &message["content"] {
            Value::String(text) => text.clone(),
            Value::Array(parts) => parts
                .iter()
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join(""),
            _ => String::new(),
        };

        let mut tool_calls = Vec::new();
        if let Some(items) = message["tool_calls"].as_array() {
            for item in items {
                let name = item["function"]["name"].as_str().unwrap_or("").to_string();
                if name.is_empty() {
                    continue;
                }
                let arguments = match &item["function"]["arguments"] {
                    Value::String(text) => text.clone(),
                    Value::Null => "{}".to_string(),
                    other => other.to_string(),
                };
                let id = item["id"]
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("call_{}", uuid::Uuid::new_v4().simple()));
                tool_calls.push(ToolCall {
                    id,
                    name,
                    arguments,
                });
            }
        }

        let reasoning = message["reasoning_content"]
            .as_str()
            .or_else(|| message["reasoning"].as_str())
            .unwrap_or("")
            .to_string();

        let usage = Usage {
            prompt_tokens: value["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
            completion_tokens: value["usage"]["completion_tokens"].as_u64().unwrap_or(0),
        };

        Ok(AssistantTurn {
            content,
            reasoning,
            tool_calls,
            usage,
        })
    }
}

fn emit_whole_turn(tx: &UnboundedSender<ChatEvent>, turn: &AssistantTurn) {
    if !turn.reasoning.is_empty() {
        let _ = tx.send(ChatEvent::Reasoning {
            text: turn.reasoning.clone(),
        });
    }
    if !turn.content.is_empty() {
        let _ = tx.send(ChatEvent::Delta {
            text: turn.content.clone(),
        });
    }
}

pub fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    out.push_str("\n…");
    out
}
