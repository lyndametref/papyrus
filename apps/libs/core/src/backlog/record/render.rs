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
    push_section(lines, "Description", description);
}

/// Appends a heading and each line of its body.
pub(crate) fn push_section(lines: &mut Vec<String>, label: &str, body: Option<&str>) {
    lines.push(format!("{label}:"));
    if let Some(body) = body {
        lines.extend(body.lines().map(str::to_owned));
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

/// The identifier, title, and labels that a list row shows.
pub(crate) struct ListRow<'a> {
    pub(crate) id: &'a str,
    pub(crate) title: &'a str,
    /// Labels when the record model carries them; `None` when it does not.
    pub(crate) labels: Option<&'a [String]>,
}

/// Renders list rows as plain text or JSON values.
pub(crate) fn render_list(
    rows: &[ListRow<'_>],
    format: OutputFormat,
) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(rows
            .iter()
            .map(plain_text_row)
            .collect::<Vec<_>>()
            .join("\n")),
        OutputFormat::Json => encode_json(serde_json::Value::Array(
            rows.iter().map(json_row).collect(),
        )),
    }
}

fn plain_text_row(row: &ListRow<'_>) -> String {
    let line = format!("{}: {}", row.id, row.title);
    match row.labels {
        Some(labels) if !labels.is_empty() => format!("{line} [{}]", labels.join(", ")),
        _ => line,
    }
}

fn json_row(row: &ListRow<'_>) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    object.insert(
        "id".to_owned(),
        serde_json::Value::String(row.id.to_owned()),
    );
    object.insert(
        "title".to_owned(),
        serde_json::Value::String(row.title.to_owned()),
    );
    if let Some(labels) = row.labels {
        object.insert(
            "labels".to_owned(),
            serde_json::Value::Array(
                labels
                    .iter()
                    .cloned()
                    .map(serde_json::Value::String)
                    .collect(),
            ),
        );
    }
    serde_json::Value::Object(object)
}

/// Encodes a rendered view as a JSON string.
pub(crate) fn encode_json(value: serde_json::Value) -> Result<String, RecordError> {
    serde_json::to_string(&value).map_err(|error| RecordError::Serialization(error.to_string()))
}
