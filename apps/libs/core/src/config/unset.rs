//! Validated, atomic removal of one scalar or collection configuration key.

use std::path::Path;

use serde_json::{Value, json};
use serde_yaml::Value as YamlValue;

use crate::model::Config;

use super::list::PathStep;
use super::{ConfigError, ConfigOutcome, LoadedConfig, list, selector, write};

/// A collection key whose removal restores the collection default.
enum Collection {
    /// The task status pairs.
    TaskStatuses,
    /// A document type's status pairs.
    DocumentStatuses(String),
    /// A document type's flat slot list.
    DocumentSlots(String),
}

impl Collection {
    /// Parses a selector that addresses a whole collection.
    fn parse(selector: &str) -> Option<Self> {
        if selector == "statuses" {
            return Some(Self::TaskStatuses);
        }
        let mut parts = selector.split('.');
        let family = parts.next()?;
        let slug = parts.next()?;
        let key = parts.next()?;
        if parts.next().is_some() || family != "document_types" {
            return None;
        }
        match key {
            "statuses" => Some(Self::DocumentStatuses(slug.to_owned())),
            "slots" => Some(Self::DocumentSlots(slug.to_owned())),
            _ => None,
        }
    }

    /// Returns the source-document path of the collection key.
    fn steps(&self) -> Vec<PathStep> {
        let mut steps = vec![PathStep::Key("document_types".to_owned())];
        let key = match self {
            Self::TaskStatuses => {
                return vec![PathStep::Key("statuses".to_owned())];
            }
            Self::DocumentStatuses(slug) => {
                steps.push(PathStep::Key(slug.clone()));
                "statuses"
            }
            Self::DocumentSlots(slug) => {
                steps.push(PathStep::Key(slug.clone()));
                "slots"
            }
        };
        steps.push(PathStep::Key(key.to_owned()));
        steps
    }

    /// Returns the effective collection value after the key has been removed.
    fn value(&self, config: &Config, selector: &str) -> Result<Value, ConfigError> {
        match self {
            Self::TaskStatuses => encode(&config.statuses),
            Self::DocumentStatuses(slug) => {
                let entry = document_type(config, slug, selector)?;
                match &entry.statuses {
                    Some(pairs) => encode(pairs),
                    None => Ok(json!([])),
                }
            }
            Self::DocumentSlots(slug) => {
                let entry = document_type(config, slug, selector)?;
                Ok(json!(entry.slots))
            }
        }
    }
}

/// The validated result of removing one key, before it is written.
struct Change {
    source: YamlValue,
    effective: Config,
    value: Value,
}

/// Removes one scalar or collection key from a tolerantly loaded configuration.
pub(super) fn unset(
    loaded: &mut LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
) -> Result<ConfigOutcome, ConfigError> {
    let change = plan_unset(loaded, project_root, path, selector)?;
    write::write_source(path, &change.source, None)?;
    loaded.source = change.source;
    loaded.effective = change.effective;
    Ok(ConfigOutcome {
        selector: selector.to_owned(),
        value: change.value,
        note: None,
    })
}

/// Resolves the key to remove and validates the resulting configuration.
fn plan_unset(
    loaded: &LoadedConfig,
    project_root: &Path,
    path: &Path,
    selector: &str,
) -> Result<Change, ConfigError> {
    let collection = Collection::parse(selector);
    let steps = match &collection {
        Some(collection) => collection.steps(),
        None => scalar_steps(loaded, selector)?,
    };
    let mut source = loaded.source.clone();
    if !remove(&mut source, &steps) {
        return Err(write::invalid(
            selector,
            "does not resolve to a removable key",
        ));
    }
    let effective = write::validated_effective(&source, path, project_root, selector)?;
    let value = match &collection {
        Some(collection) => collection.value(&effective, selector)?,
        None => selector::resolve(&effective, &source, selector)?,
    };
    Ok(Change {
        source,
        effective,
        value,
    })
}

/// Resolves a scalar leaf and returns the source path whose final key is removed.
fn scalar_steps(loaded: &LoadedConfig, selector: &str) -> Result<Vec<PathStep>, ConfigError> {
    let leaves = list::leaves(&loaded.effective, &loaded.source);
    let leaf = selector::select(&leaves, selector)?;
    if !matches!(leaf.source().last(), Some(PathStep::Key(_))) {
        return Err(write::invalid(
            selector,
            "does not resolve to a removable key",
        ));
    }
    Ok(leaf.source().to_vec())
}

fn document_type<'a>(
    config: &'a Config,
    slug: &str,
    selector: &str,
) -> Result<&'a crate::model::DocumentType, ConfigError> {
    config
        .document_types
        .get(slug)
        .ok_or_else(|| selector::unresolved(selector))
}

fn encode<T: serde::Serialize>(value: &T) -> Result<Value, ConfigError> {
    serde_json::to_value(value).map_err(|error| ConfigError::Serialization(error.to_string()))
}

/// Removes the key at `steps`, treating a missing path as nothing to remove.
fn remove(node: &mut YamlValue, steps: &[PathStep]) -> bool {
    match steps {
        [] => false,
        [PathStep::Key(key)] => remove_key(node, key),
        [PathStep::Key(key), rest @ ..] => descend_key(node, key, rest),
        [PathStep::Index(index), rest @ ..] => descend_index(node, *index, rest),
    }
}

fn remove_key(node: &mut YamlValue, key: &str) -> bool {
    let Some(mapping) = node.as_mapping_mut() else {
        return false;
    };
    let _ = mapping.remove(YamlValue::String(key.to_owned()));
    true
}

fn descend_key(node: &mut YamlValue, key: &str, rest: &[PathStep]) -> bool {
    let Some(mapping) = node.as_mapping_mut() else {
        return false;
    };
    match write::child_mut(mapping, key) {
        Some(child) => remove(child, rest),
        None => true,
    }
}

fn descend_index(node: &mut YamlValue, index: usize, rest: &[PathStep]) -> bool {
    let Some(items) = node.as_sequence_mut() else {
        return false;
    };
    match items.get_mut(index) {
        Some(item) => remove(item, rest),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use serde_yaml::Value;

    use super::remove;
    use crate::config::test_support::path;

    #[test]
    fn should_remove_a_nested_mapping_key() {
        let mut document: Value =
            serde_yaml::from_str("a:\n  b: 1\n  c: 2\n").expect("document parses");
        assert!(remove(&mut document, &path(&[("a", None), ("b", None)])));
        let expected: Value = serde_yaml::from_str("a:\n  c: 2\n").expect("expected parses");
        assert_eq!(document, expected);
    }

    #[test]
    fn should_treat_a_missing_key_or_container_as_nothing_to_remove() {
        let mut document: Value = serde_yaml::from_str("a:\n  b: 1\n").expect("document parses");
        assert!(remove(
            &mut document,
            &path(&[("a", None), ("missing", None)])
        ));
        assert!(remove(
            &mut document,
            &path(&[("missing", None), ("b", None)])
        ));
    }

    #[test]
    fn should_reject_removing_through_a_scalar_container() {
        let mut document: Value = serde_yaml::from_str("a: 1\n").expect("document parses");
        assert!(!remove(&mut document, &path(&[("a", None), ("b", None)])));
    }
}
