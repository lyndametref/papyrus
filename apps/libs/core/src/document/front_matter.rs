//! Reading a document record's general metadata from its front matter.

use serde_yaml::{Mapping, Value};

use crate::backlog::record::RecordError;

/// The general metadata that every Markdown record carries.
pub(super) struct General {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) status: Option<String>,
    pub(super) labels: Vec<String>,
    pub(super) references: Vec<String>,
    pub(super) created_date: Option<String>,
    pub(super) updated_date: Option<String>,
    pub(super) group: Option<String>,
}

impl General {
    /// Removes and returns the general metadata from `mapping`.
    pub(super) fn take(mapping: &mut Mapping) -> Result<Self, RecordError> {
        let id = take_string(mapping, "id")
            .ok_or_else(|| RecordError::Parse("front matter: missing id".to_owned()))?;
        let title = take_string(mapping, "title")
            .ok_or_else(|| RecordError::Parse("front matter: missing title".to_owned()))?;
        Ok(Self {
            id,
            title,
            status: take_string(mapping, "status"),
            labels: take_list(mapping, "labels"),
            references: take_list(mapping, "references"),
            created_date: take_string(mapping, "created_date"),
            updated_date: take_string(mapping, "updated_date"),
            group: take_string(mapping, "group"),
        })
    }
}

/// Parses a document record's front matter and returns its metadata, the
/// remaining mapping, and the body.
pub(super) fn parse(text: &str) -> Result<(General, Mapping, &str), RecordError> {
    let (mut mapping, body) = crate::backlog::record::parse_front_matter::<Mapping>(text)?;
    let general = General::take(&mut mapping)?;
    Ok((general, mapping, body))
}

fn take(mapping: &mut Mapping, key: &str) -> Option<Value> {
    mapping.remove(Value::String(key.to_owned()))
}

pub(super) fn take_string(mapping: &mut Mapping, key: &str) -> Option<String> {
    match take(mapping, key)? {
        Value::String(text) => Some(text),
        other => Some(display(&other)),
    }
}

pub(super) fn take_list(mapping: &mut Mapping, key: &str) -> Vec<String> {
    match take(mapping, key) {
        Some(Value::Sequence(items)) => items.iter().filter_map(as_string).collect(),
        Some(Value::String(text)) if !text.is_empty() => vec![text],
        _ => Vec::new(),
    }
}

fn as_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Null => None,
        other => Some(display(other)),
    }
}

/// Returns a scalar or collection as display text.
pub(super) fn display(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Sequence(items) => items.iter().map(display).collect::<Vec<_>>().join(", "),
        other => serde_yaml::to_string(other)
            .map_or_else(|_| String::new(), |text| text.trim().to_owned()),
    }
}
