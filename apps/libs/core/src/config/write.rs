//! Validated, atomic writes of one scalar leaf or the slot list.

use std::path::Path;

use serde_yaml::{Mapping, Value as YamlValue};

use crate::model::Config;

use super::list::PathStep;
use super::{
    ConfigError, ConfigOutcome, LoadedConfig, effective_from, relocate, selector,
    validate_effective,
};

/// The validated result of applying one change, before it is written.
struct Change {
    source: YamlValue,
    effective: Config,
    value: serde_json::Value,
    flow: Option<Vec<PathStep>>,
}

/// Sets one scalar leaf or the slot list on a tolerantly loaded configuration.
pub(super) fn set(
    loaded: &mut LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
    value: &str,
) -> Result<ConfigOutcome, ConfigError> {
    let change = plan_change(loaded, project_root, path, selector, value)?;
    let moved = relocate_folder(loaded, project_root, selector, &change.effective)?;
    write_source(path, &change.source, change.flow.as_deref())?;
    loaded.source = change.source;
    loaded.effective = change.effective;
    Ok(ConfigOutcome {
        selector: selector.to_owned(),
        value: change.value,
        note: moved
            .filter(|report| report.non_atomic)
            .map(|_| format!("{selector}: the folder move was not atomic")),
    })
}

/// Moves the whole folder when `selector` addresses a changed folder key.
fn relocate_folder(
    loaded: &LoadedConfig,
    project_root: &Path,
    selector: &str,
    effective: &Config,
) -> Result<Option<relocate::MoveReport>, ConfigError> {
    let Some(key) = relocate::FolderKey::parse(selector) else {
        return Ok(None);
    };
    let Some((source, destination)) = key.pair(loaded.effective(), effective, project_root) else {
        return Ok(None);
    };
    relocate::relocate(project_root, selector, &source, &destination).map(Some)
}

/// Resolves, assigns, and validates one change without writing it.
fn plan_change(
    loaded: &LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
    value: &str,
) -> Result<Change, ConfigError> {
    if let Some(slug) = slots_slug(selector) {
        return plan_slots(loaded, project_root, path, selector, slug, value);
    }
    let leaves = super::list::leaves(&loaded.effective, &loaded.source);
    let leaf = selector::select(&leaves, selector)?;
    let source = assigned_source(&loaded.source, leaf.source(), selector, value)?;
    let effective = validated_effective(&source, path, project_root, selector)?;
    let value = selector::resolve(&effective, &source, selector)?;
    Ok(Change {
        source,
        effective,
        value,
        flow: None,
    })
}

/// Returns the document-type slug when `selector` addresses a whole slot list.
fn slots_slug(selector: &str) -> Option<&str> {
    let mut parts = selector.split('.');
    let family = parts.next()?;
    let slug = parts.next()?;
    let key = parts.next()?;
    (family == "document_types" && key == "slots" && parts.next().is_none()).then_some(slug)
}

/// Assigns a comma-separated value as the slot list of one document type.
fn plan_slots(
    loaded: &LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
    slug: &str,
    value: &str,
) -> Result<Change, ConfigError> {
    let items = split_list(selector, value)?;
    let steps = [
        PathStep::Key("document_types".to_owned()),
        PathStep::Key(slug.to_owned()),
        PathStep::Key("slots".to_owned()),
    ];
    let mut source = loaded.source.clone();
    if !assign(&mut source, &steps, YamlValue::Sequence(items)) {
        return Err(invalid(selector, "does not resolve to a writable key"));
    }
    let effective = validated_effective(&source, path, project_root, selector)?;
    let slots = effective
        .document_types
        .get(slug)
        .ok_or_else(|| selector::unresolved(selector))?;
    let value = serde_json::to_value(&slots.slots)
        .map_err(|error| ConfigError::Serialization(error.to_string()))?;
    Ok(Change {
        source,
        effective,
        value,
        flow: Some(steps.to_vec()),
    })
}

/// Splits a comma-separated list value, where a comma is always a separator.
fn split_list(selector: &str, value: &str) -> Result<Vec<YamlValue>, ConfigError> {
    if value.is_empty() {
        return Err(invalid(selector, "value must not be empty"));
    }
    reject_control(selector, value)?;
    Ok(value
        .split(',')
        .map(|item| YamlValue::String(item.to_owned()))
        .collect())
}

/// Assigns the parsed scalar to a clone of the source document.
fn assigned_source(
    source: &YamlValue,
    steps: &[PathStep],
    selector: &str,
    value: &str,
) -> Result<YamlValue, ConfigError> {
    let scalar = parse_scalar(selector, value)?;
    let mut assigned = source.clone();
    if !assign(&mut assigned, steps, scalar) {
        return Err(invalid(selector, "does not resolve to a writable leaf"));
    }
    Ok(assigned)
}

/// Resolves and validates the effective configuration of an assigned source.
pub(super) fn validated_effective(
    source: &YamlValue,
    path: &Path,
    project_root: &Path,
    selector: &str,
) -> Result<Config, ConfigError> {
    let effective = effective_from(source, path).map_err(|error| fit_error(selector, error))?;
    let diagnostics = validate_effective(&effective, project_root)?;
    if !diagnostics.is_empty() {
        return Err(ConfigError::Validation(diagnostics));
    }
    Ok(effective)
}

/// Serializes the source document and writes it atomically.
///
/// A `flow` path names one sequence that is rendered as a YAML flow sequence;
/// every other sequence keeps the document serializer's block style.
pub(super) fn write_source(
    path: &Path,
    source: &YamlValue,
    flow: Option<&[PathStep]>,
) -> Result<(), ConfigError> {
    let yaml = match flow {
        Some(steps) => serialize_with_flow(source, steps)?,
        None => serde_yaml::to_string(source)
            .map_err(|error| ConfigError::Serialization(error.to_string()))?,
    };
    crate::storage::write_file(path, yaml.as_bytes())
        .map_err(|error| ConfigError::Io(format!("{}: {error}", path.display())))
}

/// Serializes `source` with the sequence at `steps` rendered as a flow sequence.
fn serialize_with_flow(source: &YamlValue, steps: &[PathStep]) -> Result<String, ConfigError> {
    let items = value_at(source, steps)
        .and_then(YamlValue::as_sequence)
        .ok_or_else(|| serialization("flow path does not resolve to a sequence"))?;
    let flow = flow_sequence(items)?;
    let sentinel = unique_sentinel(source)?;
    let mut staged = source.clone();
    if !assign(&mut staged, steps, YamlValue::String(sentinel.clone())) {
        return Err(serialization(
            "flow path does not resolve to a writable key",
        ));
    }
    let yaml = serde_yaml::to_string(&staged)
        .map_err(|error| ConfigError::Serialization(error.to_string()))?;
    if !yaml.contains(&sentinel) {
        return Err(serialization("flow placeholder was not serialized"));
    }
    Ok(yaml.replacen(&sentinel, &flow, 1))
}

/// Returns a sentinel value that does not occur in the serialized source.
fn unique_sentinel(source: &YamlValue) -> Result<String, ConfigError> {
    let yaml = serde_yaml::to_string(source)
        .map_err(|error| ConfigError::Serialization(error.to_string()))?;
    let mut sentinel = String::from("PAPYRUS_FLOW_SEQUENCE");
    while yaml.contains(&sentinel) {
        sentinel.push('_');
    }
    Ok(sentinel)
}

/// Renders a sequence as a YAML flow sequence with correctly quoted scalars.
fn flow_sequence(items: &[YamlValue]) -> Result<String, ConfigError> {
    let mut rendered = Vec::with_capacity(items.len());
    for item in items {
        rendered.push(flow_scalar(item)?);
    }
    Ok(format!("[{}]", rendered.join(", ")))
}

/// Renders one scalar for a flow sequence, quoting when plain flow syntax cannot.
fn flow_scalar(value: &YamlValue) -> Result<String, ConfigError> {
    let text = serde_yaml::to_string(value)
        .map_err(|error| ConfigError::Serialization(error.to_string()))?;
    let scalar = text.trim_end_matches('\n');
    if scalar.starts_with('\'') || scalar.starts_with('"') {
        return Ok(scalar.to_owned());
    }
    let Some(text) = value.as_str() else {
        return Ok(scalar.to_owned());
    };
    if needs_flow_quotes(scalar) {
        return serde_json::to_string(text)
            .map_err(|error| ConfigError::Serialization(error.to_string()));
    }
    Ok(scalar.to_owned())
}

/// Reports whether a plain scalar is unsafe inside a YAML flow sequence.
fn needs_flow_quotes(scalar: &str) -> bool {
    scalar.is_empty()
        || scalar != scalar.trim()
        || scalar.chars().any(|character| {
            matches!(
                character,
                '[' | ']'
                    | '{'
                    | '}'
                    | ','
                    | '#'
                    | '&'
                    | '*'
                    | '!'
                    | '|'
                    | '>'
                    | '\''
                    | '"'
                    | '%'
                    | '@'
                    | '`'
            )
        })
        || scalar.contains(": ")
        || scalar.ends_with(':')
        || scalar.starts_with(|character: char| {
            matches!(
                character,
                '[' | ']' | '{' | '}' | ',' | '#' | '-' | '?' | ':'
            )
        })
}

fn serialization(message: &str) -> ConfigError {
    ConfigError::Serialization(message.to_owned())
}

/// Returns the value at `steps`, or `None` when the path does not descend.
fn value_at<'a>(node: &'a YamlValue, steps: &[PathStep]) -> Option<&'a YamlValue> {
    match steps {
        [] => Some(node),
        [PathStep::Key(key), rest @ ..] => {
            let child = node
                .as_mapping()?
                .iter()
                .find_map(|(name, value)| (name.as_str() == Some(key.as_str())).then_some(value))?;
            value_at(child, rest)
        }
        [PathStep::Index(index), rest @ ..] => value_at(node.as_sequence()?.get(*index)?, rest),
    }
}

/// Parses one command-line value as a single YAML scalar.
fn parse_scalar(selector: &str, value: &str) -> Result<YamlValue, ConfigError> {
    if value.is_empty() {
        return Err(invalid(selector, "value must not be empty"));
    }
    reject_control(selector, value)?;
    let parsed: YamlValue = serde_yaml::from_str(value)
        .map_err(|error| invalid(selector, &format!("is not a YAML scalar: {error}")))?;
    if parsed.as_mapping().is_some() || parsed.as_sequence().is_some() {
        return Err(invalid(selector, "value is not a YAML scalar"));
    }
    if let Some(text) = parsed.as_str() {
        reject_control(selector, text)?;
    }
    Ok(parsed)
}

/// Rejects a value containing a control character.
fn reject_control(selector: &str, value: &str) -> Result<(), ConfigError> {
    if value.chars().any(char::is_control) {
        return Err(invalid(
            selector,
            "value must not contain control characters",
        ));
    }
    Ok(())
}

/// Assigns `value` at `steps`, inserting a missing final key and nothing else.
fn assign(node: &mut YamlValue, steps: &[PathStep], value: YamlValue) -> bool {
    match steps {
        [] => {
            *node = value;
            true
        }
        [PathStep::Key(key), rest @ ..] => assign_key(node, key, rest, value),
        [PathStep::Index(index), rest @ ..] => assign_index(node, *index, rest, value),
    }
}

fn assign_key(node: &mut YamlValue, key: &str, rest: &[PathStep], value: YamlValue) -> bool {
    let Some(mapping) = node.as_mapping_mut() else {
        return false;
    };
    if rest.is_empty() {
        insert(mapping, key, value);
        return true;
    }
    match child_mut(mapping, key) {
        Some(child) => assign(child, rest, value),
        None => false,
    }
}

fn assign_index(node: &mut YamlValue, index: usize, rest: &[PathStep], value: YamlValue) -> bool {
    let Some(item) = node
        .as_sequence_mut()
        .and_then(|items| items.get_mut(index))
    else {
        return false;
    };
    assign(item, rest, value)
}

pub(super) fn child_mut<'a>(mapping: &'a mut Mapping, key: &str) -> Option<&'a mut YamlValue> {
    mapping
        .iter_mut()
        .find_map(|(name, value)| (name.as_str() == Some(key)).then_some(value))
}

fn insert(mapping: &mut Mapping, key: &str, value: YamlValue) {
    match child_mut(mapping, key) {
        Some(child) => *child = value,
        None => {
            mapping.insert(YamlValue::String(key.to_owned()), value);
        }
    }
}

fn fit_error(selector: &str, error: ConfigError) -> ConfigError {
    match error {
        ConfigError::Parse(message) => invalid(selector, &message),
        other => other,
    }
}

pub(super) fn invalid(selector: &str, reason: &str) -> ConfigError {
    ConfigError::Validation(vec![format!("{selector}: {reason}")])
}

#[cfg(test)]
mod tests {
    use super::assign;
    use crate::config::test_support::path;
    use serde_yaml::Value;

    #[test]
    fn should_insert_a_missing_final_key() {
        let mut document: Value = serde_yaml::from_str("a:\n  b: 1\n").expect("document parses");
        assert!(assign(
            &mut document,
            &path(&[("a", None), ("c", None)]),
            Value::String("x".to_owned())
        ));
        let expected: Value =
            serde_yaml::from_str("a:\n  b: 1\n  c: x\n").expect("expected parses");
        assert_eq!(document, expected);
    }

    #[test]
    fn should_replace_a_sequence_element() {
        let mut document: Value =
            serde_yaml::from_str("a:\n  - 1\n  - 2\n").expect("document parses");
        assert!(assign(
            &mut document,
            &path(&[("a", None), ("", Some(1))]),
            Value::Number(3.into())
        ));
        let expected: Value = serde_yaml::from_str("a:\n  - 1\n  - 3\n").expect("expected parses");
        assert_eq!(document, expected);
    }

    #[test]
    fn should_reject_a_missing_intermediate_container() {
        let mut document: Value = serde_yaml::from_str("{}\n").expect("document parses");
        assert!(!assign(
            &mut document,
            &path(&[("a", None), ("b", None)]),
            Value::Null
        ));
    }
}
