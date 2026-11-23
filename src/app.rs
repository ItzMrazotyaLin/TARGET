//! Application state shared by the window, the HTTP API, and the agent loop.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use anyhow::{bail, Result};
use tokio::sync::{mpsc::UnboundedSender, oneshot, Mutex, RwLock};
use tokio_util::sync::CancellationToken;

use crate::{
    config::Config,
    events::ChatEvent,
    sessions::{Session, SessionStore},
};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn log_line(message: &str) {
    let line = format!(
        "[{}] {}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        message
    );
    eprint!("{line}");
    if let Some(path) = LOG_PATH.get() {
        use std::io::Write;
        if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

/// Filesystem locations owned by the application.
pub struct Paths {
    pub data_dir: PathBuf,
    pub config_file: PathBuf,
    pub sessions_dir: PathBuf,
    pub log_file: PathBuf,
}

impl Paths {
    pub fn new() -> Result<Self> {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("TARGET");
        let sessions_dir = data_dir.join("sessions");
        fs::create_dir_all(&sessions_dir)?;
        let log_file = data_dir.join("target.log");
        let _ = LOG_PATH.set(log_file.clone());
        Ok(Self {
            config_file: data_dir.join("config.json"),
            data_dir,
            sessions_dir,
            log_file,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Allow,
    Always,
    Deny,
}

struct PendingApproval {
    sender: oneshot::Sender<ApprovalDecision>,
    session_id: String,
    auto_key: String,
}

pub struct AppState {
    pub paths: Paths,
    pub config: RwLock<Config>,
    pub sessions: RwLock<SessionStore>,
    running: Mutex<HashSet<String>>,
    cancels: Mutex<HashMap<String, CancellationToken>>,
    approvals: Mutex<HashMap<String, PendingApproval>>,
    auto: Mutex<HashMap<String, HashSet<String>>>,
}

impl AppState {
    pub fn load() -> Result<Arc<Self>> {
        let paths = Paths::new()?;
        let config = Config::load(&paths.config_file);
        let sessions = SessionStore::load(paths.sessions_dir.clone());
        log_line(&format!(
            "TARGET {} starting; data dir {:?}",
            env!("CARGO_PKG_VERSION"),
            paths.data_dir
        ));
        Ok(Arc::new(Self {
            paths,
            config: RwLock::new(config),
            sessions: RwLock::new(sessions),
            running: Mutex::new(HashSet::new()),
            cancels: Mutex::new(HashMap::new()),
            approvals: Mutex::new(HashMap::new()),
            auto: Mutex::new(HashMap::new()),
        }))
    }

    pub async fn save_config(&self) {
        let config = self.config.read().await.clone();
        if let Err(error) = config.save(&self.paths.config_file) {
            log_line(&format!("unable to save config: {error:#}"));
        }
    }

    pub async fn save_session(&self, session: &Session) {
        let mut store = self.sessions.write().await;
        store.insert(session.clone());
        if let Err(error) = store.save(session) {
            log_line(&format!("unable to save session {}: {error:#}", session.id));
        }
    }

    pub async fn begin_run(&self, session_id: &str) -> Result<CancellationToken> {
        let mut running = self.running.lock().await;
        if !running.insert(session_id.to_string()) {
            bail!("This session is already generating a reply.");
        }
        let token = CancellationToken::new();
        self.cancels
            .lock()
            .await
            .insert(session_id.to_string(), token.clone());
        Ok(token)
    }

    pub async fn cancel_token(&self, session_id: &str) -> CancellationToken {
        self.cancels
            .lock()
            .await
            .get(session_id)
            .cloned()
            .unwrap_or_default()
    }

    pub async fn cancel_session(&self, session_id: &str) {
        if let Some(token) = self.cancels.lock().await.get(session_id) {
            token.cancel();
        }
    }

    pub async fn finish_run(&self, session_id: &str) {
        self.running.lock().await.remove(session_id);
        self.cancels.lock().await.remove(session_id);
    }

    pub async fn is_running(&self, session_id: &str) -> bool {
        self.running.lock().await.contains(session_id)
    }

    pub async fn is_auto_approved(&self, session_id: &str, auto_key: &str) -> bool {
        self.auto
            .lock()
            .await
            .get(session_id)
            .map(|keys| keys.contains(auto_key))
            .unwrap_or(false)
    }

    pub async fn request_approval(
        &self,
        session_id: &str,
        tool: &str,
        auto_key: &str,
        title: String,
        detail: String,
        tx: &UnboundedSender<ChatEvent>,
        cancel: &CancellationToken,
    ) -> ApprovalDecision {
        let id = uuid::Uuid::new_v4().to_string();
        let (sender, receiver) = oneshot::channel();
        self.approvals.lock().await.insert(
            id.clone(),
            PendingApproval {
                sender,
                session_id: session_id.to_string(),
                auto_key: auto_key.to_string(),
            },
        );
        let _ = tx.send(ChatEvent::Approval {
            id: id.clone(),
            tool: tool.to_string(),
            title,
            detail,
        });

        let decision = tokio::select! {
            _ = cancel.cancelled() => ApprovalDecision::Deny,
            value = receiver => value.unwrap_or(ApprovalDecision::Deny),
        };

        self.approvals.lock().await.remove(&id);
        decision
    }

    pub async fn resolve_approval(
        &self,
        id: &str,
        decision: ApprovalDecision,
    ) -> Result<()> {
        let pending = self.approvals.lock().await.remove(id);
        let Some(pending) = pending else {
            bail!("This approval request is no longer active.");
        };
        if decision == ApprovalDecision::Always {
            self.auto
                .lock()
                .await
                .entry(pending.session_id.clone())
                .or_default()
                .insert(pending.auto_key.clone());
        }
        let _ = pending.sender.send(decision);
        Ok(())
    }

    pub async fn workspaces(&self) -> Vec<String> {
        let config = self.config.read().await.clone();
        let store = self.sessions.read().await;
        let mut list = config.recent_workspaces.clone();
        if let Some(last) = &config.last_workspace {
            list.insert(0, last.clone());
        }
        list.extend(store.workspaces());
        list.retain(|path| std::path::Path::new(path).is_dir());
        list.sort();
        list.dedup();
        list
    }
}
