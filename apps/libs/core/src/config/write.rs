//! Validated, atomic writes of one scalar configuration leaf.

use std::path::Path;

use serde_yaml::{Mapping, Value as YamlValue};

use crate::model::Config;

use super::list::PathStep;
use super::{ConfigError, LoadedConfig, SetOutcome, effective_from, selector, validate_effective};

/// The validated result of applying one scalar change, before it is written.
struct Change {
    source: YamlValue,
    effective: Config,
    value: serde_json::Value,
}

/// Sets one scalar leaf on a tolerantly loaded configuration.
pub(super) fn set(
    loaded: &mut LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
    value: &str,
) -> Result<SetOutcome, ConfigError> {
    let change = plan_change(loaded, project_root, path, selector, value)?;
    // TASK-010 intercepts a folder-valued selector here, after validation and
    // before the generic document write, so relocation precedes persistence.
    write_source(path, &change.source)?;
    loaded.source = change.source;
    loaded.effective = change.effective;
    Ok(SetOutcome {
        selector: selector.to_owned(),
        value: change.value,
    })
}

/// Resolves, assigns, and validates one change without writing it.
fn plan_change(
    loaded: &LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
    value: &str,
) -> Result<Change, ConfigError> {
    let leaves = super::list::leaves(&loaded.effective, &loaded.source);
    let leaf = selector::select(&leaves, selector)?;
    let source = assigned_source(&loaded.source, leaf.source(), selector, value)?;
    let effective = validated_effective(&source, path, project_root, selector)?;
    let value = selector::resolve(&effective, &source, selector)?;
    Ok(Change {
        source,
        effective,
        value,
    })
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
fn validated_effective(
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
fn write_source(path: &Path, source: &YamlValue) -> Result<(), ConfigError> {
    let yaml = serde_yaml::to_string(source)
        .map_err(|error| ConfigError::Serialization(error.to_string()))?;
    crate::storage::write_file(path, yaml.as_bytes())
        .map_err(|error| ConfigError::Io(format!("{}: {error}", path.display())))
}

/// Parses one command-line value as a single YAML scalar.
fn parse_scalar(selector: &str, value: &str) -> Result<YamlValue, ConfigError> {
    if value.is_empty() {
        return Err(invalid(selector, "value must not be empty"));
    }
    if value.chars().any(char::is_control) {
        return Err(invalid(
            selector,
            "value must not contain control characters",
        ));
    }
    let parsed: YamlValue = serde_yaml::from_str(value)
        .map_err(|error| invalid(selector, &format!("is not a YAML scalar: {error}")))?;
    if parsed.as_mapping().is_some() || parsed.as_sequence().is_some() {
        return Err(invalid(selector, "value is not a YAML scalar"));
    }
    if parsed
        .as_str()
        .is_some_and(|text| text.chars().any(char::is_control))
    {
        return Err(invalid(
            selector,
            "value must not contain control characters",
        ));
    }
    Ok(parsed)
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

fn child_mut<'a>(mapping: &'a mut Mapping, key: &str) -> Option<&'a mut YamlValue> {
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

fn invalid(selector: &str, reason: &str) -> ConfigError {
    ConfigError::Validation(vec![format!("{selector}: {reason}")])
}

#[cfg(test)]
mod tests {
    use super::{PathStep, assign};
    use serde_yaml::Value;

    fn path(steps: &[(&str, Option<usize>)]) -> Vec<PathStep> {
        steps
            .iter()
            .map(|(key, index)| match index {
                Some(index) => PathStep::Index(*index),
                None => PathStep::Key((*key).to_owned()),
            })
            .collect()
    }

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
