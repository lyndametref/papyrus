//! Shared loading, parsing, and rendering support for backlog records.

mod body;
mod front_matter;
mod render;

pub(crate) use body::{criteria, description};
pub(crate) use front_matter::parse as parse_front_matter;
pub use render::{OutputFormat, ViewMode};
pub(crate) use render::{
    criterion_texts, encode_json, push_criteria, push_dates, push_description, push_labeled,
    push_numbered_criteria,
};

use std::fmt;
use std::fs;
use std::path::Path;

use crate::model::Config;

/// A failure while loading or rendering one backlog record.
#[derive(Debug)]
pub enum RecordError {
    /// No record of the named kind exists in the active or archive folder.
    NotFound {
        /// The record kind, such as `task` or `milestone`.
        kind: &'static str,
        /// The identifier that was not found.
        id: String,
    },
    /// A record file could not be read.
    Io(String),
    /// A record file is not a valid record.
    Parse(String),
    /// A view could not be encoded.
    Serialization(String),
}

impl RecordError {
    /// Returns the process exit code for this failure.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::NotFound { .. } => 3,
            Self::Io(_) | Self::Parse(_) | Self::Serialization(_) => 1,
        }
    }
}

impl fmt::Display for RecordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { kind, id } => write!(formatter, "{kind} {id} not found"),
            Self::Io(message) | Self::Parse(message) | Self::Serialization(message) => {
                formatter.write_str(message)
            }
        }
    }
}

impl std::error::Error for RecordError {}

/// One numbered acceptance criterion from a record body.
#[derive(Debug)]
pub(crate) struct Criterion {
    pub(crate) number: u32,
    pub(crate) text: String,
}

/// Returns whether `id` has the configured prefix and a numeric part.
#[must_use]
pub fn is_identifier(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// Reads a record from its active folder, falling back to the archive folder.
///
/// # Errors
///
/// Returns [`RecordError::NotFound`] when the identifier is not a valid
/// identifier for the folder prefix or neither folder holds it, and
/// [`RecordError::Io`] when the file cannot be read.
pub(crate) fn read_record(
    project_root: &Path,
    config: &Config,
    folder: &str,
    prefix: &str,
    kind: &'static str,
    id: &str,
) -> Result<String, RecordError> {
    if !is_identifier(id, prefix) {
        return Err(RecordError::NotFound {
            kind,
            id: id.to_owned(),
        });
    }
    let base = project_root.join(&config.backlog_directory).join(folder);
    let active = base.join(format!("{id}.md"));
    let archived = base.join("archive").join(format!("{id}.md"));
    let path = if active.is_file() {
        active
    } else if archived.is_file() {
        archived
    } else {
        return Err(RecordError::NotFound {
            kind,
            id: id.to_owned(),
        });
    };
    fs::read_to_string(&path)
        .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))
}

/// Reads a record from its active or archive folder and parses it.
///
/// # Errors
///
/// Returns the same errors as [`read_record`] plus the parse error from
/// `parse`.
pub(crate) fn load_record<T>(
    project_root: &Path,
    config: &Config,
    folder: &str,
    prefix: &str,
    kind: &'static str,
    id: &str,
    parse: impl FnOnce(&str) -> Result<T, RecordError>,
) -> Result<T, RecordError> {
    let text = read_record(project_root, config, folder, prefix, kind, id)?;
    parse(&text)
}

fn line_without_eol(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}
