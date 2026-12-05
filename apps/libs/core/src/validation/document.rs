//! Entry-level validation for document types.

use crate::model::{DocumentType, RecordModel, StatusPair};

use super::fields::{validate_defaults, validate_sequence};
use super::rules::{is_valid_prefix, validate_status_pairs};

pub(super) fn validate_entry(location: &str, entry: &DocumentType, diagnostics: &mut Vec<String>) {
    if !is_valid_prefix(&entry.prefix) {
        diagnostics.push(format!("{location}.prefix: must be a non-empty prefix"));
    }
    validate_model_shape(location, entry, diagnostics);
    validate_entry_fields(location, entry, diagnostics);
    validate_entry_statuses(location, entry, diagnostics);
    validate_defaults(location, entry, diagnostics);
}

fn validate_model_shape(location: &str, entry: &DocumentType, diagnostics: &mut Vec<String>) {
    match &entry.model {
        RecordModel::Simple => {
            if entry.group.is_some() || entry.member.is_some() {
                diagnostics.push(format!(
                    "{location}: a simple-record must not declare roles"
                ));
            }
        }
        RecordModel::Grouped => {
            if entry.fields.is_some() {
                diagnostics.push(format!(
                    "{location}: a grouped-record must not declare top-level fields"
                ));
            }
            if entry.group.is_none() || entry.member.is_none() {
                diagnostics.push(format!(
                    "{location}: a grouped-record requires group and member blocks"
                ));
            }
        }
        RecordModel::Formatted => validate_formatted_shape(location, entry, diagnostics),
        RecordModel::Other(value) => diagnostics.push(format!(
            "{location}.model: {value} must be simple-record, grouped-record, or formatted-record"
        )),
    }
}

fn validate_formatted_shape(location: &str, entry: &DocumentType, diagnostics: &mut Vec<String>) {
    if !matches!(&entry.fields, Some(fields) if fields.is_empty()) {
        diagnostics.push(format!(
            "{location}.fields: a formatted-record requires fields: []"
        ));
    }
    if entry.group.is_some() || entry.member.is_some() {
        diagnostics.push(format!(
            "{location}: a formatted-record must not declare roles"
        ));
    }
    if entry.statuses.is_some() || entry.default_status.is_some() {
        diagnostics.push(format!(
            "{location}: a formatted-record must not declare statuses or default_status"
        ));
    }
}

fn validate_entry_fields(location: &str, entry: &DocumentType, diagnostics: &mut Vec<String>) {
    if let Some(fields) = &entry.fields {
        validate_sequence(&format!("{location}.fields"), fields, diagnostics);
    }
    if let Some(group) = &entry.group {
        validate_sequence(
            &format!("{location}.group.fields"),
            &group.fields,
            diagnostics,
        );
    }
    if let Some(member) = &entry.member {
        validate_sequence(
            &format!("{location}.member.fields"),
            &member.fields,
            diagnostics,
        );
    }
}

fn validate_entry_statuses(location: &str, entry: &DocumentType, diagnostics: &mut Vec<String>) {
    if entry.model == RecordModel::Formatted {
        return;
    }
    let statuses = entry.statuses.as_deref().unwrap_or(&[]);
    if let Some(pairs) = &entry.statuses {
        validate_status_pairs(pairs, &format!("{location}.statuses"), diagnostics);
    }
    validate_default_status(
        location,
        entry.default_status.as_deref(),
        statuses,
        diagnostics,
    );
}

fn validate_default_status(
    location: &str,
    default: Option<&str>,
    statuses: &[StatusPair],
    diagnostics: &mut Vec<String>,
) {
    let Some(default) = default else {
        return;
    };
    if default == "archived" {
        diagnostics.push(format!(
            "{location}.default_status: archived is not a status"
        ));
    } else if default != "active" && !statuses.iter().any(|pair| pair.name == default) {
        diagnostics.push(format!(
            "{location}.default_status: {default} is not a declared status"
        ));
    }
}
