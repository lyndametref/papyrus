//! Collection of unknown-attribute warning locations.

use serde_yaml::Mapping;

use crate::model::{Config, DocumentType, Field, Role};

/// Returns one location per unknown configuration, entry, or field attribute.
pub(super) fn collect(config: &Config) -> Vec<String> {
    let mut locations = Vec::new();
    push_mapping(&config.unknown, "", &mut locations);
    for (slug, entry) in &config.document_types {
        collect_entry(slug, entry, &mut locations);
    }
    for (slug, entry) in &config.decision_types {
        push_mapping(
            &entry.unknown,
            &format!("decision_types.{slug}"),
            &mut locations,
        );
    }
    locations
}

fn collect_entry(slug: &str, entry: &DocumentType, locations: &mut Vec<String>) {
    let base = format!("document_types.{slug}");
    push_mapping(&entry.unknown, &base, locations);
    if let Some(fields) = &entry.fields {
        collect_fields(&format!("{base}.fields"), fields, locations);
    }
    if let Some(group) = &entry.group {
        collect_role(&format!("{base}.group"), group, locations);
    }
    if let Some(member) = &entry.member {
        collect_role(&format!("{base}.member"), member, locations);
    }
}

fn collect_role(base: &str, role: &Role, locations: &mut Vec<String>) {
    push_mapping(&role.unknown, base, locations);
    collect_fields(&format!("{base}.fields"), &role.fields, locations);
}

fn collect_fields(base: &str, fields: &[Field], locations: &mut Vec<String>) {
    for (index, field) in fields.iter().enumerate() {
        push_mapping(&field.unknown, &format!("{base}[{index}]"), locations);
    }
}

fn push_mapping(mapping: &Mapping, base: &str, locations: &mut Vec<String>) {
    for key in mapping.keys() {
        let Some(key) = key.as_str() else {
            continue;
        };
        locations.push(join(base, key));
    }
}

fn join(base: &str, key: &str) -> String {
    if base.is_empty() {
        key.to_owned()
    } else {
        format!("{base}.{key}")
    }
}
