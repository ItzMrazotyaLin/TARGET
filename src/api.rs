//! Local HTTP API consumed by the embedded interface.

use std::{fs, path::Path, path::PathBuf, convert::Infallible, sync::Arc, time::Duration};

use axum::{
    extract::{Path as AxumPath, Query, State},
    http::{header, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{delete, get, patch, post},
    Json, Router,
};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_stream::wrappers::UnboundedReceiverStream;

use crate::{
    app::{AppState, ApprovalDecision},
    config::{default_context_for, ModelInfo, Provider},
    events::ChatEvent,
    llm::LlmClient,
    sandbox::{display_path, Workspace},
    sessions::Session,
};

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/styles.css", get(styles))
        .route("/app.js", get(app_js))
        .route("/favicon.ico", get(favicon))
        .route("/fonts/{filename}", get(font))
        .route("/api/bootstrap", get(bootstrap))
        .route("/api/config", get(get_config).put(put_config))
        .route("/api/providers", post(upsert_provider))
        .route("/api/providers/{id}", delete(delete_provider))
        .route("/api/providers/{id}/refresh", post(refresh_provider))
        .route("/api/providers/{id}/test", post(test_provider))
        .route("/api/models/select", post(select_model))
        .route("/api/sessions", get(list_sessions).post(create_session))
        .route(
            "/api/sessions/{id}",
            get(get_session).delete(delete_session).patch(patch_session),
        )
        .route("/api/chat", post(chat))
        .route("/api/chat/cancel", post(cancel_chat))
        .route("/api/approvals/{id}", post(approval_decision))
        .route("/api/workspace", post(set_workspace).delete(delete_workspace))
        .route("/api/dialog/directory", post(pick_directory))
        .route("/api/dialog/files", post(pick_files))
        .route("/api/tree", get(tree))
        .route("/api/file", get(file_content))
        .route("/api/reveal", post(reveal))
        .with_state(state)
}

pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: format!("{error:#}"),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "error": self.message })),
        )
            .into_response()
    }
}

async fn index() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        crate::assets::INDEX,
    )
}

async fn styles() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        crate::assets::CSS,
    )
}

async fn app_js() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        crate::assets::JS,
    )
}

async fn favicon() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn bootstrap(State(state): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let config = state.config.read().await.sanitized();
    let sessions = state.sessions.read().await.summaries();
    let workspaces = state.workspaces().await;
    Ok(Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "config": config,
        "sessions": sessions,
        "workspaces": workspaces,
        "data_dir": display_path(&state.paths.data_dir),
    })))
}

async fn get_config(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({ "config": state.config.read().await.sanitized() }))
}

#[derive(Deserialize)]
struct ConfigUpdate {
    max_steps: Option<usize>,
    temperature: Option<f64>,
    theme: Option<String>,
    auto_approve_edits: Option<bool>,
    auto_approve_commands: Option<bool>,
}

async fn put_config(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ConfigUpdate>,
) -> Result<Json<Value>, ApiError> {
    let sanitized = {
        let mut config = state.config.write().await;
        if let Some(max_steps) = request.max_steps {
            config.max_steps = max_steps.clamp(1, 100);
        }
        if let Some(temperature) = request.temperature {
            config.temperature = temperature.clamp(0.0, 2.0);
        }
        if let Some(theme) = request.theme {
            if theme == "dark" || theme == "light" || theme == "system" {
                config.theme = theme;
            }
        }
        if let Some(value) = request.auto_approve_edits {
            config.auto_approve_edits = value;
        }
        if let Some(value) = request.auto_approve_commands {
            config.auto_approve_commands = value;
        }
        config.sanitized()
    };
    state.save_config().await;
    Ok(Json(json!({ "config": sanitized })))
}

#[derive(Deserialize)]
struct ProviderRequest {
    #[serde(default)]
    id: Option<String>,
    name: String,
    base_url: String,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    models: Option<Vec<ModelInfo>>,
}

async fn upsert_provider(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ProviderRequest>,
) -> Result<Json<Value>, ApiError> {
    let name = request.name.trim().to_string();
    let base_url = request.base_url.trim().trim_end_matches('/').to_string();
    if name.is_empty() {
        return Err(ApiError::bad("Provider name is required."));
    }
    if base_url.is_empty() {
        return Err(ApiError::bad("Base URL is required."));
    }

    let id = request
        .id
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let sanitized = {
        let mut config = state.config.write().await;

        if let Some(provider) = config.provider_mut(&id) {
            provider.name = name;
            provider.base_url = base_url;
            if let Some(api_key) = request.api_key {
                provider.api_key = api_key.trim().to_string();
            }
            if let Some(models) = request.models {
                provider.models = models;
            }
        } else {
            config.providers.push(Provider {
                id: id.clone(),
                name,
                base_url,
                api_key: request.api_key.unwrap_or_default().trim().to_string(),
                models: request.models.unwrap_or_default(),
            });
            if config.active_provider.is_none() {
                config.active_provider = Some(id.clone());
            }
        }

        let (model_ids, first_model) = match config.provider(&id) {
            Some(provider) => (
                provider
                    .models
                    .iter()
                    .map(|model| model.id.clone())
                    .collect::<Vec<_>>(),
                provider.models.first().map(|model| model.id.clone()),
            ),
            None => (Vec::new(), None),
        };
        if config.active_provider.as_deref() == Some(id.as_str())
            || config.active_provider.is_none()
        {
            let active_valid = config
                .active_model
                .as_ref()
                .map(|model| model_ids.contains(model))
                .unwrap_or(false);
            if !active_valid {
                config.active_model = first_model;
            }
            config.active_provider = Some(id.clone());
        }

        config
            .provider(&id)
            .map(Provider::sanitized)
            .unwrap_or(Value::Null)
    };
    state.save_config().await;
    Ok(Json(json!({ "provider": sanitized })))
}

async fn delete_provider(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, ApiError> {
    {
        let mut config = state.config.write().await;
        config.providers.retain(|provider| provider.id != id);
        if config.active_provider.as_deref() == Some(id.as_str()) {
            config.active_provider = config.providers.first().map(|provider| provider.id.clone());
            config.active_model = config
                .providers
                .first()
                .and_then(|provider| provider.models.first())
                .map(|model| model.id.clone());
        }
    }
    state.save_config().await;
    Ok(Json(json!({ "ok": true })))
}

async fn refresh_provider(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, ApiError> {
    let (base_url, api_key, existing) = {
        let config = state.config.read().await;
        let provider = config
            .provider(&id)
            .ok_or_else(|| ApiError::not_found("Provider not found."))?;
        (
            provider.base_url.clone(),
            provider.api_key.clone(),
            provider.models.clone(),
        )
    };

    let client = LlmClient::new(&base_url, Some(api_key.as_str()))?;
    let ids = client
        .list_models()
        .await
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;

    let mut models = existing;
    for id in ids {
        if !models.iter().any(|model| model.id == id) {
            models.push(ModelInfo::new(id));
        }
    }
    models.sort_by(|a, b| a.id.to_lowercase().cmp(&b.id.to_lowercase()));

    let (sanitized, count) = {
        let mut config = state.config.write().await;
        if let Some(provider) = config.provider_mut(&id) {
            provider.models = models.clone();
        }
        if config.active_provider.as_deref() == Some(id.as_str())
            && config.active_model.is_none()
        {
            config.active_model = models.first().map(|model| model.id.clone());
        }
        (
            config
                .provider(&id)
                .map(Provider::sanitized)
                .unwrap_or(Value::Null),
            models.len(),
        )
    };
    state.save_config().await;
    Ok(Json(json!({ "provider": sanitized, "count": count })))
}

async fn test_provider(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, ApiError> {
    let (base_url, api_key) = {
        let config = state.config.read().await;
        let provider = config
            .provider(&id)
            .ok_or_else(|| ApiError::not_found("Provider not found."))?;
        (provider.base_url.clone(), provider.api_key.clone())
    };
    let client = LlmClient::new(&base_url, Some(api_key.as_str()))?;
    let started = std::time::Instant::now();
    let models = client
        .list_models()
        .await
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    Ok(Json(json!({
        "ok": true,
        "count": models.len(),
        "latency_ms": started.elapsed().as_millis() as u64,
    })))
}

#[derive(Deserialize)]
struct SelectModelRequest {
    provider_id: String,
    model_id: String,
    #[serde(default)]
    session_id: Option<String>,
}

async fn select_model(
    State(state): State<Arc<AppState>>,
    Json(request): Json<SelectModelRequest>,
) -> Result<Json<Value>, ApiError> {
    let context = {
        let mut config = state.config.write().await;
        let provider = config
            .provider(&request.provider_id)
            .ok_or_else(|| ApiError::not_found("Provider not found."))?;
        let context = provider
            .models
            .iter()
            .find(|model| model.id == request.model_id)
            .map(|model| model.context)
            .unwrap_or_else(|| default_context_for(&request.model_id));
        config.set_active(&request.provider_id, &request.model_id);
        context
    };
    state.save_config().await;

    if let Some(session_id) = request.session_id {
        let mut session = state
            .sessions
            .read()
            .await
            .get(&session_id)
            .ok_or_else(|| ApiError::not_found("Session not found."))?;
        session.provider_id = Some(request.provider_id);
        session.model_id = Some(request.model_id);
        session.context_max = context.max(1) as u64;
        state.save_session(&session).await;
    }

    Ok(Json(json!({ "ok": true, "context_max": context })))
}

async fn list_sessions(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({ "sessions": state.sessions.read().await.summaries() }))
}

#[derive(Deserialize)]
struct CreateSessionRequest {
    #[serde(default)]
    workspace: Option<String>,
    #[serde(default)]
    provider_id: Option<String>,
    #[serde(default)]
    model_id: Option<String>,
}

async fn create_session(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateSessionRequest>,
) -> Result<Json<Value>, ApiError> {
    let config = state.config.read().await.clone();
    let workspace = match request.workspace {
        Some(workspace) => workspace,
        None => config
            .last_workspace
            .clone()
            .or_else(|| dirs::home_dir().map(|path| path.display().to_string()))
            .ok_or_else(|| ApiError::bad("Select a project directory first."))?,
    };
    let workspace = canonical_workspace(&workspace)?;

    let resolved = config.resolve_model(
        request.provider_id.as_deref(),
        request.model_id.as_deref(),
    );
    let (provider_id, model_id, context) = match resolved {
        Some((provider, model)) => (Some(provider.id), Some(model.id), model.context),
        None => (None, None, 32_768),
    };

    let session = Session::new(workspace, provider_id, model_id, context);
    state.save_session(&session).await;
    Ok(Json(json!({ "session": session.full() })))
}

async fn get_session(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, ApiError> {
    let session = state
        .sessions
        .read()
        .await
        .get(&id)
        .ok_or_else(|| ApiError::not_found("Session not found."))?;
    Ok(Json(json!({ "session": session.full() })))
}

async fn delete_session(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<Value>, ApiError> {
    state.cancel_session(&id).await;
    state
        .sessions
        .write()
        .await
        .remove(&id)
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct PatchSessionRequest {
    title: Option<String>,
    provider_id: Option<String>,
    model_id: Option<String>,
    workspace: Option<String>,
}

async fn patch_session(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    Json(request): Json<PatchSessionRequest>,
) -> Result<Json<Value>, ApiError> {
    let mut session = state
        .sessions
        .read()
        .await
        .get(&id)
        .ok_or_else(|| ApiError::not_found("Session not found."))?;

    if let Some(title) = request.title {
        let title = title.trim();
        if !title.is_empty() {
            session.title = title.chars().take(80).collect();
        }
    }
    if let Some(workspace) = request.workspace {
        session.workspace = canonical_workspace(&workspace)?;
    }
    if let Some(provider_id) = request.provider_id {
        session.provider_id = Some(provider_id);
    }
    if let Some(model_id) = request.model_id {
        session.model_id = Some(model_id);
    }

    {
        let config = state.config.read().await;
        if let Some((_, model)) = config.resolve_model(
            session.provider_id.as_deref(),
            session.model_id.as_deref(),
        ) {
            session.context_max = (model.context as u64).max(1);
        }
    }

    session.touch();
    state.save_session(&session).await;
    Ok(Json(json!({ "session": session.full() })))
}

#[derive(Deserialize)]
struct ChatRequest {
    session_id: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    attachments: Vec<String>,
}

async fn chat(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ChatRequest>,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    if request.text.trim().is_empty() && request.attachments.is_empty() {
        return Err(ApiError::bad("Write a message first."));
    }
    if state
        .sessions
        .read()
        .await
        .get(&request.session_id)
        .is_none()
    {
        return Err(ApiError::not_found("Session not found."));
    }

    state
        .begin_run(&request.session_id)
        .await
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<ChatEvent>();
    let state_clone = state.clone();
    let session_id = request.session_id.clone();
    tokio::spawn(async move {
        crate::chat::run_turn(
            state_clone,
            session_id,
            request.text,
            request.attachments,
            tx,
        )
        .await;
    });

    let stream = UnboundedReceiverStream::new(rx).map(|event| {
        let data = serde_json::to_string(&event).unwrap_or_else(|_| {
            "{\"type\":\"error\",\"message\":\"Unable to serialize an event.\"}".to_string()
        });
        Ok::<_, Infallible>(Event::default().data(data))
    });

    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("ping"),
    ))
}

#[derive(Deserialize)]
struct CancelRequest {
    session_id: String,
}

async fn cancel_chat(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CancelRequest>,
) -> Json<Value> {
    state.cancel_session(&request.session_id).await;
    Json(json!({ "ok": true }))
}

#[derive(Deserialize)]
struct ApprovalRequest {
    decision: ApprovalDecision,
}

async fn approval_decision(
    State(state): State<Arc<AppState>>,
    AxumPath(id): AxumPath<String>,
    Json(request): Json<ApprovalRequest>,
) -> Result<Json<Value>, ApiError> {
    state
        .resolve_approval(&id, request.decision)
        .await
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct WorkspaceRequest {
    path: String,
    #[serde(default)]
    session_id: Option<String>,
}

async fn set_workspace(
    State(state): State<Arc<AppState>>,
    Json(request): Json<WorkspaceRequest>,
) -> Result<Json<Value>, ApiError> {
    let workspace = canonical_workspace(&request.path)?;
    {
        let mut config = state.config.write().await;
        config.remember_workspace(&workspace);
    }
    state.save_config().await;

    if let Some(session_id) = request.session_id {
        if let Some(mut session) = state.sessions.read().await.get(&session_id) {
            session.workspace = workspace.clone();
            session.touch();
            state.save_session(&session).await;
        }
    }

    Ok(Json(json!({
        "workspace": workspace,
        "workspaces": state.workspaces().await,
    })))
}

async fn delete_workspace(
    State(state): State<Arc<AppState>>,
    Json(request): Json<WorkspaceRequest>,
) -> Result<Json<Value>, ApiError> {
    let workspace = canonical_workspace(&request.path)?;
    let to_delete = state.sessions.read().await.sessions_in_workspace(&workspace);
    {
        let mut sessions = state.sessions.write().await;
        for id in &to_delete {
            let _ = sessions.remove(id);
        }
    }
    {
        let mut config = state.config.write().await;
        config.forget_workspace(&workspace);
    }
    state.save_config().await;

    Ok(Json(json!({
        "ok": true,
        "deleted_sessions": to_delete.len(),
        "workspace": workspace,
        "workspaces": state.workspaces().await,
    })))
}

#[derive(Deserialize, Default)]
struct PickRequest {
    #[serde(default)]
    initial: Option<String>,
}

async fn pick_directory(
    State(state): State<Arc<AppState>>,
    body: Option<Json<PickRequest>>,
) -> Result<Json<Value>, ApiError> {
    let initial = match body.and_then(|body| body.0.initial) {
        Some(initial) => Some(initial),
        None => state.config.read().await.last_workspace.clone(),
    };
    let path = tokio::task::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().set_title("Выберите папку проекта");
        if let Some(initial) = initial {
            if std::path::Path::new(&initial).is_dir() {
                dialog = dialog.set_directory(initial);
            }
        }
        dialog.pick_folder().map(|path| display_path(&path))
    })
    .await
    .map_err(|error| ApiError::bad(format!("{error}")))?;
    Ok(Json(json!({ "path": path })))
}

async fn pick_files(
    State(state): State<Arc<AppState>>,
    body: Option<Json<PickRequest>>,
) -> Result<Json<Value>, ApiError> {
    let initial = match body.and_then(|body| body.0.initial) {
        Some(initial) => Some(initial),
        None => state.config.read().await.last_workspace.clone(),
    };
    let paths = tokio::task::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().set_title("Прикрепить файлы");
        if let Some(initial) = initial {
            if std::path::Path::new(&initial).is_dir() {
                dialog = dialog.set_directory(initial);
            }
        }
        dialog
            .pick_files()
            .map(|paths| paths.iter().map(|path| display_path(path)).collect::<Vec<_>>())
    })
    .await
    .map_err(|error| ApiError::bad(format!("{error}")))?;
    Ok(Json(json!({ "paths": paths.unwrap_or_default() })))
}

#[derive(Deserialize)]
struct TreeQuery {
    #[serde(default)]
    workspace: Option<String>,
    #[serde(default = "dot")]
    path: String,
}

fn dot() -> String {
    ".".to_string()
}

async fn tree(
    State(state): State<Arc<AppState>>,
    Query(query): Query<TreeQuery>,
) -> Result<Json<Value>, ApiError> {
    let workspace = match query.workspace {
        Some(workspace) => workspace,
        None => state
            .config
            .read()
            .await
            .last_workspace
            .clone()
            .ok_or_else(|| ApiError::bad("No project selected."))?,
    };
    let workspace = Workspace::new(&workspace)
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    let dir = workspace
        .resolve_existing(&query.path)
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    if !dir.is_dir() {
        return Err(ApiError::bad("Path is not a directory."));
    }

    let mut entries: Vec<(bool, String, Value)> = Vec::new();
    let read = std::fs::read_dir(&dir)
        .map_err(|error| ApiError::bad(format!("Unable to list directory: {error}")))?;
    for entry in read.flatten() {
        let path = entry.path();
        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = metadata.is_dir();
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        entries.push((
            is_dir,
            name.clone(),
            json!({
                "name": name,
                "path": workspace.relative(&path),
                "is_dir": is_dir,
                "size": metadata.len(),
                "modified": modified,
            }),
        ));
    }
    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));

    Ok(Json(json!({
        "workspace": workspace.display_root(),
        "path": workspace.relative(&dir),
        "entries": entries.into_iter().map(|(_, _, value)| value).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
struct FileQuery {
    workspace: String,
    path: String,
}

async fn file_content(
    State(_state): State<Arc<AppState>>,
    Query(query): Query<FileQuery>,
) -> Result<Json<Value>, ApiError> {
    let workspace = Workspace::new(&query.workspace)
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    let path = workspace
        .resolve_existing(&query.path)
        .map_err(|error| ApiError::bad(format!("{error:#}")))?;
    if !path.is_file() {
        return Err(ApiError::bad("Path is not a file."));
    }
    let metadata = std::fs::metadata(&path)
        .map_err(|error| ApiError::bad(format!("{error}")))?;
    let bytes = std::fs::read(&path)
        .map_err(|error| ApiError::bad(format!("Unable to read file: {error}")))?;
    let binary = bytes.iter().take(4096).any(|byte| *byte == 0);
    let truncated = bytes.len() > 1_000_000;
    let slice = if truncated {
        &bytes[..1_000_000]
    } else {
        &bytes[..]
    };
    let content = if binary {
        String::new()
    } else {
        String::from_utf8_lossy(slice).to_string()
    };
    Ok(Json(json!({
        "path": workspace.relative(&path),
        "size": metadata.len(),
        "binary": binary,
        "truncated": truncated,
        "content": content,
    })))
}

#[derive(Deserialize)]
struct RevealRequest {
    #[serde(default)]
    path: Option<String>,
}

async fn reveal(
    State(state): State<Arc<AppState>>,
    Json(request): Json<RevealRequest>,
) -> Result<Json<Value>, ApiError> {
    let target = request
        .path
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .unwrap_or_else(|| state.paths.data_dir.clone());

    #[cfg(target_os = "windows")]
    {
        if target.is_file() {
            std::process::Command::new("explorer")
                .arg(format!("/select,{}", target.display()))
                .spawn()
                .map_err(|error| ApiError::bad(format!("Unable to open Explorer: {error}")))?;
        } else {
            std::process::Command::new("explorer")
                .arg(&target)
                .spawn()
                .map_err(|error| ApiError::bad(format!("Unable to open Explorer: {error}")))?;
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = target;
        return Err(ApiError::bad("Revealing files is only supported on Windows."));
    }

    Ok(Json(json!({ "ok": true })))
}

async fn font(AxumPath(filename): AxumPath<String>) -> impl IntoResponse {
    let fonts_dir = Path::new("ui/fonts");
    let font_path = fonts_dir.join(&filename);
    if !font_path.is_file() {
        return (StatusCode::NOT_FOUND, [(header::CONTENT_TYPE, "text/plain")], Vec::<u8>::new());
    }
    let mime_type = match font_path.extension().and_then(|ext| ext.to_str()) {
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("css") => "text/css",
        Some("js") => "application/javascript",
        Some("html") => "text/html",
        _ => "application/octet-stream",
    };
    let bytes = fs::read(&font_path).unwrap_or_default();
    (StatusCode::OK, [(header::CONTENT_TYPE, mime_type)], bytes)
}

fn canonical_workspace(path: &str) -> Result<String, ApiError> {
    let path = PathBuf::from(path);
    let canonical = path
        .canonicalize()
        .map_err(|error| ApiError::bad(format!("Unable to open project directory: {error}")))?;
    if !canonical.is_dir() {
        return Err(ApiError::bad("Project path is not a directory."));
    }
    Ok(display_path(&canonical))
}
