//! Loading and rendering one milestone record.

mod front_matter;
mod list;
mod render;

pub use super::record::{OutputFormat, ViewMode};

#[cfg(test)]
mod tests;

use std::path::Path;

use super::record::{Criterion, RecordError, load_record, read_folder};
use crate::model::Config;

/// One loaded milestone record.
#[derive(Debug)]
pub struct Milestone {
    id: String,
    title: String,
    status: Option<String>,
    description: Option<String>,
    release: Option<String>,
    criteria: Vec<Criterion>,
    implement: Vec<String>,
    labels: Vec<String>,
    references: Vec<String>,
    created_date: Option<String>,
    updated_date: Option<String>,
}

impl Milestone {
    /// Loads an active milestone, falling back to the milestone archive folder.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the identifier is not a milestone
    /// identifier or neither folder holds it, [`RecordError::Io`] when the file
    /// cannot be read, and [`RecordError::Parse`] when the file is not a valid
    /// milestone record.
    pub fn load(project_root: &Path, config: &Config, id: &str) -> Result<Self, RecordError> {
        load_record(
            project_root,
            config,
            "milestones",
            &config.milestone_prefix,
            "milestone",
            id,
            Self::parse,
        )
    }

    /// Parses one milestone record and its numbered acceptance criteria.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Parse`] when the front-matter block is missing,
    /// unclosed, or not valid YAML with the required `id` and `title` keys.
    pub fn parse(text: &str) -> Result<Self, RecordError> {
        front_matter::parse(text)
    }

    /// Renders the milestone in the requested mode and encoding.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, mode: ViewMode, format: OutputFormat) -> Result<String, RecordError> {
        render::render(self, mode, format)
    }

    /// Loads the active milestones, optionally restricted to ready milestones.
    ///
    /// When `ready` is set, only open milestones with at least one non-final
    /// task whose remaining work can be started are kept.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Io`] when a folder or record file cannot be read,
    /// and [`RecordError::Parse`] when a milestone or task is invalid.
    pub fn list(
        project_root: &Path,
        config: &Config,
        ready: bool,
    ) -> Result<Vec<Self>, RecordError> {
        list::load(project_root, config, ready)
    }

    /// Renders milestone list rows as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render_list(milestones: &[Self], format: OutputFormat) -> Result<String, RecordError> {
        list::render(milestones, format)
    }
}

/// Returns the identifiers of the active milestones assigned to `release`.
///
/// # Errors
///
/// Returns [`RecordError::Io`] when the milestone folder or a milestone file
/// cannot be read, and [`RecordError::Parse`] when a milestone is invalid.
pub(crate) fn ids_for_release(
    project_root: &Path,
    config: &Config,
    release: &str,
) -> Result<Vec<String>, RecordError> {
    Ok(
        read_folder(project_root, config, "milestones", Milestone::parse)?
            .into_iter()
            .filter(|milestone| milestone.release.as_deref() == Some(release))
            .map(|milestone| milestone.id)
            .collect(),
    )
}
