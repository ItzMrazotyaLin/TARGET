//! Tool catalogue exposed to the model.

mod command;
mod files;

use anyhow::{anyhow, Result};
use serde_json::{json, Value};

use crate::sandbox::Workspace;

/// Categories that require explicit user consent before execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalKind {
    Edit,
    Command,
}

pub fn approval_kind(name: &str) -> Option<ApprovalKind> {
    match name {
        "write_file" | "edit_file" | "create_directory" => Some(ApprovalKind::Edit),
        "run_command" => Some(ApprovalKind::Command),
        _ => None,
    }
}

/// Human-readable title and preview for the approval card.
pub fn describe_approval(name: &str, args: &Value) -> (String, String) {
    let path = args.get("path").and_then(Value::as_str).unwrap_or("?");
    match name {
        "write_file" => {
            let content = args.get("content").and_then(Value::as_str).unwrap_or("");
            let total_lines = content.lines().count();
            let preview = content.lines().take(60).collect::<Vec<_>>().join("\n");
            let more = if total_lines > 60 { "\n…" } else { "" };
            (
                "Запись файла".to_string(),
                format!(
                    "{path}\n{total_lines} строк, {} байт\n\n{preview}{more}",
                    content.len()
                ),
            )
        }
        "edit_file" => {
            let old = args.get("old_string").and_then(Value::as_str).unwrap_or("");
            let new = args.get("new_string").and_then(Value::as_str).unwrap_or("");
            (
                "Изменение файла".to_string(),
                format!(
                    "{path}\n\nБыло:\n{}\n\nСтанет:\n{}",
                    trim_block(old, 1400),
                    trim_block(new, 1400)
                ),
            )
        }
        "create_directory" => (
            "Создание папки".to_string(),
            format!("{path}\n\nПапка будет создана внутри проекта."),
        ),
        "run_command" => {
            let command = args.get("command").and_then(Value::as_str).unwrap_or("");
            let cwd = args.get("cwd").and_then(Value::as_str).unwrap_or(".");
            (
                "Команда оболочки".to_string(),
                format!("$ {command}\n\nРабочая папка: {cwd}"),
            )
        }
        _ => ("Требуется разрешение".to_string(), path.to_string()),
    }
}

fn trim_block(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(limit).collect();
        out.push_str("\n…");
        out
    }
}

/// JSON schemas for every tool, in advertisement order.
pub fn specs() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "list_files",
                "description": "List files and directories inside the project. Use recursive=true for a tree. Results are capped.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "Relative directory path. Defaults to the project root."},
                        "recursive": {"type": "boolean", "description": "Walk subdirectories as well."},
                        "max_depth": {"type": "integer", "description": "Maximum depth when recursive (1-12)."},
                        "limit": {"type": "integer", "description": "Maximum number of entries to return (default 400)."}
                    },
                    "required": []
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "Read a UTF-8 text file. Large files can be paged with offset and limit.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "Relative file path."},
                        "offset": {"type": "integer", "description": "First line to return (1-based, default 1)."},
                        "limit": {"type": "integer", "description": "Maximum lines to return (default 400, max 5000)."}
                    },
                    "required": ["path"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "search_text",
                "description": "Search for text across project files. Returns path, line number, and matching line.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": {"type": "string", "description": "Text or regular expression to find."},
                        "path": {"type": "string", "description": "Relative directory or file to search. Defaults to the project root."},
                        "include": {"type": "string", "description": "Optional glob for file names, for example *.rs or *.ts."},
                        "regex": {"type": "boolean", "description": "Treat query as a regular expression."},
                        "case_sensitive": {"type": "boolean", "description": "Match case exactly."},
                        "limit": {"type": "integer", "description": "Maximum matches to return (default 100)."}
                    },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "write_file",
                "description": "Create or overwrite a text file inside the project. Missing parent directories are created. Requires user approval.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "Relative file path."},
                        "content": {"type": "string", "description": "Complete new file content."}
                    },
                    "required": ["path", "content"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "edit_file",
                "description": "Replace an exact text fragment in a file. Use this for targeted changes. Requires user approval.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "Relative file path."},
                        "old_string": {"type": "string", "description": "Exact text to replace, including indentation."},
                        "new_string": {"type": "string", "description": "Replacement text."},
                        "replace_all": {"type": "boolean", "description": "Replace every occurrence instead of requiring a unique match."}
                    },
                    "required": ["path", "old_string", "new_string"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "create_directory",
                "description": "Create a directory inside the project. Requires user approval.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "Relative directory path."}
                    },
                    "required": ["path"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "run_command",
                "description": "Run a non-interactive shell command inside the project and return its output. Requires user approval.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "command": {"type": "string", "description": "Command line to execute."},
                        "cwd": {"type": "string", "description": "Relative working directory. Defaults to the project root."},
                        "timeout_secs": {"type": "integer", "description": "Timeout in seconds (default 120, max 600)."}
                    },
                    "required": ["command"]
                }
            }
        }
    ])
}

pub fn execute(name: &str, workspace: &Workspace, args: &Value) -> Result<String> {
    match name {
        "list_files" => files::list_files(workspace, args),
        "read_file" => files::read_file(workspace, args),
        "search_text" => files::search_text(workspace, args),
        "write_file" => files::write_file(workspace, args),
        "edit_file" => files::edit_file(workspace, args),
        "create_directory" => files::create_directory(workspace, args),
        "run_command" => command::run_command(workspace, args),
        other => Err(anyhow!("Unknown tool: {other}")),
    }
}

pub(crate) fn required_str<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Missing required argument: {key}"))
}
