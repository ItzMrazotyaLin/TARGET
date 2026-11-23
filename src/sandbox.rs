//! Path policy for the agent's working directory.
//!
//! Every filesystem tool resolves its path through a [`Workspace`]:
//!
//! - empty, absolute, and home (`~`) paths are rejected;
//! - `..` components are rejected before any filesystem access;
//! - existing paths are canonicalised and must stay under the root, which
//!   also defeats symlink escapes;
//! - new paths are created one component at a time, canonicalising each
//!   component so a symlink cannot lead outside the root.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{anyhow, bail, Context, Result};

/// A canonical working directory and the path rules that guard it.
#[derive(Debug, Clone)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let requested = root.as_ref();
        let root = requested
            .canonicalize()
            .with_context(|| format!("Unable to open working directory: {:?}", requested))?;
        if !root.is_dir() {
            bail!("Working directory is not a directory: {:?}", root);
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn display_root(&self) -> String {
        display_path(&self.root)
    }

    /// Resolve a path that must already exist inside the workspace.
    pub fn resolve_existing(&self, requested: &str) -> Result<PathBuf> {
        let requested = validate_relative(requested)?;
        let candidate = self
            .root
            .join(requested)
            .canonicalize()
            .with_context(|| format!("Path does not exist or cannot be resolved: {requested}"))?;
        if !candidate.starts_with(&self.root) {
            bail!("Path is outside the allowed working directory");
        }
        Ok(candidate)
    }

    /// Resolve a file destination, creating missing parent directories safely.
    pub fn resolve_for_write(&self, requested: &str) -> Result<PathBuf> {
        let requested = validate_relative(requested)?;
        let relative = Path::new(requested);
        if relative.as_os_str().is_empty() || requested == "." {
            bail!("A file path is required");
        }
        let file_name = relative
            .file_name()
            .ok_or_else(|| anyhow!("Invalid destination file name"))?
            .to_os_string();

        let parent_rel = relative.parent().unwrap_or_else(|| Path::new(""));
        self.ensure_dir(parent_rel)?;

        let parent = self
            .root
            .join(parent_rel)
            .canonicalize()
            .with_context(|| format!("Parent directory cannot be resolved: {requested}"))?;
        if !parent.starts_with(&self.root) {
            bail!("Path is outside the allowed working directory");
        }
        Ok(parent.join(file_name))
    }

    /// Create (or validate) a directory inside the workspace.
    pub fn resolve_directory(&self, requested: &str) -> Result<PathBuf> {
        let requested = validate_relative(requested)?;
        if requested == "." {
            return Ok(self.root.clone());
        }
        self.ensure_dir(Path::new(requested))?;
        let path = self
            .root
            .join(requested)
            .canonicalize()
            .with_context(|| format!("Directory cannot be resolved: {requested}"))?;
        if !path.starts_with(&self.root) {
            bail!("Path is outside the allowed working directory");
        }
        Ok(path)
    }

    /// Render a workspace path relative to the root for display.
    pub fn relative(&self, path: &Path) -> String {
        let relative = path.strip_prefix(&self.root).unwrap_or(path);
        let text = display_path(relative);
        if text.is_empty() {
            ".".to_string()
        } else {
            text
        }
    }

    fn ensure_dir(&self, relative: &Path) -> Result<()> {
        let mut current = self.root.clone();
        for component in relative.components() {
            let Component::Normal(name) = component else {
                continue;
            };
            current.push(name);
            if current.exists() {
                let canonical = current
                    .canonicalize()
                    .with_context(|| format!("Cannot resolve directory: {:?}", current))?;
                if !canonical.starts_with(&self.root) {
                    bail!("Path is outside the allowed working directory");
                }
                if !canonical.is_dir() {
                    bail!("Path component is not a directory: {:?}", canonical);
                }
                current = canonical;
            } else {
                fs::create_dir(&current)
                    .with_context(|| format!("Unable to create directory: {:?}", current))?;
                let canonical = current
                    .canonicalize()
                    .with_context(|| format!("Cannot resolve new directory: {:?}", current))?;
                if !canonical.starts_with(&self.root) {
                    bail!("Path is outside the allowed working directory");
                }
                current = canonical;
            }
        }
        Ok(())
    }
}

/// Validate a user/model supplied relative path before joining it to the root.
fn validate_relative(requested: &str) -> Result<&str> {
    let requested = requested.trim();
    if requested.is_empty() {
        bail!("Empty file path");
    }
    if requested.starts_with('/') || requested.starts_with('\\') || requested.starts_with('~') {
        bail!("Absolute and home-directory paths are not allowed");
    }
    for component in Path::new(requested).components() {
        match component {
            Component::ParentDir => {
                bail!("Parent-directory components ('..') are not allowed");
            }
            Component::RootDir | Component::Prefix(_) => {
                bail!("Absolute paths are not allowed");
            }
            Component::CurDir | Component::Normal(_) => {}
        }
    }
    Ok(requested)
}

/// Strip the Windows extended-length prefix for display.
pub fn display_path(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}
