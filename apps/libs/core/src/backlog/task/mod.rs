//! Loading and rendering one task record.

mod body;
mod front_matter;
mod list;
pub(crate) mod readiness;
mod render;

pub use super::record::{OutputFormat, ViewMode};
pub use list::{FILTERS, FilterField, FilterSpec, SortField, TaskListOptions};

#[cfg(test)]
mod tests;

use std::path::Path;

use super::record::{Criterion, RecordError, load_record};
use crate::model::Config;

/// One loaded task record.
#[derive(Debug)]
pub struct Task {
    id: String,
    title: String,
    status: Option<String>,
    description: Option<String>,
    criteria: Vec<Criterion>,
    milestone: Option<String>,
    assignees: Vec<String>,
    labels: Vec<String>,
    references: Vec<String>,
    blocked_by: Vec<String>,
    created_date: Option<String>,
    updated_date: Option<String>,
}

impl Task {
    /// Loads an active task, falling back to the task archive folder.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the identifier is not a task
    /// identifier or neither folder holds it, [`RecordError::Io`] when the file
    /// cannot be read, and [`RecordError::Parse`] when the file is not a valid
    /// task record.
    pub fn load(project_root: &Path, config: &Config, id: &str) -> Result<Self, RecordError> {
        load_record(
            project_root,
            config,
            "tasks",
            &config.task_prefix,
            "task",
            id,
            Self::parse,
        )
    }

    /// Parses one task record and its numbered acceptance criteria.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Parse`] when the front-matter block is missing,
    /// unclosed, or not valid YAML with the required `id` and `title` keys.
    pub fn parse(text: &str) -> Result<Self, RecordError> {
        front_matter::parse(text)
    }

    /// Renders the task in the requested mode and encoding.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, mode: ViewMode, format: OutputFormat) -> Result<String, RecordError> {
        render::render(self, mode, format)
    }

    /// Loads the active tasks and applies the list filters, sort, and limit.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Io`] when a folder or record file cannot be read,
    /// and [`RecordError::Parse`] when a task or milestone is invalid.
    pub fn list(
        project_root: &Path,
        config: &Config,
        options: &TaskListOptions,
    ) -> Result<Vec<Self>, RecordError> {
        list::load(project_root, config, options)
    }

    /// Renders task list rows as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render_list(tasks: &[Self], format: OutputFormat) -> Result<String, RecordError> {
        list::render(tasks, format)
    }
}
