//! Field-sequence and field-default validation.

use std::collections::HashSet;

use crate::model::{DocumentType, Field, FieldKind, RecordModel, Verb};

use super::rules::{is_all_digits, is_valid_field_key};

pub(super) fn validate_sequence(location: &str, fields: &[Field], diagnostics: &mut Vec<String>) {
    let mut keys = HashSet::new();
    for (index, field) in fields.iter().enumerate() {
        let field_location = format!("{location}[{index}]");
        if is_all_digits(&field.key) {
            diagnostics.push(format!(
                "{location}[{}].key: field key must not be all digits",
                field.key
            ));
        } else if !is_valid_field_key(&field.key) {
            diagnostics.push(format!(
                "{field_location}.key: invalid or reserved field key {}",
                field.key
            ));
        } else if !keys.insert(field.key.as_str()) {
            diagnostics.push(format!(
                "{field_location}.key: duplicate field key {}",
                field.key
            ));
        }
        validate_field_shape(&field_location, field, diagnostics);
    }
}

pub(super) fn validate_defaults(
    location: &str,
    entry: &DocumentType,
    diagnostics: &mut Vec<String>,
) {
    if entry.field_defaults.is_empty() {
        return;
    }
    let declared = declared_field_keys(entry);
    for key in entry.field_defaults.keys() {
        if !declared.contains(key.as_str()) {
            diagnostics.push(format!(
                "{location}.field_defaults.{key}: names no declared field"
            ));
        }
    }
}

fn validate_field_shape(location: &str, field: &Field, diagnostics: &mut Vec<String>) {
    if let FieldKind::Other(value) = &field.kind {
        diagnostics.push(format!(
            "{location}.kind: {value} must be text, multiline, or list"
        ));
    }
    if field
        .heading
        .as_deref()
        .is_some_and(|heading| heading.chars().any(char::is_control))
    {
        diagnostics.push(format!(
            "{location}.heading: must not contain control characters"
        ));
    }
    if let Some(verbs) = &field.verbs {
        let mut seen = HashSet::new();
        for (index, verb) in verbs.iter().enumerate() {
            if let Verb::Other(value) = verb {
                diagnostics.push(format!(
                    "{location}.verbs[{index}]: {value} must be create or edit"
                ));
            }
            if !seen.insert(verb) {
                diagnostics.push(format!("{location}.verbs: duplicate verb"));
            }
        }
    }
    validate_values(location, field, diagnostics);
}

fn validate_values(location: &str, field: &Field, diagnostics: &mut Vec<String>) {
    let Some(values) = &field.values else {
        return;
    };
    match values {
        serde_yaml::Value::String(text) if text == "record-ids" => {
            if field.kind != FieldKind::List {
                diagnostics.push(format!(
                    "{location}.values: record-ids requires a list field"
                ));
            }
        }
        serde_yaml::Value::Sequence(items) if !items.is_empty() => {}
        _ => diagnostics.push(format!(
            "{location}.values: must be a non-empty list or record-ids"
        )),
    }
}

fn declared_field_keys(entry: &DocumentType) -> HashSet<&str> {
    let mut keys = HashSet::new();
    match &entry.fields {
        Some(fields) => keys.extend(fields.iter().map(|field| field.key.as_str())),
        None if entry.model == RecordModel::Simple => {
            keys.insert("content");
        }
        None => {}
    }
    if let Some(group) = &entry.group {
        keys.extend(group.fields.iter().map(|field| field.key.as_str()));
    }
    if let Some(member) = &entry.member {
        keys.extend(member.fields.iter().map(|field| field.key.as_str()));
    }
    keys
}
