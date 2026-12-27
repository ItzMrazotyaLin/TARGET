//! Session transcripts and their on-disk store.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::tokens;

/// Extra presentation metadata that is never sent to the model.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ok: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
}

/// One transcript entry. Fields mirror the OpenAI chat format, with an
/// optional `meta` object reserved for the interface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<MessageMeta>,
    pub created_at: String,
}

impl StoredMessage {
    fn base(role: &str, content: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            role: role.to_string(),
            content,
            tool_calls: None,
            tool_call_id: None,
            meta: None,
            created_at: Utc::now().to_rfc3339(),
        }
    }

    pub fn user(content: String, attachments: Vec<String>) -> Self {
        let mut message = Self::base("user", content);
        if !attachments.is_empty() {
            message.meta = Some(MessageMeta {
                attachments: Some(attachments),
                ..Default::default()
            });
        }
        message
    }

    pub fn assistant(content: String, tool_calls: Option<Value>, reasoning: Option<String>) -> Self {
        let mut message = Self::base("assistant", content);
        message.tool_calls = tool_calls;
        if let Some(reasoning) = reasoning.filter(|text| !text.trim().is_empty()) {
            message.meta = Some(MessageMeta {
                reasoning: Some(reasoning),
                ..Default::default()
            });
        }
        message
    }

    pub fn tool_result(
        call_id: String,
        content: String,
        tool: String,
        args: Value,
        ok: bool,
        duration_ms: u64,
    ) -> Self {
        let mut message = Self::base("tool", content);
        message.tool_call_id = Some(call_id);
        message.meta = Some(MessageMeta {
            tool: Some(tool),
            args: Some(args),
            ok: Some(ok),
            duration_ms: Some(duration_ms),
            ..Default::default()
        });
        message
    }

    /// The subset of fields accepted by an OpenAI-compatible endpoint.
    pub fn to_api(&self) -> Value {
        let mut object = serde_json::Map::new();
        object.insert("role".to_string(), Value::String(self.role.clone()));
        let content = if self.content.is_empty() && self.tool_calls.is_some() {
            Value::Null
        } else {
            Value::String(self.content.clone())
        };
        object.insert("content".to_string(), content);
        if let Some(tool_calls) = &self.tool_calls {
            object.insert("tool_calls".to_string(), tool_calls.clone());
        }
        if let Some(call_id) = &self.tool_call_id {
            object.insert("tool_call_id".to_string(), Value::String(call_id.clone()));
        }
        Value::Object(object)
    }
}

/// Token totals reported by the provider.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageTotals {
    #[serde(default)]
    pub prompt_tokens: u64,
    #[serde(default)]
    pub completion_tokens: u64,
}

/// A single conversation bound to one workspace and one model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub workspace: String,
    pub provider_id: Option<String>,
    pub model_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub messages: Vec<StoredMessage>,
    #[serde(default)]
    pub usage: UsageTotals,
    #[serde(default)]
    pub context_used: u64,
    #[serde(default)]
    pub context_max: u64,
}

impl Session {
    pub fn new(
        workspace: String,
        provider_id: Option<String>,
        model_id: Option<String>,
        context_max: u32,
    ) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: "New session".to_string(),
            workspace,
            provider_id,
            model_id,
            created_at: now.clone(),
            updated_at: now,
            messages: Vec::new(),
            usage: UsageTotals::default(),
            context_used: 0,
            context_max: context_max as u64,
        }
    }

    pub fn push(&mut self, message: StoredMessage) {
        if self.title == "New session" && message.role == "user" {
            let title = message
                .content
                .lines()
                .find(|line| !line.trim().is_empty())
                .unwrap_or("New session")
                .trim();
            self.title = truncate_chars(title, 56);
        }
        self.messages.push(message);
        self.touch();
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now().to_rfc3339();
    }

    pub fn summary(&self) -> Value {
        let last_user = self
            .messages
            .iter()
            .rev()
            .find(|message| message.role == "user")
            .map(|message| truncate_chars(message.content.trim(), 90))
            .unwrap_or_default();

        json!({
            "id": self.id,
            "title": self.title,
            "workspace": self.workspace,
            "provider_id": self.provider_id,
            "model_id": self.model_id,
            "created_at": self.created_at,
            "updated_at": self.updated_at,
            "message_count": self.messages.len(),
            "context_used": self.context_used,
            "context_max": self.context_max,
            "last_message": last_user,
        })
    }

    pub fn full(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| json!({ "id": self.id }))
    }

    pub fn estimate_context(&self, system_tokens: u64, tool_tokens: u64) -> u64 {
        system_tokens + tool_tokens + tokens::estimate_messages(&self.messages)
    }
}

fn truncate_chars(text: &str, limit: usize) -> String {
    let mut out = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index >= limit {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

/// In-memory index of sessions backed by one JSON file per session.
pub struct SessionStore {
    dir: PathBuf,
    sessions: HashMap<String, Session>,
}

impl SessionStore {
    pub fn load(dir: PathBuf) -> Self {
        let mut sessions = HashMap::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|value| value.to_str()) != Some("json") {
                    continue;
                }
                match fs::read_to_string(&path)
                    .context("read session")
                    .and_then(|text| Ok(serde_json::from_str::<Session>(&text)?))
                {
                    Ok(session) => {
                        sessions.insert(session.id.clone(), session);
                    }
                    Err(error) => crate::app::log_line(&format!(
                        "skipping unreadable session {:?}: {error:#}",
                        path
                    )),
                }
            }
        }
        Self { dir, sessions }
    }

    pub fn get(&self, id: &str) -> Option<Session> {
        self.sessions.get(id).cloned()
    }

    pub fn insert(&mut self, session: Session) {
        self.sessions.insert(session.id.clone(), session);
    }

    pub fn remove(&mut self, id: &str) -> Result<()> {
        self.sessions.remove(id);
        let path = self.path_for(id);
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn save(&self, session: &Session) -> Result<()> {
        let bytes = serde_json::to_vec(session)?;
        crate::config::write_atomic(&self.path_for(&session.id), &bytes)
    }

    pub fn summaries(&self) -> Vec<Value> {
        let mut list: Vec<&Session> = self.sessions.values().collect();
        list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        list.into_iter().map(Session::summary).collect()
    }

    pub fn workspaces(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .sessions
            .values()
            .map(|session| session.workspace.clone())
            .collect();
        list.sort();
        list.dedup();
        list
    }

    pub fn sessions_in_workspace(&self, workspace: &str) -> Vec<String> {
        self.sessions
            .values()
            .filter(|session| session.workspace == workspace)
            .map(|session| session.id.clone())
            .collect()
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}
