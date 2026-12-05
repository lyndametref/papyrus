//! Loading and rendering one release record.

mod front_matter;
mod list;
mod render;

pub use super::record::OutputFormat;

#[cfg(test)]
mod tests;

use std::path::Path;

use super::record::{RecordError, load_record};
use crate::model::Config;

/// One loaded release record.
#[derive(Debug)]
pub struct Release {
    id: String,
    title: String,
    status: Option<String>,
    description: Option<String>,
    labels: Vec<String>,
    references: Vec<String>,
    created_date: Option<String>,
    updated_date: Option<String>,
}

impl Release {
    /// Loads an active release, falling back to the release archive folder.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the identifier is not a release
    /// identifier or neither folder holds it, [`RecordError::Io`] when the file
    /// cannot be read, and [`RecordError::Parse`] when the file is not a valid
    /// release record.
    pub fn load(project_root: &Path, config: &Config, id: &str) -> Result<Self, RecordError> {
        load_record(
            project_root,
            config,
            "releases",
            &config.release_prefix,
            "release",
            id,
            Self::parse,
        )
    }

    /// Parses one release record.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Parse`] when the front-matter block is missing,
    /// unclosed, or not valid YAML with the required `id` and `title` keys.
    pub fn parse(text: &str) -> Result<Self, RecordError> {
        front_matter::parse(text)
    }

    /// Renders the release in the requested encoding.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, format: OutputFormat) -> Result<String, RecordError> {
        render::render(self, format)
    }

    /// Loads the active releases, excluding archived records.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Io`] when the release folder or a release file
    /// cannot be read, and [`RecordError::Parse`] when a release is invalid.
    pub fn list(project_root: &Path, config: &Config) -> Result<Vec<Self>, RecordError> {
        list::load(project_root, config)
    }

    /// Renders release list rows as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render_list(releases: &[Self], format: OutputFormat) -> Result<String, RecordError> {
        list::render(releases, format)
    }
}
