//! The agent loop: stream a model turn, run tool calls, and persist history.

use std::{path::PathBuf, sync::Arc, time::Instant};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedSender;
use tokio_util::sync::CancellationToken;

use crate::{
    app::{AppState, ApprovalDecision},
    config::Config,
    events::ChatEvent,
    llm::{LlmClient, ToolCall},
    prompt,
    sandbox::Workspace,
    sessions::{Session, StoredMessage},
    tokens, tools,
};

/// Run one user request to completion, streaming progress to `tx`.
pub async fn run_turn(
    state: Arc<AppState>,
    session_id: String,
    text: String,
    attachments: Vec<String>,
    tx: UnboundedSender<ChatEvent>,
) {
    let cancel = state.cancel_token(&session_id).await;
    let result =
        run_turn_inner(&state, &session_id, text, attachments, &tx, &cancel).await;

    match result {
        Ok(()) => {}
        Err(error) => {
            let message = format!("{error:#}");
            if message == "cancelled" {
                let _ = tx.send(ChatEvent::Cancelled);
            } else {
                crate::app::log_line(&format!("chat error in {session_id}: {message}"));
                let _ = tx.send(ChatEvent::Error { message });
            }
        }
    }

    state.finish_run(&session_id).await;
}

async fn run_turn_inner(
    state: &Arc<AppState>,
    session_id: &str,
    text: String,
    attachments: Vec<String>,
    tx: &UnboundedSender<ChatEvent>,
    cancel: &CancellationToken,
) -> Result<()> {
    let mut session = state
        .sessions
        .read()
        .await
        .get(session_id)
        .ok_or_else(|| anyhow!("Session not found"))?;

    let config = state.config.read().await.clone();
    let (provider, model) = config
        .resolve_model(session.provider_id.as_deref(), session.model_id.as_deref())
        .ok_or_else(|| {
            anyhow!("No model is configured. Open Settings and connect a provider first.")
        })?;

    session.provider_id = Some(provider.id.clone());
    session.model_id = Some(model.id.clone());
    session.context_max = (model.context as u64).max(1);

    let workspace = Workspace::new(&session.workspace)
        .with_context(|| format!("Project directory is not available: {}", session.workspace))?;

    let (content, attachment_names) = build_user_content(&text, &attachments)?;
    let user_message = StoredMessage::user(content, attachment_names);
    session.push(user_message.clone());
    state.save_session(&session).await;
    let _ = tx.send(ChatEvent::UserMessage {
        message: serde_json::to_value(&user_message)?,
    });

    let system = prompt::system_prompt(&workspace.display_root());
    let tool_specs = tools::specs();
    let system_tokens = tokens::estimate(&system);
    let tool_tokens = tokens::estimate(&tool_specs.to_string());

    let client = LlmClient::new(&provider.base_url, Some(provider.api_key.as_str()))?;
    let max_steps = config.max_steps.clamp(1, 100);
    let mut context_used = session
        .estimate_context(system_tokens, tool_tokens)
        .max(1);

    session.context_used = context_used;
    let _ = tx.send(ChatEvent::Usage {
        prompt_tokens: 0,
        completion_tokens: 0,
        context_used,
        context_max: session.context_max,
    });

    let mut finished = false;

    for step in 0..max_steps {
        if cancel.is_cancelled() {
            bail!("cancelled");
        }

        let _ = tx.send(ChatEvent::TurnStart { step });

        let mut api_messages = Vec::with_capacity(session.messages.len() + 1);
        api_messages.push(json!({ "role": "system", "content": system }));
        for message in &session.messages {
            api_messages.push(message.to_api());
        }

        let turn = client
            .stream_completion(
                &model.id,
                api_messages,
                tool_specs.clone(),
                config.temperature,
                cancel,
                tx,
            )
            .await?;

        if turn.usage.prompt_tokens > 0 {
            session.usage.prompt_tokens = turn.usage.prompt_tokens;
        }
        if turn.usage.completion_tokens > 0 {
            session.usage.completion_tokens += turn.usage.completion_tokens;
        }

        if turn.tool_calls.is_empty()
            && turn.content.trim().is_empty()
            && turn.reasoning.trim().is_empty()
        {
            bail!("The model returned an empty response.");
        }

        let tool_calls_json = if turn.tool_calls.is_empty() {
            None
        } else {
            Some(Value::Array(
                turn.tool_calls
                    .iter()
                    .map(|call| {
                        json!({
                            "id": call.id,
                            "type": "function",
                            "function": {
                                "name": call.name,
                                "arguments": call.arguments,
                            }
                        })
                    })
                    .collect(),
            ))
        };

        let assistant = StoredMessage::assistant(
            turn.content.clone(),
            tool_calls_json,
            Some(turn.reasoning.clone()),
        );
        let assistant_value = serde_json::to_value(&assistant)?;
        session.push(assistant);
        state.save_session(&session).await;
        let _ = tx.send(ChatEvent::AssistantDone {
            message: assistant_value,
        });

        context_used = session.estimate_context(system_tokens, tool_tokens);
        if turn.usage.prompt_tokens > 0 {
            context_used =
                context_used.max(turn.usage.prompt_tokens + turn.usage.completion_tokens);
        }
        session.context_used = context_used;
        let _ = tx.send(ChatEvent::Usage {
            prompt_tokens: turn.usage.prompt_tokens,
            completion_tokens: turn.usage.completion_tokens,
            context_used,
            context_max: session.context_max,
        });

        if turn.tool_calls.is_empty() {
            if turn.content.trim().is_empty() {
                bail!("The model returned an empty response.");
            }
            finished = true;
            break;
        }

        for call in &turn.tool_calls {
            execute_tool(
                state, &mut session, &workspace, &config, call, step, tx, cancel,
            )
            .await?;

            context_used = session.estimate_context(system_tokens, tool_tokens);
            session.context_used = context_used;
            let _ = tx.send(ChatEvent::Usage {
                prompt_tokens: 0,
                completion_tokens: 0,
                context_used,
                context_max: session.context_max,
            });
        }
    }

    if !finished {
        bail!(
            "Reached the maximum number of steps ({max_steps}). The task is not finished."
        );
    }

    session.context_used = context_used;
    state.save_session(&session).await;
    let _ = tx.send(ChatEvent::Done {
        session: session.summary(),
        context_used,
        context_max: session.context_max,
    });
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn execute_tool(
    state: &Arc<AppState>,
    session: &mut Session,
    workspace: &Workspace,
    config: &Config,
    call: &ToolCall,
    step: usize,
    tx: &UnboundedSender<ChatEvent>,
    cancel: &CancellationToken,
) -> Result<()> {
    let parsed = serde_json::from_str::<Value>(&call.arguments);
    let args = match &parsed {
        Ok(Value::Object(object)) => Value::Object(object.clone()),
        Ok(other) => json!({ "value": other }),
        Err(_) => json!({}),
    };

    let _ = tx.send(ChatEvent::ToolStart {
        id: call.id.clone(),
        name: call.name.clone(),
        args: args.clone(),
        step,
    });

    let started = Instant::now();
    let mut output;
    let mut ok;

    if let Err(error) = &parsed {
        output = format!(
            "Tool arguments were not valid JSON: {error}. Raw arguments: {}",
            truncate(&call.arguments, 2000)
        );
        ok = false;
    } else {
        let mut denied = false;
        if let Some(kind) = tools::approval_kind(&call.name) {
            let (auto_key, allowed_by_config) = match kind {
                tools::ApprovalKind::Edit => ("edit", config.auto_approve_edits),
                tools::ApprovalKind::Command => ("command", config.auto_approve_commands),
            };
            let auto = allowed_by_config || state.is_auto_approved(&session.id, auto_key).await;
            if !auto {
                let (title, detail) = tools::describe_approval(&call.name, &args);
                let decision = state
                    .request_approval(
                        &session.id,
                        &call.name,
                        auto_key,
                        title,
                        detail,
                        tx,
                        cancel,
                    )
                    .await;
                if decision == ApprovalDecision::Deny {
                    denied = true;
                }
            }
        }

        if denied {
            output = "The user denied this action. Do not repeat it without a clear reason; propose an alternative or ask what to do next.".to_string();
            ok = false;
        } else {
            let workspace = workspace.clone();
            let name = call.name.clone();
            let arguments = args.clone();
            let result = tokio::task::spawn_blocking(move || {
                tools::execute(&name, &workspace, &arguments)
            })
            .await;

            match result {
                Ok(Ok(value)) => {
                    output = value;
                    ok = true;
                }
                Ok(Err(error)) => {
                    output = format!("Tool error: {error:#}");
                    ok = false;
                }
                Err(error) => {
                    output = format!("Tool task failed: {error}");
                    ok = false;
                }
            }
        }
    }

    if cancel.is_cancelled() {
        bail!("cancelled");
    }

    let duration_ms = started.elapsed().as_millis() as u64;
    let stored = truncate(&output, 40_000);
    let message = StoredMessage::tool_result(
        call.id.clone(),
        stored,
        call.name.clone(),
        args,
        ok,
        duration_ms,
    );
    session.push(message);
    state.save_session(session).await;

    let _ = tx.send(ChatEvent::ToolEnd {
        id: call.id.clone(),
        name: call.name.clone(),
        ok,
        output: truncate(&output, 12_000),
        duration_ms,
    });

    Ok(())
}

fn build_user_content(text: &str, attachments: &[String]) -> Result<(String, Vec<String>)> {
    let mut content = text.trim().to_string();
    let mut names = Vec::new();
    if attachments.is_empty() {
        return Ok((content, names));
    }

    let mut block = String::from("\n\n<attached_files>\n");
    for attachment in attachments {
        let path = PathBuf::from(attachment);
        if !path.is_file() {
            block.push_str(&format!("--- {attachment} ---\n[file not found]\n"));
            continue;
        }
        let metadata = std::fs::metadata(&path)?;
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| attachment.clone());
        names.push(name.clone());

        if metadata.len() > 1_500_000 {
            block.push_str(&format!(
                "--- {name} ({attachment}) ---\n[file too large: {} bytes]\n",
                metadata.len()
            ));
            continue;
        }
        let bytes = std::fs::read(&path)?;
        if bytes.iter().take(2048).any(|byte| *byte == 0) {
            block.push_str(&format!(
                "--- {name} ({attachment}) ---\n[binary file omitted]\n"
            ));
        } else {
            let text = String::from_utf8_lossy(&bytes);
            block.push_str(&format!(
                "--- {name} ({attachment}) ---\n{}\n",
                truncate(&text, 100_000)
            ));
        }
    }
    block.push_str("</attached_files>");
    content.push_str(&block);
    Ok((content, names))
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    out.push_str("\n… [truncated]");
    out
}
