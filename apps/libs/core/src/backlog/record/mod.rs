//! Shared loading, parsing, and rendering support for backlog records.

mod body;
mod front_matter;
mod render;

#[cfg(test)]
mod tests;

pub(crate) use body::{criteria, description, section};
pub(crate) use front_matter::{CommonFrontMatter, parse as parse_front_matter};
pub(crate) use render::{
    ListRow, criterion_texts, encode_json, push_criteria, push_dates, push_description,
    push_labeled, push_numbered_criteria, push_section, render_list,
};
pub use render::{OutputFormat, ViewMode};

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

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

/// Locates the active or archived file for `id` under `base`.
///
/// # Errors
///
/// Returns [`RecordError::NotFound`] when neither `base/{id}.{extension}` nor
/// `base/archive/{id}.{extension}` exists.
pub(crate) fn locate_record(
    base: &Path,
    id: &str,
    extension: &str,
    kind: &'static str,
) -> Result<PathBuf, RecordError> {
    let active = base.join(format!("{id}.{extension}"));
    let archived = base.join("archive").join(format!("{id}.{extension}"));
    if active.is_file() {
        Ok(active)
    } else if archived.is_file() {
        Ok(archived)
    } else {
        Err(not_found(kind, id))
    }
}

/// Builds a [`RecordError::NotFound`] for a record of `kind` with `id`.
pub(crate) fn not_found(kind: &'static str, id: &str) -> RecordError {
    RecordError::NotFound {
        kind,
        id: id.to_owned(),
    }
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
        return Err(not_found(kind, id));
    }
    let base = project_root.join(&config.backlog_directory).join(folder);
    let path = locate_record(&base, id, "md", kind)?;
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

/// Reads and parses every Markdown record in one active folder, ordered by file path.
///
/// The archive folder is never read, so archived records are excluded. A
/// missing folder is treated as an empty list rather than an error.
///
/// # Errors
///
/// Returns [`RecordError::Io`] when the folder or a record file cannot be read,
/// and the parse error from `parse` when a record is invalid.
pub(crate) fn read_folder<T>(
    project_root: &Path,
    config: &Config,
    folder: &str,
    parse: impl Fn(&str) -> Result<T, RecordError>,
) -> Result<Vec<T>, RecordError> {
    let base = project_root.join(&config.backlog_directory).join(folder);
    record_paths(&base, "md")?
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path)
                .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))?;
            parse(&text)
        })
        .collect()
}

/// Lists the files under `base` whose extension is `extension`, ordered by path.
///
/// A missing folder is an empty list rather than an error.
pub(crate) fn record_paths(base: &Path, extension: &str) -> Result<Vec<PathBuf>, RecordError> {
    #[cfg(feature = "test-instrumentation")]
    crate::test_instrumentation::directory_scan(base);
    let entries = match fs::read_dir(base) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(RecordError::Io(format!("{}: {error}", base.display()))),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|error| RecordError::Io(format!("{}: {error}", base.display())))?
            .path();
        if path.is_file() && has_extension(&path, extension) {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().and_then(|value| value.to_str()) == Some(extension)
}

fn line_without_eol(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}
