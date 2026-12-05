//! Primitive rules shared by every validation pass.

use std::collections::HashSet;

use crate::model::StatusPair;

const RESERVED_SLUGS: [&str; 11] = [
    "init",
    "config",
    "check",
    "task",
    "milestone",
    "release",
    "search",
    "browser",
    "import",
    "help",
    "version",
];

const RESERVED_FIELD_KEYS: [&str; 14] = [
    "id",
    "title",
    "status",
    "labels",
    "references",
    "created_date",
    "updated_date",
    "group",
    "version",
    "kind",
    "form",
    "path",
    "metadata",
    "ordinal",
];

pub(super) fn validate_status_pairs(
    pairs: &[StatusPair],
    location: &str,
    diagnostics: &mut Vec<String>,
) {
    let mut names = HashSet::new();
    let mut verbs = HashSet::new();
    for (index, pair) in pairs.iter().enumerate() {
        let pair_location = format!("{location}[{index}]");
        if !is_valid_status_name(&pair.name) {
            diagnostics.push(format!(
                "{pair_location}.name: invalid status name {}",
                pair.name
            ));
        } else if !names.insert(pair.name.as_str()) {
            diagnostics.push(format!(
                "{pair_location}.name: duplicate status name {}",
                pair.name
            ));
        }
        if !is_valid_status_verb(&pair.verb) {
            diagnostics.push(format!(
                "{pair_location}.verb: invalid status verb {}",
                pair.verb
            ));
        } else if !verbs.insert(pair.verb.as_str()) {
            diagnostics.push(format!(
                "{pair_location}.verb: duplicate status verb {}",
                pair.verb
            ));
        }
    }
}

pub(super) fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && !slug.starts_with('-')
        && slug
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        && !is_reserved_slug(slug)
}

pub(super) fn is_valid_prefix(value: &str) -> bool {
    !value.is_empty()
        && !value
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
        && !value.contains('/')
        && !value.contains('\\')
}

pub(super) fn is_valid_field_key(value: &str) -> bool {
    !is_all_digits(value)
        && !value.is_empty()
        && !value.starts_with('-')
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        && !RESERVED_FIELD_KEYS.contains(&value)
}

pub(super) fn is_all_digits(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|character| character.is_ascii_digit())
}

fn is_reserved_slug(value: &str) -> bool {
    RESERVED_SLUGS
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(value))
}

fn is_valid_status_name(value: &str) -> bool {
    !value.is_empty()
        && value == value.trim()
        && !value
            .chars()
            .any(|character| character.is_control() || matches!(character, '/' | '\\'))
        && !value.eq_ignore_ascii_case("active")
        && !value.eq_ignore_ascii_case("archived")
}

fn is_valid_status_verb(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        && !is_reserved_slug(value)
        && !value.eq_ignore_ascii_case("active")
        && !value.eq_ignore_ascii_case("archived")
}
