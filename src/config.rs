//! Persistent configuration: model providers, models, and UI preferences.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// One selectable model exposed by a provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_context")]
    pub context: u32,
}

impl ModelInfo {
    pub fn new(id: impl Into<String>) -> Self {
        let id = id.into();
        let context = default_context_for(&id);
        Self {
            name: id.clone(),
            id,
            context,
        }
    }
}

fn default_context() -> u32 {
    32_768
}

/// An OpenAI-compatible endpoint together with its model catalogue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub models: Vec<ModelInfo>,
}

impl Provider {
    pub fn sanitized(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "name": self.name,
            "base_url": self.base_url,
            "has_key": !self.api_key.trim().is_empty(),
            "models": self.models,
        })
    }
}

/// All settings persisted to `config.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub providers: Vec<Provider>,
    pub active_provider: Option<String>,
    pub active_model: Option<String>,
    pub last_workspace: Option<String>,
    pub recent_workspaces: Vec<String>,
    pub max_steps: usize,
    pub temperature: f64,
    pub theme: String,
    pub auto_approve_edits: bool,
    pub auto_approve_commands: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            providers: Vec::new(),
            active_provider: None,
            active_model: None,
            last_workspace: None,
            recent_workspaces: Vec::new(),
            max_steps: 30,
            temperature: 0.2,
            theme: "system".to_string(),
            auto_approve_edits: false,
            auto_approve_commands: false,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                crate::app::log_line(&format!("config parse error: {error}"));
                Config::default()
            }),
            Err(_) => Config::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(self)?;
        write_atomic(path, &bytes)
    }

    pub fn sanitized(&self) -> serde_json::Value {
        serde_json::json!({
            "providers": self.providers.iter().map(Provider::sanitized).collect::<Vec<_>>(),
            "active_provider": self.active_provider,
            "active_model": self.active_model,
            "last_workspace": self.last_workspace,
            "recent_workspaces": self.recent_workspaces,
            "max_steps": self.max_steps,
            "temperature": ((self.temperature * 100.0).round() / 100.0),
            "theme": self.theme,
            "auto_approve_edits": self.auto_approve_edits,
            "auto_approve_commands": self.auto_approve_commands,
        })
    }

    pub fn provider(&self, id: &str) -> Option<&Provider> {
        self.providers.iter().find(|provider| provider.id == id)
    }

    pub fn provider_mut(&mut self, id: &str) -> Option<&mut Provider> {
        self.providers.iter_mut().find(|provider| provider.id == id)
    }

    /// Resolve the active provider/model pair, preferring the session values.
    pub fn resolve_model(
        &self,
        provider_id: Option<&str>,
        model_id: Option<&str>,
    ) -> Option<(Provider, ModelInfo)> {
        let provider = provider_id
            .and_then(|id| self.provider(id))
            .or_else(|| self.active_provider.as_deref().and_then(|id| self.provider(id)))
            .or_else(|| self.providers.first())?;

        let requested = model_id
            .map(str::to_string)
            .or_else(|| self.active_model.clone())
            .filter(|id| !id.is_empty());

        let model = match requested {
            Some(id) => provider
                .models
                .iter()
                .find(|model| model.id == id)
                .cloned()
                .unwrap_or_else(|| ModelInfo::new(id)),
            None => provider.models.first().cloned()?,
        };

        Some((provider.clone(), model))
    }

    pub fn remember_workspace(&mut self, path: &str) {
        self.last_workspace = Some(path.to_string());
        self.recent_workspaces.retain(|item| item != path);
        self.recent_workspaces.insert(0, path.to_string());
        self.recent_workspaces.truncate(12);
    }

    pub fn forget_workspace(&mut self, path: &str) {
        self.recent_workspaces.retain(|item| item != path);
        if self.last_workspace.as_deref() == Some(path) {
            self.last_workspace = self.recent_workspaces.first().cloned();
        }
    }

    pub fn set_active(&mut self, provider_id: &str, model_id: &str) {
        self.active_provider = Some(provider_id.to_string());
        self.active_model = Some(model_id.to_string());
    }
}

/// Guess a sensible context window for well-known model families.
pub fn default_context_for(model: &str) -> u32 {
    let name = model.to_lowercase();
    if name.contains("gemini") {
        1_048_576
    } else if name.contains("claude") {
        200_000
    } else if name.contains("gpt-4.1")
        || name.contains("gpt-4o")
        || name.contains("gpt-5")
        || name.contains("o3")
        || name.contains("o4")
        || name.contains("deepseek")
    {
        128_000
    } else if name.contains("qwen") || name.contains("llama") || name.contains("grok") {
        131_072
    } else if name.contains("mistral") || name.contains("mixtral") || name.contains("command") {
        32_768
    } else if name.contains("gemma") || name.contains("phi") {
        8_192
    } else {
        32_768
    }
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = tmp_path(path);
    fs::write(&tmp, bytes).with_context(|| format!("Unable to write {:?}", tmp))?;
    fs::rename(&tmp, path).with_context(|| format!("Unable to replace {:?}", path))?;
    Ok(())
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "target".to_string());
    name.push_str(".tmp");
    path.with_file_name(name)
}
