//! Loading and rendering one decision record.
//!
//! A decision is located from the identifier prefix and the configured folder
//! layout: the decision root for one configured type, the type's directory for
//! two or more, and an enclosing `archive/` subfolder for an archived record.

mod front_matter;
mod render;

pub use super::record::OutputFormat;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use super::record::{RecordError, is_identifier, locate_record, not_found, record_paths};
use crate::model::{Config, DecisionType};

/// One loaded decision record.
#[derive(Debug)]
pub struct Decision {
    id: String,
    title: String,
    decision_type: String,
    status: Option<String>,
    decision: Option<String>,
    context: Option<String>,
    consequences: Option<String>,
    superseded_by: Option<String>,
    labels: Vec<String>,
    references: Vec<String>,
    created_date: Option<String>,
    updated_date: Option<String>,
}

impl Decision {
    /// Loads one decision of the invoked type from its active or archive folder.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the identifier prefix names no
    /// configured decision type, when the prefix names a type other than
    /// `slug`, or when neither folder holds the record. Returns
    /// [`RecordError::Io`] when the file cannot be read and
    /// [`RecordError::Parse`] when the file is not a valid decision record.
    pub fn load(
        project_root: &Path,
        config: &Config,
        slug: &str,
        id: &str,
    ) -> Result<Self, RecordError> {
        let (decision_type, entry) = resolve_type(config, slug, id)?;
        let path = locate_record(
            &record_base(project_root, config, entry),
            id,
            "md",
            "decision",
        )?;
        let text = std::fs::read_to_string(&path)
            .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))?;
        Self::parse(&text, decision_type)
    }

    /// Parses one decision record of the named type.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Parse`] when the front-matter block is missing,
    /// unclosed, or not valid YAML with the required `id` and `title` keys.
    pub fn parse(text: &str, decision_type: &str) -> Result<Self, RecordError> {
        front_matter::parse(text, decision_type)
    }

    /// Renders the decision in the requested encoding.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render(&self, format: OutputFormat) -> Result<String, RecordError> {
        render::render(self, format)
    }

    /// Lists the active decisions of the configured type `slug`.
    ///
    /// Only the type's active folder is read, so the archive folder and every
    /// other configured type's directory are excluded.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::NotFound`] when the slug is not configured or a
    /// listed identifier prefix names another configured type,
    /// [`RecordError::Io`] when a decision folder or file cannot be read, and
    /// [`RecordError::Parse`] when a decision is invalid.
    pub fn list(
        project_root: &Path,
        config: &Config,
        slug: &str,
    ) -> Result<Vec<Self>, RecordError> {
        let entry = config
            .decision_types
            .get(slug)
            .ok_or_else(|| not_found("decision", slug))?;
        let base = record_base(project_root, config, entry);
        record_paths(&base, "md")?
            .into_iter()
            .map(|path| {
                let text = std::fs::read_to_string(&path)
                    .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))?;
                let decision = Self::parse(&text, slug)?;
                resolve_type(config, slug, &decision.id)?;
                Ok(decision)
            })
            .collect()
    }

    /// Renders decision list rows as plain text or JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Serialization`] when the JSON encoding fails.
    pub fn render_list(decisions: &[Self], format: OutputFormat) -> Result<String, RecordError> {
        render::render_list(decisions, format)
    }
}

/// Returns the configured type named by the identifier prefix.
fn resolve_type<'a>(
    config: &'a Config,
    slug: &str,
    id: &str,
) -> Result<(&'a str, &'a DecisionType), RecordError> {
    let resolved = config
        .decision_types
        .iter()
        .find(|(_, entry)| is_identifier(id, &entry.prefix));
    match resolved {
        Some((derived, entry)) if derived.as_str() == slug => Ok((derived.as_str(), entry)),
        _ => Err(not_found("decision", id)),
    }
}

/// Returns whether decisions are stored in per-type directories.
///
/// One configured decision type stores its records at the decision root; two or
/// more store them under each type's `directory`.
pub(crate) fn uses_type_directories(config: &Config) -> bool {
    config.decision_types.len() > 1
}

/// Returns the folder that holds the active and archive decisions of `entry`.
fn record_base(project_root: &Path, config: &Config, entry: &DecisionType) -> PathBuf {
    let root = project_root.join(&config.decision_directory);
    if uses_type_directories(config) {
        root.join(&entry.directory)
    } else {
        root
    }
}
