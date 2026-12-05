//! Loading and rendering one task record.

mod body;
mod front_matter;
mod render;

pub use render::{OutputFormat, ViewMode};

#[cfg(test)]
mod tests;

use std::fmt;
use std::fs;
use std::path::Path;

use crate::model::Config;

/// A failure while loading or rendering a task.
#[derive(Debug)]
pub enum TaskError {
    /// No task with the identifier exists in the active or archive folder.
    NotFound(String),
    /// A task file could not be read.
    Io(String),
    /// A task file is not a valid record.
    Parse(String),
    /// A view could not be encoded.
    Serialization(String),
}

impl TaskError {
    /// Returns the process exit code for this failure.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::NotFound(_) => 3,
            Self::Io(_) | Self::Parse(_) | Self::Serialization(_) => 1,
        }
    }
}

impl fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(formatter, "task {id} not found"),
            Self::Io(message) | Self::Parse(message) | Self::Serialization(message) => {
                formatter.write_str(message)
            }
        }
    }
}

impl std::error::Error for TaskError {}

/// Returns whether `id` has the configured task prefix and a numeric part.
#[must_use]
pub fn is_task_identifier(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
}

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

/// One numbered acceptance criterion from the task body.
#[derive(Debug)]
struct Criterion {
    number: u32,
    text: String,
}

impl Task {
    /// Loads an active task, falling back to the task archive folder.
    ///
    /// # Errors
    ///
    /// Returns [`TaskError::NotFound`] when the identifier is not a task
    /// identifier or neither folder holds it, [`TaskError::Io`] when the file
    /// cannot be read, and [`TaskError::Parse`] when the file is not a valid
    /// task record.
    pub fn load(project_root: &Path, config: &Config, id: &str) -> Result<Self, TaskError> {
        if !is_task_identifier(id, &config.task_prefix) {
            return Err(TaskError::NotFound(id.to_owned()));
        }
        let tasks = project_root.join(&config.backlog_directory).join("tasks");
        let active = tasks.join(format!("{id}.md"));
        let archived = tasks.join("archive").join(format!("{id}.md"));
        let path = if active.is_file() {
            active
        } else if archived.is_file() {
            archived
        } else {
            return Err(TaskError::NotFound(id.to_owned()));
        };
        let text = fs::read_to_string(&path)
            .map_err(|error| TaskError::Io(format!("{}: {error}", path.display())))?;
        Self::parse(&text)
    }

    /// Parses one task record and its numbered acceptance criteria.
    ///
    /// # Errors
    ///
    /// Returns [`TaskError::Parse`] when the front-matter block is missing,
    /// unclosed, or not valid YAML with the required `id` and `title` keys.
    pub fn parse(text: &str) -> Result<Self, TaskError> {
        front_matter::parse(text)
    }

    /// Renders the task in the requested mode and encoding.
    ///
    /// # Errors
    ///
    /// Returns [`TaskError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, mode: ViewMode, format: OutputFormat) -> Result<String, TaskError> {
        render::render(self, mode, format)
    }
}

fn line_without_eol(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}
