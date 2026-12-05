//! Shared view modes, encodings, and plain-text render helpers.

use super::{Criterion, RecordError};

/// The part of a record that a view prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// Every documented record field.
    Full,
    /// Only the identifier, title, and numbered acceptance criteria.
    AcceptanceCriteria,
}

/// How a rendered view is encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable console text.
    PlainText,
    /// Machine-readable JSON values.
    Json,
}

/// Appends a `Label: value` line.
pub(crate) fn push_labeled(lines: &mut Vec<String>, label: &str, value: &str) {
    lines.push(format!("{label}: {value}"));
}

/// Appends the description heading and its lines.
pub(crate) fn push_description(lines: &mut Vec<String>, description: Option<&str>) {
    lines.push("Description:".to_owned());
    if let Some(description) = description {
        lines.extend(description.lines().map(str::to_owned));
    }
}

/// Appends the acceptance-criteria heading and numbered criteria.
pub(crate) fn push_criteria(lines: &mut Vec<String>, criteria: &[Criterion]) {
    lines.push("Acceptance criteria:".to_owned());
    push_numbered_criteria(lines, criteria);
}

/// Appends one numbered criterion per line.
pub(crate) fn push_numbered_criteria(lines: &mut Vec<String>, criteria: &[Criterion]) {
    lines.extend(
        criteria
            .iter()
            .map(|criterion| format!("{}. {}", criterion.number, criterion.text)),
    );
}

/// Appends the created and updated dates.
pub(crate) fn push_dates(lines: &mut Vec<String>, created: Option<&str>, updated: Option<&str>) {
    push_labeled(lines, "Created", created.unwrap_or_default());
    push_labeled(lines, "Updated", updated.unwrap_or_default());
}

/// Returns the criterion texts for a JSON array.
pub(crate) fn criterion_texts(criteria: &[Criterion]) -> Vec<&str> {
    criteria
        .iter()
        .map(|criterion| criterion.text.as_str())
        .collect()
}

/// Encodes a rendered view as a JSON string.
pub(crate) fn encode_json(value: serde_json::Value) -> Result<String, RecordError> {
    serde_json::to_string(&value).map_err(|error| RecordError::Serialization(error.to_string()))
}
