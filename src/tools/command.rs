//! Shell command execution confined to the project directory.

use std::{
    io::Read,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;

use crate::sandbox::Workspace;

pub fn run_command(ws: &Workspace, args: &Value) -> Result<String> {
    let command = args
        .get("command")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|command| !command.is_empty())
        .ok_or_else(|| anyhow!("Missing required argument: command"))?;
    let cwd = args.get("cwd").and_then(Value::as_str).unwrap_or(".");
    let timeout_secs = args
        .get("timeout_secs")
        .and_then(Value::as_u64)
        .unwrap_or(120)
        .clamp(1, 600);

    let dir = ws.resolve_existing(cwd)?;
    if !dir.is_dir() {
        bail!("cwd is not a directory: {}", ws.relative(&dir));
    }

    let mut builder = if cfg!(windows) {
        let mut command_builder = Command::new("cmd");
        command_builder.arg("/C").arg(command);
        command_builder
    } else {
        let mut command_builder = Command::new("sh");
        command_builder.arg("-c").arg(command);
        command_builder
    };

    let mut child = builder
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Unable to start the command")?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("Unable to capture command output"))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| anyhow!("Unable to capture command errors"))?;

    let stdout_handle = thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stdout.read_to_end(&mut buffer);
        buffer
    });
    let stderr_handle = thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stderr.read_to_end(&mut buffer);
        buffer
    });

    let started = Instant::now();
    let timeout = Duration::from_secs(timeout_secs);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait()? {
            Some(status) => break Some(status),
            None => {
                if started.elapsed() > timeout {
                    timed_out = true;
                    let _ = child.kill();
                    break child.wait().ok();
                }
                thread::sleep(Duration::from_millis(60));
            }
        }
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();

    let mut text = String::new();
    if !stdout.is_empty() {
        text.push_str(&String::from_utf8_lossy(&stdout));
    }
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(&stderr));
    }

    let code = status
        .and_then(|status| status.code())
        .map(|code| code.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let header = if timed_out {
        format!("Command timed out after {timeout_secs}s (exit code: {code})\n")
    } else {
        format!("exit code: {code}\n")
    };

    let body = if text.trim().is_empty() {
        "(no output)".to_string()
    } else {
        truncate(&text, 30_000)
    };

    Ok(format!("{header}\n{body}"))
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    out.push_str("\n… [output truncated]");
    out
}
