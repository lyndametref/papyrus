//! Plain-text and JSON rendering of one document record.

use serde_json::{Map, Value};

use super::{DocumentRecord, FieldValue, FormattedRecord, markdown};
use crate::backlog::record::{OutputFormat, RecordError, encode_json, push_labeled};

/// Top-level JSON keys owned by the generated projection.
const RESERVED_JSON_KEYS: [&str; 10] = [
    "id",
    "title",
    "status",
    "labels",
    "references",
    "created_date",
    "updated_date",
    "group",
    "members",
    "unknown",
];

pub(super) fn render(
    record: &DocumentRecord,
    format: OutputFormat,
    style: bool,
) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(plain_text(record, style)),
        OutputFormat::Json => json(record),
    }
}

pub(super) fn render_formatted(
    record: &FormattedRecord,
    format: OutputFormat,
) -> Result<String, RecordError> {
    match format {
        OutputFormat::PlainText => Ok(formatted_plain(record)),
        OutputFormat::Json => formatted_json(record),
    }
}

fn formatted_plain(record: &FormattedRecord) -> String {
    let mut lines = vec![format!("{}: {}", record.id, record.title)];
    push_labeled(&mut lines, "Status", &record.status);
    push_labeled(&mut lines, "References", &record.references.join(", "));
    lines.join("\n")
}

fn formatted_json(record: &FormattedRecord) -> Result<String, RecordError> {
    let mut object = Map::new();
    object.insert("id".to_owned(), Value::String(record.id.clone()));
    object.insert("title".to_owned(), Value::String(record.title.clone()));
    object.insert("status".to_owned(), Value::String(record.status.clone()));
    object.insert("references".to_owned(), strings(&record.references));
    encode_json(Value::Object(object))
}

fn plain_text(record: &DocumentRecord, style: bool) -> String {
    let mut lines = metadata(record);
    push_sections(&mut lines, record, style);
    push_unknown(&mut lines, record);
    push_members(&mut lines, record);
    lines.join("\n")
}

fn metadata(record: &DocumentRecord) -> Vec<String> {
    let mut lines = vec![format!("{}: {}", record.id, record.title)];
    push_labeled(
        &mut lines,
        "Status",
        record.status.as_deref().unwrap_or_default(),
    );
    push_labeled(&mut lines, "Labels", &record.labels.join(", "));
    push_labeled(&mut lines, "References", &record.references.join(", "));
    push_labeled(
        &mut lines,
        "Created",
        record.created_date.as_deref().unwrap_or_default(),
    );
    push_labeled(
        &mut lines,
        "Updated",
        record.updated_date.as_deref().unwrap_or_default(),
    );
    if let Some(group) = &record.group {
        push_labeled(&mut lines, "Group", group);
    }
    lines
}

fn push_sections(lines: &mut Vec<String>, record: &DocumentRecord, style: bool) {
    for section in &record.sections {
        lines.push(String::new());
        lines.push(format!("{}:", section.heading));
        match &section.value {
            FieldValue::Empty => {}
            FieldValue::Text(text) => {
                lines.extend(markdown::render(text, style).lines().map(str::to_owned));
            }
            FieldValue::List(items) => lines.extend(
                items
                    .iter()
                    .map(|item| markdown::render_inline(item, style)),
            ),
        }
    }
}

fn push_unknown(lines: &mut Vec<String>, record: &DocumentRecord) {
    if record.unknown.is_empty() {
        return;
    }
    lines.push(String::new());
    for (key, value) in &record.unknown {
        push_labeled(lines, key, &super::front_matter::display(value));
    }
}

fn push_members(lines: &mut Vec<String>, record: &DocumentRecord) {
    let Some(members) = &record.members else {
        return;
    };
    lines.push(String::new());
    lines.push("Members:".to_owned());
    lines.extend(
        members
            .iter()
            .map(|member| format!("{}: {}", member.id, member.title)),
    );
}

fn json(record: &DocumentRecord) -> Result<String, RecordError> {
    let mut object = Map::new();
    object.insert("id".to_owned(), Value::String(record.id.clone()));
    object.insert("title".to_owned(), Value::String(record.title.clone()));
    object.insert("status".to_owned(), optional(&record.status));
    object.insert("labels".to_owned(), strings(&record.labels));
    object.insert("references".to_owned(), strings(&record.references));
    object.insert("created_date".to_owned(), optional(&record.created_date));
    object.insert("updated_date".to_owned(), optional(&record.updated_date));
    if let Some(group) = &record.group {
        object.insert("group".to_owned(), Value::String(group.clone()));
    }
    for section in &record.sections {
        if RESERVED_JSON_KEYS.contains(&section.key.as_str()) {
            continue;
        }
        object.insert(section.key.clone(), value(&section.value));
    }
    if let Some(members) = &record.members {
        let members: Vec<Value> = members
            .iter()
            .map(|member| serde_json::json!({ "id": member.id, "title": member.title }))
            .collect();
        object.insert("members".to_owned(), Value::Array(members));
    }
    if !record.unknown.is_empty() {
        let mut unknown = Map::new();
        for (key, value) in &record.unknown {
            let encoded = serde_json::to_value(value)
                .map_err(|error| RecordError::Serialization(error.to_string()))?;
            unknown.insert(key.clone(), encoded);
        }
        object.insert("unknown".to_owned(), Value::Object(unknown));
    }
    encode_json(Value::Object(object))
}

fn value(field: &FieldValue) -> Value {
    match field {
        FieldValue::Empty => Value::Null,
        FieldValue::Text(text) => Value::String(text.clone()),
        FieldValue::List(items) => strings(items),
    }
}

fn optional(value: &Option<String>) -> Value {
    value.clone().map_or(Value::Null, Value::String)
}

fn strings(values: &[String]) -> Value {
    Value::Array(values.iter().cloned().map(Value::String).collect())
}

#[cfg(test)]
mod tests {
    use serde_yaml::Value as YamlValue;

    use super::json;
    use crate::document::{DocumentRecord, FieldValue, Member, Section};

    fn record(
        key: &str,
        members: Option<Vec<Member>>,
        unknown: Vec<(String, YamlValue)>,
    ) -> DocumentRecord {
        DocumentRecord {
            id: "DOC-001".to_owned(),
            title: "A document".to_owned(),
            status: None,
            labels: Vec::new(),
            references: Vec::new(),
            created_date: None,
            updated_date: None,
            group: None,
            sections: vec![Section {
                key: key.to_owned(),
                heading: "Heading".to_owned(),
                value: FieldValue::Text("field value".to_owned()),
            }],
            unknown,
            members,
        }
    }

    fn encoded(record: &DocumentRecord) -> serde_json::Value {
        serde_json::from_str(&json(record).expect("json encodes")).expect("json parses")
    }

    #[test]
    fn should_keep_the_generated_members_key_over_a_declared_field() {
        let value = encoded(&record(
            "members",
            Some(vec![Member {
                id: "DOC-001.1".to_owned(),
                title: "Member".to_owned(),
            }]),
            Vec::new(),
        ));
        assert_eq!(
            value["members"],
            serde_json::json!([{ "id": "DOC-001.1", "title": "Member" }])
        );
    }

    #[test]
    fn should_keep_the_generated_unknown_key_over_a_declared_field() {
        let value = encoded(&record(
            "unknown",
            None,
            vec![("owner".to_owned(), YamlValue::String("platform".to_owned()))],
        ));
        assert_eq!(value["unknown"], serde_json::json!({ "owner": "platform" }));
    }

    #[test]
    fn should_not_project_a_reserved_key_from_a_declared_field() {
        let value = encoded(&record("members", None, Vec::new()));
        assert!(value.get("members").is_none());
        assert_eq!(value["id"], "DOC-001");
    }
}
