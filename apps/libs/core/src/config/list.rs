//! Effective configuration leaves and their selector paths.

use serde_json::{Value, json};
use serde_yaml::{Mapping, Value as YamlValue};

use crate::model::{Config, DecisionType, DocumentType, Field, Role, StatusPair};

pub(super) const DOCUMENT_KEYS: &[&str] = &[
    "model",
    "prefix",
    "directory",
    "record_name",
    "plural",
    "summary",
    "statuses",
    "default_status",
    "slots",
    "fields",
    "group",
    "member",
    "field_defaults",
];
pub(super) const DECISION_KEYS: &[&str] = &["prefix", "directory"];
pub(super) const FIELD_KEYS: &[&str] = &[
    "key", "heading", "option", "name", "kind", "required", "verbs", "help", "values",
];

/// One step from the configuration document root to a leaf value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PathStep {
    /// A mapping key.
    Key(String),
    /// A zero-based sequence index.
    Index(usize),
}

/// A source-document path to one leaf value.
#[derive(Clone, Default)]
pub(super) struct SourcePath(Vec<PathStep>);

impl SourcePath {
    /// Returns this path extended with one mapping key.
    fn key(&self, key: impl Into<String>) -> Self {
        let mut path = self.clone();
        path.0.push(PathStep::Key(key.into()));
        path
    }

    /// Returns this path extended with one sequence index.
    fn index(&self, index: usize) -> Self {
        let mut path = self.clone();
        path.0.push(PathStep::Index(index));
        path
    }

    /// Returns the path steps from the document root.
    pub(super) fn steps(&self) -> &[PathStep] {
        &self.0
    }
}

/// A field sequence element addressed by both its key and its zero-based index.
#[derive(Clone)]
pub(super) struct FieldElement {
    /// The keyed element path, without a property suffix.
    pub(super) keyed: String,
    /// The zero-based indexed element path, without a property suffix.
    pub(super) indexed: String,
}

/// One effective configuration leaf.
pub(super) struct Leaf {
    /// The dotted selector path of the leaf.
    pub(super) selector: String,
    /// A second addressable spelling of the same leaf, for indexed field access.
    pub(super) alias: Option<String>,
    /// The field element this leaf belongs to, for a field leaf.
    pub(super) element: Option<FieldElement>,
    /// The effective value of the leaf.
    pub(super) value: Value,
    /// The source-document path of the leaf value.
    source: SourcePath,
}

impl Leaf {
    pub(super) fn line(&self) -> String {
        format!("{}: {}", self.selector, display(&self.value))
    }

    /// Returns the source-document path of the leaf value.
    pub(super) fn source(&self) -> &[PathStep] {
        self.source.steps()
    }
}

/// Returns every effective leaf in listing order.
pub(super) fn leaves(config: &Config, source: &YamlValue) -> Vec<Leaf> {
    let mut leaves = Vec::new();
    globals(&mut leaves, config);
    statuses(
        &mut leaves,
        &SourcePath::default().key("statuses"),
        "statuses",
        &config.statuses,
    );
    for (slug, entry) in &config.document_types {
        let entry_source = entry_source(source, "document_types", slug);
        document_type(&mut leaves, slug, entry, entry_source);
    }
    for (slug, entry) in &config.decision_types {
        let entry_source = entry_source(source, "decision_types", slug);
        decision_type(&mut leaves, slug, entry, entry_source);
    }
    leaves
}

fn entry_source<'a>(source: &'a YamlValue, family: &str, slug: &str) -> Option<&'a Mapping> {
    let root = source.as_mapping()?;
    let entries = child(root, family)?.as_mapping()?;
    child(entries, slug)?.as_mapping()
}

fn child<'a>(mapping: &'a Mapping, key: &str) -> Option<&'a YamlValue> {
    mapping
        .iter()
        .find_map(|(name, value)| (name.as_str() == Some(key)).then_some(value))
}

fn ordered_keys(mapping: Option<&Mapping>, canonical: &[&str]) -> Vec<String> {
    let mut ordered = Vec::with_capacity(canonical.len());
    if let Some(mapping) = mapping {
        for key in mapping.keys().filter_map(YamlValue::as_str) {
            if canonical.contains(&key) {
                ordered.push(key.to_owned());
            }
        }
    }
    for key in canonical {
        if !ordered.iter().any(|declared| declared == key) {
            ordered.push((*key).to_owned());
        }
    }
    ordered
}

fn globals(leaves: &mut Vec<Leaf>, config: &Config) {
    let values = [
        ("project_name", text(&config.project_name)),
        ("task_prefix", text(&config.task_prefix)),
        ("milestone_prefix", text(&config.milestone_prefix)),
        ("release_prefix", text(&config.release_prefix)),
        ("id_padding", json!(u64::from(config.id_padding))),
        ("backlog_directory", text(&config.backlog_directory)),
        ("decision_directory", text(&config.decision_directory)),
        ("doc_directory", text(&config.doc_directory)),
        ("default_status", text(&config.default_status)),
    ];
    let path = SourcePath::default();
    for (key, value) in values {
        push(leaves, key, value, path.key(key));
    }
}

fn statuses(leaves: &mut Vec<Leaf>, path: &SourcePath, base: &str, pairs: &[StatusPair]) {
    for (index, pair) in pairs.iter().enumerate() {
        push(
            leaves,
            format!("{base}[{index}].name"),
            text(&pair.name),
            path.index(index).key("name"),
        );
        push(
            leaves,
            format!("{base}[{index}].verb"),
            text(&pair.verb),
            path.index(index).key("verb"),
        );
    }
}

fn document_type(
    leaves: &mut Vec<Leaf>,
    slug: &str,
    entry: &DocumentType,
    source: Option<&Mapping>,
) {
    let base = format!("document_types.{slug}");
    let base_path = SourcePath::default().key("document_types").key(slug);
    for key in ordered_keys(source, DOCUMENT_KEYS) {
        let key = key.as_str();
        let path = base_path.key(key);
        if !document_scalar(leaves, &base, &path, key, entry) {
            document_block(leaves, &base, &path, key, entry, source);
        }
    }
}

fn document_scalar(
    leaves: &mut Vec<Leaf>,
    base: &str,
    path: &SourcePath,
    key: &str,
    entry: &DocumentType,
) -> bool {
    match key {
        "model" => push_scalar(leaves, base, path, key, &entry.model.to_string()),
        "prefix" => push_scalar(leaves, base, path, key, &entry.prefix),
        "directory" => push_scalar(leaves, base, path, key, &entry.directory),
        "record_name" => optional(leaves, base, key, entry.record_name.as_deref(), path),
        "plural" => optional(leaves, base, key, entry.plural.as_deref(), path),
        "summary" => optional(leaves, base, key, entry.summary.as_deref(), path),
        "default_status" => optional(leaves, base, key, entry.default_status.as_deref(), path),
        _ => return false,
    }
    true
}

fn document_block(
    leaves: &mut Vec<Leaf>,
    base: &str,
    path: &SourcePath,
    key: &str,
    entry: &DocumentType,
    source: Option<&Mapping>,
) {
    match key {
        "statuses" => document_statuses(leaves, path, &format!("{base}.statuses"), entry),
        "slots" => slots(leaves, path, &format!("{base}.slots"), &entry.slots),
        "fields" => document_fields(leaves, path, &format!("{base}.fields"), entry, source),
        "group" => role(
            leaves,
            path,
            &format!("{base}.group"),
            "group",
            entry.group.as_ref(),
            source,
        ),
        "member" => role(
            leaves,
            path,
            &format!("{base}.member"),
            "member",
            entry.member.as_ref(),
            source,
        ),
        "field_defaults" => {
            field_defaults(leaves, path, &format!("{base}.field_defaults"), entry);
        }
        _ => {}
    }
}

fn document_statuses(leaves: &mut Vec<Leaf>, path: &SourcePath, base: &str, entry: &DocumentType) {
    if let Some(pairs) = &entry.statuses {
        statuses(leaves, path, base, pairs);
    }
}

fn document_fields(
    leaves: &mut Vec<Leaf>,
    path: &SourcePath,
    base: &str,
    entry: &DocumentType,
    source: Option<&Mapping>,
) {
    if let Some(fields) = &entry.fields {
        let fields_source = source.and_then(|mapping| child(mapping, "fields"));
        fields_at(leaves, path, base, fields, fields_source);
    }
}

fn slots(leaves: &mut Vec<Leaf>, path: &SourcePath, base: &str, slots: &[String]) {
    for (index, slot) in slots.iter().enumerate() {
        push(
            leaves,
            format!("{base}[{index}]"),
            text(slot),
            path.index(index),
        );
    }
}

fn field_defaults(leaves: &mut Vec<Leaf>, path: &SourcePath, base: &str, entry: &DocumentType) {
    for (key, value) in &entry.field_defaults {
        push(
            leaves,
            format!("{base}.{key}"),
            text(&render_yaml(value)),
            path.key(key),
        );
    }
}

fn role(
    leaves: &mut Vec<Leaf>,
    path: &SourcePath,
    base: &str,
    name: &str,
    role: Option<&Role>,
    source: Option<&Mapping>,
) {
    let Some(role) = role else {
        return;
    };
    let role_source = source
        .and_then(|mapping| child(mapping, name))
        .and_then(YamlValue::as_mapping);
    let fields_source = role_source.and_then(|mapping| child(mapping, "fields"));
    fields_at(
        leaves,
        &path.key("fields"),
        &format!("{base}.fields"),
        &role.fields,
        fields_source,
    );
}

/// The keyed and zero-based indexed spellings of one field sequence element.
struct FieldItem {
    element: FieldElement,
}

impl FieldItem {
    fn push(&self, leaves: &mut Vec<Leaf>, suffix: &str, value: Value, path: SourcePath) {
        leaves.push(Leaf {
            selector: format!("{}{suffix}", self.element.keyed),
            alias: Some(format!("{}{suffix}", self.element.indexed)),
            element: Some(self.element.clone()),
            value,
            source: path,
        });
    }
}

fn fields_at(
    leaves: &mut Vec<Leaf>,
    path: &SourcePath,
    base: &str,
    fields: &[Field],
    source: Option<&YamlValue>,
) {
    for (index, field) in fields.iter().enumerate() {
        let item = FieldItem {
            element: FieldElement {
                keyed: format!("{base}[{}]", field.key),
                indexed: format!("{base}[{index}]"),
            },
        };
        let field_path = path.index(index);
        let field_source = field_source_at(source, index);
        for key in ordered_keys(field_source, FIELD_KEYS) {
            let key = key.as_str();
            if !field_scalar(leaves, &item, &field_path, key, field) {
                field_list(leaves, &item, &field_path, key, field);
            }
        }
    }
}

fn field_source_at(source: Option<&YamlValue>, index: usize) -> Option<&Mapping> {
    source
        .and_then(YamlValue::as_sequence)
        .and_then(|items| items.get(index))
        .and_then(YamlValue::as_mapping)
}

fn field_scalar(
    leaves: &mut Vec<Leaf>,
    item: &FieldItem,
    path: &SourcePath,
    key: &str,
    field: &Field,
) -> bool {
    match key {
        "key" => item.push(leaves, ".key", text(&field.key), path.key("key")),
        "heading" => optional_field(leaves, item, path, "heading", field.heading.as_deref()),
        "option" => optional_field(leaves, item, path, "option", field.option.as_deref()),
        "name" => optional_field(leaves, item, path, "name", field.name.as_deref()),
        "kind" => item.push(
            leaves,
            ".kind",
            text(&field.kind.to_string()),
            path.key("kind"),
        ),
        "required" => item.push(
            leaves,
            ".required",
            json!(field.required),
            path.key("required"),
        ),
        "help" => optional_field(leaves, item, path, "help", field.help.as_deref()),
        _ => return false,
    }
    true
}

fn optional_field(
    leaves: &mut Vec<Leaf>,
    item: &FieldItem,
    path: &SourcePath,
    key: &str,
    value: Option<&str>,
) {
    if let Some(value) = value {
        item.push(leaves, &format!(".{key}"), text(value), path.key(key));
    }
}

fn field_list(
    leaves: &mut Vec<Leaf>,
    item: &FieldItem,
    path: &SourcePath,
    key: &str,
    field: &Field,
) {
    match key {
        "verbs" => verbs(leaves, item, path, field),
        "values" => values(leaves, item, path, field),
        _ => {}
    }
}

fn verbs(leaves: &mut Vec<Leaf>, item: &FieldItem, path: &SourcePath, field: &Field) {
    if let Some(verbs) = &field.verbs {
        for (index, verb) in verbs.iter().enumerate() {
            item.push(
                leaves,
                &format!(".verbs[{index}]"),
                text(&verb.to_string()),
                path.key("verbs").index(index),
            );
        }
    }
}

fn values(leaves: &mut Vec<Leaf>, item: &FieldItem, path: &SourcePath, field: &Field) {
    if let Some(values) = &field.values {
        item.push(
            leaves,
            ".values",
            text(&render_yaml(values)),
            path.key("values"),
        );
    }
}

fn decision_type(
    leaves: &mut Vec<Leaf>,
    slug: &str,
    entry: &DecisionType,
    source: Option<&Mapping>,
) {
    let base = format!("decision_types.{slug}");
    let base_path = SourcePath::default().key("decision_types").key(slug);
    for key in ordered_keys(source, DECISION_KEYS) {
        let path = base_path.key(key.as_str());
        match key.as_str() {
            "prefix" => push(leaves, format!("{base}.prefix"), text(&entry.prefix), path),
            "directory" => push(
                leaves,
                format!("{base}.directory"),
                text(&entry.directory),
                path,
            ),
            _ => {}
        }
    }
}

fn optional(leaves: &mut Vec<Leaf>, base: &str, key: &str, value: Option<&str>, path: &SourcePath) {
    if let Some(value) = value {
        push_scalar(leaves, base, path, key, value);
    }
}

fn push_scalar(leaves: &mut Vec<Leaf>, base: &str, path: &SourcePath, key: &str, value: &str) {
    push(leaves, format!("{base}.{key}"), text(value), path.clone());
}

fn push(leaves: &mut Vec<Leaf>, selector: impl Into<String>, value: Value, source: SourcePath) {
    leaves.push(Leaf {
        selector: selector.into(),
        alias: None,
        element: None,
        value,
        source,
    });
}

fn text(value: &str) -> Value {
    Value::String(value.to_owned())
}

pub(super) fn display(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn render_yaml(value: &serde_yaml::Value) -> String {
    match value {
        serde_yaml::Value::Null => String::new(),
        serde_yaml::Value::Bool(value) => value.to_string(),
        serde_yaml::Value::Number(value) => value.to_string(),
        serde_yaml::Value::String(value) => value.clone(),
        serde_yaml::Value::Sequence(items) => {
            let rendered: Vec<_> = items.iter().map(render_yaml).collect();
            format!("[{}]", rendered.join(", "))
        }
        serde_yaml::Value::Mapping(mapping) => {
            let rendered: Vec<_> = mapping
                .iter()
                .map(|(key, value)| format!("{}: {}", render_yaml(key), render_yaml(value)))
                .collect();
            format!("{{{}}}", rendered.join(", "))
        }
        serde_yaml::Value::Tagged(tagged) => render_yaml(&tagged.value),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Leaf, SourcePath, display};

    #[test]
    fn should_display_a_scalar_leaf_value() {
        let leaf = Leaf {
            selector: "project_name".to_owned(),
            alias: None,
            element: None,
            value: json!("demo"),
            source: SourcePath::default(),
        };
        assert_eq!(leaf.line(), "project_name: demo");
    }

    #[test]
    fn should_display_an_empty_string_leaf_value() {
        assert_eq!(display(&json!("")), "");
    }
}
