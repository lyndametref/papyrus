//! Resolving a selector path to one effective configuration leaf.

use serde_json::Value;

use crate::model::Config;

use super::{ConfigError, list};

/// Resolves a selector path to the effective leaf it addresses.
///
/// A field element resolves under both its keyed spelling and its zero-based
/// index spelling. An all-digit field key is invalid configuration, so an
/// index never collides with a key; the keyed spelling is still tried first as
/// defensive behaviour for a tolerantly loaded invalid configuration. A
/// selector that matches no leaf, or a keyed selector that matches more than one
/// field, is rejected with a validation outcome naming the selector.
pub(super) fn select<'a>(
    leaves: &'a [list::Leaf],
    selector: &str,
) -> Result<&'a list::Leaf, ConfigError> {
    if let Some(leaf) = keyed_field(leaves, selector)? {
        return Ok(leaf);
    }
    if let Some(leaf) = exact(leaves, selector)? {
        return Ok(leaf);
    }
    if let Some(leaf) = indexed(leaves, selector)? {
        return Ok(leaf);
    }
    Err(unresolved(selector))
}

/// Resolves a selector path to the effective value of one configuration leaf.
pub(super) fn resolve(
    config: &Config,
    source: &serde_yaml::Value,
    selector: &str,
) -> Result<Value, ConfigError> {
    let leaves = list::leaves(config, source);
    select(&leaves, selector).map(|leaf| leaf.value.clone())
}

/// Resolves a keyed field selector to the requested property leaf of its element.
///
/// The element is resolved before the property, so a key shared by more than
/// one field is rejected even when only one of them declares the property.
fn keyed_field<'a>(
    leaves: &'a [list::Leaf],
    selector: &str,
) -> Result<Option<&'a list::Leaf>, ConfigError> {
    let Some(element) = keyed_element(leaves, selector)? else {
        return Ok(None);
    };
    Ok(field_leaf(leaves, selector, element))
}

/// Resolves the field element addressed by a keyed selector, rejecting duplicates.
fn keyed_element<'a>(
    leaves: &'a [list::Leaf],
    selector: &str,
) -> Result<Option<&'a list::FieldElement>, ConfigError> {
    let mut candidates = leaves
        .iter()
        .filter_map(|leaf| leaf.element.as_ref())
        .filter(|field| addresses(&field.keyed, selector));
    let Some(element) = candidates.next() else {
        return Ok(None);
    };
    if candidates.any(|field| field.indexed != element.indexed) {
        return Err(ConfigError::Validation(vec![format!(
            "{selector}: matches more than one field element"
        )]));
    }
    Ok(Some(element))
}

/// Resolves the requested property leaf of an already resolved field element.
fn field_leaf<'a>(
    leaves: &'a [list::Leaf],
    selector: &str,
    element: &list::FieldElement,
) -> Option<&'a list::Leaf> {
    leaves.iter().find(|leaf| {
        leaf.selector == selector
            && leaf
                .element
                .as_ref()
                .is_some_and(|field| field.indexed == element.indexed)
    })
}

fn addresses(prefix: &str, selector: &str) -> bool {
    selector
        .strip_prefix(prefix)
        .is_some_and(|rest| rest.starts_with('.'))
}

fn exact<'a>(
    leaves: &'a [list::Leaf],
    selector: &str,
) -> Result<Option<&'a list::Leaf>, ConfigError> {
    unique(
        leaves.iter().filter(|leaf| leaf.selector == selector),
        selector,
    )
}

fn indexed<'a>(
    leaves: &'a [list::Leaf],
    selector: &str,
) -> Result<Option<&'a list::Leaf>, ConfigError> {
    unique(
        leaves
            .iter()
            .filter(|leaf| leaf.alias.as_deref() == Some(selector)),
        selector,
    )
}

fn unique<'a>(
    mut matches: impl Iterator<Item = &'a list::Leaf>,
    selector: &str,
) -> Result<Option<&'a list::Leaf>, ConfigError> {
    let first = matches.next();
    if matches.next().is_some() {
        return Err(ConfigError::Validation(vec![format!(
            "{selector}: matches more than one configuration leaf"
        )]));
    }
    Ok(first)
}

pub(super) fn unresolved(selector: &str) -> ConfigError {
    ConfigError::Validation(vec![format!(
        "{selector}: does not resolve to a single configuration leaf"
    )])
}
