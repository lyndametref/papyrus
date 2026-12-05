//! Relocation of a configured folder during a set.

mod conflict;
pub(super) mod move_tree;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::model::Config;

use super::ConfigError;
use super::path::resolve_existing_ancestor;

/// A configured folder value that moves its whole folder when it changes.
pub(super) enum FolderKey {
    Backlog,
    Decision,
    Doc,
    DocumentType(String),
}

impl FolderKey {
    /// Parses a selector that addresses one folder-valued key.
    pub(super) fn parse(selector: &str) -> Option<Self> {
        match selector {
            "backlog_directory" => Some(Self::Backlog),
            "decision_directory" => Some(Self::Decision),
            "doc_directory" => Some(Self::Doc),
            _ => document_type_slug(selector).map(Self::DocumentType),
        }
    }

    /// Returns the source and destination folder for this key.
    pub(super) fn pair(
        &self,
        old: &Config,
        new: &Config,
        project_root: &Path,
    ) -> Option<(PathBuf, PathBuf)> {
        Some((
            folder(self, old, project_root)?,
            folder(self, new, project_root)?,
        ))
    }
}

fn document_type_slug(selector: &str) -> Option<String> {
    let mut parts = selector.split('.');
    let family = parts.next()?;
    let slug = parts.next()?;
    let key = parts.next()?;
    (family == "document_types" && key == "directory" && parts.next().is_none())
        .then(|| slug.to_owned())
}

fn folder(key: &FolderKey, config: &Config, project_root: &Path) -> Option<PathBuf> {
    match key {
        FolderKey::Backlog => Some(project_root.join(&config.backlog_directory)),
        FolderKey::Decision => Some(project_root.join(&config.decision_directory)),
        FolderKey::Doc => Some(project_root.join(&config.doc_directory)),
        FolderKey::DocumentType(slug) => {
            let entry = config.document_types.get(slug)?;
            Some(
                project_root
                    .join(&config.doc_directory)
                    .join(&entry.directory),
            )
        }
    }
}

/// The outcome of relocating one folder.
#[derive(Debug)]
pub(super) struct MoveReport {
    /// Whether a cross-device copy-then-remove was used instead of one rename.
    pub(super) non_atomic: bool,
}

/// Relocates every entry of `source` into `destination`.
///
/// # Errors
///
/// Returns a validation outcome when a path resolves outside the project, the
/// two folders overlap, or an entry already exists at the destination.
/// [`ConfigError::Io`] reports a failed read, move, or cleanup.
pub(super) fn relocate(
    project_root: &Path,
    selector: &str,
    source: &Path,
    destination: &Path,
) -> Result<MoveReport, ConfigError> {
    if source == destination {
        return Ok(MoveReport { non_atomic: false });
    }
    validate_folders(project_root, selector, source, destination)?;
    if !source.is_dir() {
        return Ok(MoveReport { non_atomic: false });
    }
    if !destination.exists() {
        return move_tree::move_whole(source, destination, selector);
    }
    conflict::ensure_destination_directory(destination, selector)?;
    conflict::ensure_no_conflicts(source, destination, selector)?;
    move_tree::merge(source, destination, selector)
}

/// Confines both folder paths to the canonical project and rejects overlap.
fn validate_folders(
    project_root: &Path,
    selector: &str,
    source: &Path,
    destination: &Path,
) -> Result<(), ConfigError> {
    let canonical_project =
        fs::canonicalize(project_root).map_err(|error| io_error(selector, project_root, error))?;
    ensure_within_project(&canonical_project, source, selector)?;
    ensure_within_project(&canonical_project, destination, selector)?;
    ensure_disjoint(source, destination, selector)
}

/// Rejects a folder path that resolves outside the canonical project root.
fn ensure_within_project(
    canonical_project: &Path,
    path: &Path,
    selector: &str,
) -> Result<(), ConfigError> {
    let resolved =
        resolve_existing_ancestor(path).map_err(|error| io_error(selector, path, error))?;
    if resolved.starts_with(canonical_project) {
        return Ok(());
    }
    Err(validation(
        selector,
        &format!("{} resolves outside the project directory", path.display()),
    ))
}

fn ensure_disjoint(source: &Path, destination: &Path, selector: &str) -> Result<(), ConfigError> {
    if destination.starts_with(source) || source.starts_with(destination) {
        return Err(validation(
            selector,
            "the source and destination folders overlap",
        ));
    }
    Ok(())
}

pub(super) fn io_error(selector: &str, path: &Path, error: io::Error) -> ConfigError {
    ConfigError::Io(format!("{selector}: {}: {error}", path.display()))
}

pub(super) fn validation(selector: &str, reason: &str) -> ConfigError {
    ConfigError::Validation(vec![format!("{selector}: {reason}")])
}
