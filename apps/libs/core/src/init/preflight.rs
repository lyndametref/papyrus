//! Boundary preflight and directory planning for initialization.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::InitError;
use crate::model::Config;

use super::runtime;

/// Computes every directory that initialization creates.
pub(super) fn layout_paths(project_dir: &Path, config: &Config) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let backlog = project_dir.join(&config.backlog_directory);
    paths.push(backlog.clone());
    for name in ["tasks", "milestones", "releases"] {
        paths.push(backlog.join(name));
    }
    let documents = project_dir.join(&config.doc_directory);
    paths.push(documents.clone());
    for entry in config.document_types.values() {
        paths.push(documents.join(&entry.directory));
    }
    if !config.decision_types.is_empty() {
        paths.push(project_dir.join(&config.decision_directory));
    }
    paths
}

/// Rejects a layout path or configuration entry that escapes the project.
///
/// # Errors
///
/// Returns [`InitError::Runtime`] when a path cannot be resolved or resolves
/// outside the project.
pub(super) fn check(
    project_dir: &Path,
    layout: &[PathBuf],
    configuration_path: &Path,
) -> Result<(), InitError> {
    for path in layout {
        ensure_within_project(project_dir, path)?;
    }
    ensure_configuration_within_project(project_dir, configuration_path)
}

fn ensure_within_project(project_dir: &Path, path: &Path) -> Result<(), InitError> {
    let resolved = resolve_existing_ancestor(path)?;
    if resolved.starts_with(project_dir) {
        Ok(())
    } else {
        Err(boundary_violation(path))
    }
}

fn ensure_configuration_within_project(project_dir: &Path, path: &Path) -> Result<(), InitError> {
    let parent = path.parent().ok_or_else(|| boundary_violation(path))?;
    ensure_within_project(project_dir, parent)?;
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(runtime(error)),
    };
    if metadata.file_type().is_symlink() {
        ensure_symlink_within_project(project_dir, path)
    } else {
        Ok(())
    }
}

/// A configuration symlink is replaced by an atomic rename, never followed, so
/// a dangling target is safe to replace. A link that resolves outside the
/// project is still rejected.
fn ensure_symlink_within_project(project_dir: &Path, path: &Path) -> Result<(), InitError> {
    let target = match fs::canonicalize(path) {
        Ok(target) => target,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(unresolved_boundary(path, &error)),
    };
    if target.starts_with(project_dir) {
        Ok(())
    } else {
        Err(boundary_violation(path))
    }
}

fn resolve_existing_ancestor(path: &Path) -> Result<PathBuf, InitError> {
    let mut current = path;
    loop {
        match fs::symlink_metadata(current) {
            Ok(_) => {
                return fs::canonicalize(current)
                    .map_err(|error| unresolved_boundary(path, &error));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                current = current.parent().ok_or_else(|| boundary_violation(path))?;
            }
            Err(error) => return Err(runtime(error)),
        }
    }
}

fn boundary_violation(path: &Path) -> InitError {
    InitError::Runtime(format!(
        "{} resolves outside the project directory",
        path.display()
    ))
}

fn unresolved_boundary(path: &Path, error: &std::io::Error) -> InitError {
    InitError::Runtime(format!(
        "cannot resolve {} inside the project directory: {error}",
        path.display()
    ))
}
