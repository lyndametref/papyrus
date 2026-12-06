//! Model-level defaults applied to document-type entries after deserialization.

use std::fmt::Write as _;

use crate::model::{Config, DocumentType, Field, FieldKind, RecordModel};

/// Resolves every declared default on a parsed configuration.
pub(super) fn apply(config: &mut Config) {
    for (slug, entry) in &mut config.document_types {
        apply_entry(slug, entry);
    }
}

fn apply_entry(slug: &str, entry: &mut DocumentType) {
    if entry.record_name.is_none() {
        entry.record_name = Some(display_name(slug));
    }
    if entry.plural.is_none() {
        let name = entry.record_name.as_deref().unwrap_or_default();
        entry.plural = Some(plural(name));
    }
    if entry.summary.is_none() {
        entry.summary = Some(String::new());
    }
    if entry.model == RecordModel::Simple && entry.fields.is_none() {
        entry.fields = Some(vec![content_field()]);
    }
}

fn content_field() -> Field {
    Field {
        key: "content".to_owned(),
        heading: None,
        option: None,
        name: None,
        kind: FieldKind::Multiline,
        required: false,
        verbs: None,
        help: None,
        values: None,
        unknown: serde_yaml::Mapping::new(),
    }
}

/// Derives a display name from a slug or field key: `tech-spec` becomes `Tech Spec`.
pub(crate) fn display_name(value: &str) -> String {
    let mut name = String::new();
    for part in value.split(['-', '_']).filter(|part| !part.is_empty()) {
        if !name.is_empty() {
            name.push(' ');
        }
        let mut characters = part.chars();
        if let Some(first) = characters.next() {
            let _ = write!(
                name,
                "{}{}",
                first.to_ascii_uppercase(),
                characters.as_str().to_ascii_lowercase()
            );
        }
    }
    name
}

/// Pluralizes a display name.
///
/// Names ending in a sibilant (`s`, `x`, `z`, `ch`, `sh`) take `es`; every
/// other name takes `s`. A name that is already plural, such as a slug ending
/// in `reports`, should declare `plural` explicitly.
fn plural(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let sibilant = ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|ending| lower.ends_with(ending));
    if sibilant {
        format!("{name}es")
    } else {
        format!("{name}s")
    }
}

#[cfg(test)]
mod tests {
    use super::{display_name, plural};

    #[test]
    fn should_derive_a_display_name_from_a_slug() {
        assert_eq!(display_name("widget"), "Widget");
        assert_eq!(display_name("tech-spec"), "Tech Spec");
        assert_eq!(display_name("release_reports"), "Release Reports");
    }

    #[test]
    fn should_pluralize_a_display_name() {
        assert_eq!(plural("Widget"), "Widgets");
    }

    #[test]
    fn should_add_es_to_a_name_with_a_sibilant_ending() {
        assert_eq!(plural("Status"), "Statuses");
        assert_eq!(plural("Box"), "Boxes");
        assert_eq!(plural("Branch"), "Branches");
    }
}
