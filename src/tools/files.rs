//! File-oriented tools: listing, reading, searching, and writing.

use std::{
    fs,
    path::Path,
};

use anyhow::{anyhow, bail, Context, Result};
use regex::{Regex, RegexBuilder};
use serde_json::Value;
use walkdir::WalkDir;

use crate::sandbox::Workspace;

use super::required_str;

const MAX_READ_CHARS: usize = 120_000;
const MAX_WRITE_BYTES: usize = 4 * 1024 * 1024;
const MAX_SEARCH_RESULTS: usize = 400;

pub fn list_files(ws: &Workspace, args: &Value) -> Result<String> {
    let path = args.get("path").and_then(Value::as_str).unwrap_or(".");
    let recursive = args
        .get("recursive")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let max_depth = args
        .get("max_depth")
        .and_then(Value::as_u64)
        .unwrap_or(3)
        .clamp(1, 12) as usize;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(400)
        .clamp(1, 2000) as usize;

    let root = ws.resolve_existing(path)?;
    if root.is_file() {
        let size = fs::metadata(&root).map(|meta| meta.len()).unwrap_or(0);
        return Ok(format!(
            "{} (file, {})",
            ws.relative(&root),
            human_size(size)
        ));
    }

    let walker = WalkDir::new(&root)
        .max_depth(if recursive { max_depth + 1 } else { 1 })
        .follow_links(false)
        .sort_by_file_name();

    let mut lines = Vec::new();
    let mut capped = false;
    for entry in walker.into_iter().filter_map(Result::ok) {
        if entry.depth() == 0 {
            continue;
        }
        if lines.len() >= limit {
            capped = true;
            break;
        }
        let relative = ws.relative(entry.path());
        if entry.file_type().is_dir() {
            lines.push(format!("{relative}/"));
        } else {
            let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
            lines.push(format!("{relative}  ({})", human_size(size)));
        }
    }

    if lines.is_empty() {
        return Ok(format!("{} is empty", ws.relative(&root)));
    }

    let mut out = format!(
        "{} entr{} under {}\n\n",
        lines.len(),
        if lines.len() == 1 { "y" } else { "ies" },
        ws.relative(&root)
    );
    out.push_str(&lines.join("\n"));
    if capped {
        out.push_str(&format!("\n\n… capped at {limit} entries"));
    }
    Ok(out)
}

pub fn read_file(ws: &Workspace, args: &Value) -> Result<String> {
    let path = required_str(args, "path")?;
    let offset = args
        .get("offset")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .max(1) as usize;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(400)
        .clamp(1, 5000) as usize;

    let full = ws.resolve_existing(path)?;
    if !full.is_file() {
        bail!("Not a file: {}", ws.relative(&full));
    }
    let metadata = fs::metadata(&full)?;
    if metadata.len() > 8 * 1024 * 1024 {
        bail!(
            "File is too large ({}). Use search_text or read a specific slice.",
            human_size(metadata.len())
        );
    }
    let bytes = fs::read(&full).with_context(|| format!("Unable to read {}", ws.relative(&full)))?;
    if bytes.iter().take(4096).any(|byte| *byte == 0) {
        bail!("File appears to be binary: {}", ws.relative(&full));
    }
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let total = lines.len();
    if total == 0 {
        return Ok(format!("{} is empty", ws.relative(&full)));
    }
    let start = (offset - 1).min(total);
    let end = (start + limit).min(total);
    let slice = lines[start..end].join("\n");

    let mut out = format!(
        "{} ({} lines, {})\n\n{}",
        ws.relative(&full),
        total,
        human_size(metadata.len()),
        slice
    );
    if end < total {
        out.push_str(&format!(
            "\n\n[lines {}-{} of {}; continue with offset={}]",
            start + 1,
            end,
            total,
            end + 1
        ));
    }
    if out.chars().count() > MAX_READ_CHARS {
        out = out.chars().take(MAX_READ_CHARS).collect();
        out.push_str("\n… [output truncated]");
    }
    Ok(out)
}

pub fn search_text(ws: &Workspace, args: &Value) -> Result<String> {
    let query = required_str(args, "query")?;
    let path = args.get("path").and_then(Value::as_str).unwrap_or(".");
    let include = args
        .get("include")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let use_regex = args
        .get("regex")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let case_sensitive = args
        .get("case_sensitive")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(100)
        .clamp(1, MAX_SEARCH_RESULTS as u64) as usize;

    let root = ws.resolve_existing(path)?;
    let pattern = if use_regex {
        query.to_string()
    } else {
        regex::escape(query)
    };
    let regex = RegexBuilder::new(&pattern)
        .case_insensitive(!case_sensitive)
        .build()
        .context("Invalid search pattern")?;
    let include_regex = include.and_then(|glob| glob_to_regex(glob).ok());

    let mut results = Vec::new();
    let mut capped = false;

    let walker = if root.is_file() {
        WalkDir::new(&root)
    } else {
        WalkDir::new(&root)
    };

    for entry in walker
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        if results.len() >= limit {
            capped = true;
            break;
        }
        if entry.file_type().is_dir() {
            continue;
        }
        let file_path = entry.path();
        if should_skip(file_path) {
            continue;
        }
        if let Some(include_regex) = &include_regex {
            let file_name = entry.file_name().to_string_lossy();
            let relative = ws.relative(file_path);
            if !include_regex.is_match(&file_name) && !include_regex.is_match(&relative) {
                continue;
            }
        }
        let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        if size > 2 * 1024 * 1024 {
            continue;
        }
        let bytes = match fs::read(file_path) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        if bytes.iter().take(2048).any(|byte| *byte == 0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        let relative = ws.relative(file_path);
        for (index, line) in text.lines().enumerate() {
            if regex.is_match(line) {
                let shown: String = line.trim().chars().take(240).collect();
                results.push(format!("{relative}:{}: {shown}", index + 1));
                if results.len() >= limit {
                    capped = true;
                    break;
                }
            }
        }
    }

    if results.is_empty() {
        return Ok(format!(
            "No matches for {query:?} under {}",
            ws.relative(&root)
        ));
    }
    let mut out = format!(
        "{} match{} for {query:?}\n\n{}",
        results.len(),
        if results.len() == 1 { "" } else { "es" },
        results.join("\n")
    );
    if capped {
        out.push_str(&format!("\n… capped at {limit} matches"));
    }
    Ok(out)
}

pub fn write_file(ws: &Workspace, args: &Value) -> Result<String> {
    let path = required_str(args, "path")?;
    let content = args
        .get("content")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Missing required argument: content"))?;
    if content.len() > MAX_WRITE_BYTES {
        bail!(
            "Content is too large ({} bytes); the limit is 4 MB",
            content.len()
        );
    }
    let full = ws.resolve_for_write(path)?;
    fs::write(&full, content.as_bytes())
        .with_context(|| format!("Unable to write {}", ws.relative(&full)))?;
    Ok(format!(
        "Wrote {} ({} lines, {}).",
        ws.relative(&full),
        content.lines().count(),
        human_size(content.len() as u64)
    ))
}

pub fn edit_file(ws: &Workspace, args: &Value) -> Result<String> {
    let path = required_str(args, "path")?;
    let old_string = args
        .get("old_string")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Missing required argument: old_string"))?;
    if old_string.is_empty() {
        bail!("old_string must not be empty");
    }
    let new_string = args
        .get("new_string")
        .and_then(Value::as_str)
        .unwrap_or("");
    let replace_all = args
        .get("replace_all")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let full = ws.resolve_existing(path)?;
    if !full.is_file() {
        bail!("Not a file: {}", ws.relative(&full));
    }
    let text = fs::read_to_string(&full)
        .with_context(|| format!("Unable to read {}", ws.relative(&full)))?;
    let count = text.matches(old_string).count();
    if count == 0 {
        bail!(
            "old_string was not found in {}. Read the file again and copy the exact text.",
            ws.relative(&full)
        );
    }
    if count > 1 && !replace_all {
        bail!(
            "old_string appears {count} times in {}. Add surrounding context or set replace_all=true.",
            ws.relative(&full)
        );
    }
    let updated = if replace_all {
        text.replace(old_string, new_string)
    } else {
        text.replacen(old_string, new_string, 1)
    };
    fs::write(&full, updated.as_bytes())
        .with_context(|| format!("Unable to write {}", ws.relative(&full)))?;
    Ok(format!(
        "Edited {}: replaced {} occurrence{}.",
        ws.relative(&full),
        if replace_all { count } else { 1 },
        if count == 1 { "" } else { "s" }
    ))
}

pub fn create_directory(ws: &Workspace, args: &Value) -> Result<String> {
    let path = required_str(args, "path")?;
    let full = ws.resolve_directory(path)?;
    Ok(format!("Directory ready: {}", ws.relative(&full)))
}

fn glob_to_regex(pattern: &str) -> Result<Regex> {
    let mut escaped = regex::escape(pattern.trim());
    escaped = escaped.replace(r"\*", ".*").replace(r"\?", ".");
    Regex::new(&format!("(?i)^{escaped}$")).context("Invalid glob pattern")
}

fn should_skip(path: &Path) -> bool {
    const SKIP: &[&str] = &[
        ".git",
        "node_modules",
        "target",
        "dist",
        "build",
        ".next",
        ".nuxt",
        ".venv",
        "venv",
        "__pycache__",
        ".idea",
        ".gradle",
        ".cache",
    ];
    path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        SKIP.contains(&name.as_ref())
    })
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
