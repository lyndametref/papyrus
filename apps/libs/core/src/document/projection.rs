//! Projecting a document's declared fields from its front matter and body.

use serde_yaml::{Mapping, Value};

use super::{FieldValue, Section};
use crate::config::display_name as humanize;
use crate::model::{Field, FieldKind};

const RESERVED: [&str; 8] = [
    "version",
    "kind",
    "form",
    "path",
    "metadata",
    "blocked_by",
    "implement",
    "ordinal",
];

/// Projects the declared fields in field-sequence order and the undeclared
/// front-matter keys that remain.
pub(super) fn project(
    fields: &[Field],
    mapping: &mut Mapping,
    body: &str,
    simple_content: bool,
) -> (Vec<Section>, Vec<(String, Value)>) {
    let mut sections = Vec::new();
    let headings: Vec<&str> = fields
        .iter()
        .filter_map(|field| field.heading.as_deref())
        .collect();
    for field in fields {
        let value = value_for(field, mapping, body, simple_content, &headings);
        if value.is_empty() && !field.required {
            continue;
        }
        sections.push(Section {
            key: field.key.clone(),
            heading: display_name(field),
            value,
        });
    }
    (sections, unknown_keys(mapping))
}

fn value_for(
    field: &Field,
    mapping: &mut Mapping,
    body: &str,
    simple_content: bool,
    headings: &[&str],
) -> FieldValue {
    if let Some(heading) = &field.heading {
        return body_value(field, section(body, heading, headings));
    }
    if simple_content && field.key == "content" {
        return text_value(body);
    }
    match mapping.remove(Value::String(field.key.clone())) {
        Some(value) => front_matter_value(value),
        None => FieldValue::Empty,
    }
}

fn body_value(field: &Field, section: Option<String>) -> FieldValue {
    let Some(text) = section else {
        return FieldValue::Empty;
    };
    if field.kind == FieldKind::List {
        list_value(&text)
    } else {
        text_value(&text)
    }
}

fn text_value(text: &str) -> FieldValue {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        FieldValue::Empty
    } else {
        FieldValue::Text(trimmed.to_owned())
    }
}

fn list_value(text: &str) -> FieldValue {
    let items: Vec<String> = text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            (!trimmed.is_empty()).then(|| strip_marker(trimmed).to_owned())
        })
        .collect();
    if items.is_empty() {
        FieldValue::Empty
    } else {
        FieldValue::List(items)
    }
}

fn strip_marker(line: &str) -> &str {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return rest;
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(text) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return text;
        }
    }
    line
}

fn front_matter_value(value: Value) -> FieldValue {
    match value {
        Value::Null => FieldValue::Empty,
        Value::String(text) => text_value(&text),
        Value::Sequence(items) => {
            let list: Vec<String> = items
                .iter()
                .filter_map(|item| match item {
                    Value::String(text) => Some(text.clone()),
                    Value::Null => None,
                    other => Some(super::front_matter::display(other)),
                })
                .collect();
            if list.is_empty() {
                FieldValue::Empty
            } else {
                FieldValue::List(list)
            }
        }
        other => text_value(&super::front_matter::display(&other)),
    }
}

fn display_name(field: &Field) -> String {
    field
        .name
        .clone()
        .or_else(|| field.heading.clone())
        .unwrap_or_else(|| humanize(&field.key))
}

fn unknown_keys(mapping: &Mapping) -> Vec<(String, Value)> {
    mapping
        .iter()
        .filter_map(|(key, value)| {
            let Value::String(key) = key else {
                return None;
            };
            if RESERVED.contains(&key.as_str()) {
                return None;
            }
            Some((key.clone(), value.clone()))
        })
        .collect()
}

/// Returns the markdown text under the level-two heading `heading`.
///
/// A level-two heading that names no declared field is part of the content, so
/// only a declared field heading ends the section.
fn section(body: &str, heading: &str, headings: &[&str]) -> Option<String> {
    let mut offset = 0;
    let mut content_start = None;
    for line in body.split_inclusive('\n') {
        let line_start = offset;
        offset += line.len();
        let text = line.trim_end_matches(['\r', '\n']);
        let Some(rest) = text.strip_prefix("## ") else {
            continue;
        };
        let name = rest.trim();
        if let Some(start) = content_start {
            if is_declared(name, headings) {
                return Some(body[start..line_start].trim().to_owned());
            }
        } else if name.eq_ignore_ascii_case(heading.trim()) {
            content_start = Some(offset);
        }
    }
    content_start.map(|start| body[start..].trim().to_owned())
}

fn is_declared(name: &str, headings: &[&str]) -> bool {
    headings
        .iter()
        .any(|heading| name.eq_ignore_ascii_case(heading.trim()))
}

#[cfg(test)]
mod tests {
    use serde_yaml::{Mapping, Value};

    use super::project;
    use crate::document::{FieldValue, Section};
    use crate::model::{Field, FieldKind};

    fn field(key: &str, heading: Option<&str>, kind: FieldKind, required: bool) -> Field {
        Field {
            key: key.to_owned(),
            heading: heading.map(str::to_owned),
            option: None,
            name: None,
            kind,
            required,
            verbs: None,
            help: None,
            values: None,
            unknown: Mapping::new(),
        }
    }

    fn mapping(entries: &[(&str, &str)]) -> Mapping {
        entries
            .iter()
            .map(|(key, value)| {
                (
                    Value::String((*key).to_owned()),
                    Value::String((*value).to_owned()),
                )
            })
            .collect()
    }

    fn headings(sections: &[Section]) -> Vec<&str> {
        sections
            .iter()
            .map(|section| section.heading.as_str())
            .collect()
    }

    #[test]
    fn should_project_body_sections_in_field_sequence_order() {
        let fields = [
            field("first", Some("First"), FieldKind::Multiline, false),
            field("second", Some("Second"), FieldKind::Multiline, false),
        ];
        let body = "## First\n\nalpha\n\n## Second\n\nbeta\n";
        let (sections, _) = project(&fields, &mut Mapping::new(), body, false);
        assert_eq!(headings(&sections), ["First", "Second"]);
        assert_eq!(sections[0].value, FieldValue::Text("alpha".to_owned()));
        assert_eq!(sections[1].value, FieldValue::Text("beta".to_owned()));
    }

    #[test]
    fn should_keep_a_required_empty_section_and_omit_an_empty_optional_one() {
        let fields = [
            field("summary", Some("Summary"), FieldKind::Multiline, true),
            field("notes", Some("Notes"), FieldKind::Multiline, false),
        ];
        let (sections, _) = project(&fields, &mut Mapping::new(), "", false);
        assert_eq!(headings(&sections), ["Summary"]);
        assert!(sections[0].value.is_empty());
    }

    #[test]
    fn should_read_a_metadata_only_field_from_the_front_matter() {
        let fields = [field("review_type", None, FieldKind::Text, false)];
        let mut front = mapping(&[("review_type", "licence")]);
        let (sections, unknown) = project(&fields, &mut front, "", false);
        assert_eq!(headings(&sections), ["Review Type"]);
        assert_eq!(sections[0].value, FieldValue::Text("licence".to_owned()));
        assert!(unknown.is_empty());
    }

    #[test]
    fn should_collect_undeclared_keys_that_remain() {
        let fields = [field(
            "summary",
            Some("Summary"),
            FieldKind::Multiline,
            false,
        )];
        let mut front = mapping(&[("owner", "platform")]);
        let (_, unknown) = project(&fields, &mut front, "", false);
        assert_eq!(unknown.len(), 1);
        assert_eq!(unknown[0].0, "owner");
    }

    #[test]
    fn should_keep_a_heading_that_names_no_declared_field_in_the_content() {
        let fields = [field(
            "content",
            Some("Content"),
            FieldKind::Multiline,
            false,
        )];
        let body = "## Content\n\n## Subheading\n\nbody text\n";
        let (sections, _) = project(&fields, &mut Mapping::new(), body, false);
        assert_eq!(
            sections[0].value,
            FieldValue::Text("## Subheading\n\nbody text".to_owned())
        );
    }

    #[test]
    fn should_treat_the_default_content_field_as_the_whole_body() {
        let fields = [field("content", None, FieldKind::Multiline, false)];
        let (sections, _) = project(&fields, &mut Mapping::new(), "# Title\n\ntext\n", true);
        assert_eq!(headings(&sections), ["Content"]);
        assert_eq!(
            sections[0].value,
            FieldValue::Text("# Title\n\ntext".to_owned())
        );
    }
}
