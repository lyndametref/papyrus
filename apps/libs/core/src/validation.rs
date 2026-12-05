//! Configuration validation shared by the build, `init`, and later commands.

#[path = "validation/document.rs"]
mod document;
#[path = "validation/fields.rs"]
mod fields;
#[path = "validation/rules.rs"]
mod rules;

use std::collections::HashSet;

use crate::model::Config;
use crate::sanitize;

use self::document::validate_entry;
use self::rules::{is_valid_slug, validate_status_pairs};

/// Validates a complete configuration document.
///
/// # Errors
///
/// Returns every diagnostic in one deterministic pass.
pub fn validate(config: &Config) -> Result<(), Vec<String>> {
    let mut diagnostics = Vec::new();
    validate_project(config, &mut diagnostics);
    validate_task_statuses(config, &mut diagnostics);
    report_duplicates(collect_prefixes(config), "prefix", &mut diagnostics);
    validate_document_types(config, &mut diagnostics);
    validate_decision_types(config, &mut diagnostics);
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

/// Returns whether a value is a valid identifier prefix.
///
/// A prefix is a non-empty value with no whitespace, control character, or
/// path separator.
#[must_use]
pub(crate) fn is_valid_prefix(value: &str) -> bool {
    rules::is_valid_prefix(value)
}

fn validate_project(config: &Config, diagnostics: &mut Vec<String>) {
    if let Err(reason) = sanitize::validate_name(&config.project_name) {
        diagnostics.push(format!("project_name: {reason}"));
    }
    if !(1..=6).contains(&config.id_padding) {
        diagnostics.push(format!(
            "id_padding: {} is outside the range 1 to 6",
            config.id_padding
        ));
    }
    for (key, value) in [
        ("backlog_directory", &config.backlog_directory),
        ("decision_directory", &config.decision_directory),
        ("doc_directory", &config.doc_directory),
    ] {
        if !sanitize::is_valid_relative_directory(value) {
            diagnostics.push(format!(
                "{key}: must be a relative directory inside the project"
            ));
        }
    }
}

fn validate_task_statuses(config: &Config, diagnostics: &mut Vec<String>) {
    if config.statuses.is_empty() {
        diagnostics.push("statuses: at least one task status is required".to_owned());
    }
    validate_status_pairs(&config.statuses, "statuses", diagnostics);
    let declared = config
        .statuses
        .iter()
        .any(|pair| pair.name == config.default_status);
    if !declared {
        diagnostics.push(format!(
            "default_status: {} is not a declared task status",
            config.default_status
        ));
    }
}

fn validate_document_types(config: &Config, diagnostics: &mut Vec<String>) {
    let mut directories = HashSet::new();
    for (slug, entry) in &config.document_types {
        let location = format!("document_types.{slug}");
        validate_slug(slug, &location, diagnostics);
        validate_directory(&entry.directory, &location, &mut directories, diagnostics);
        validate_entry(&location, entry, diagnostics);
    }
}

fn validate_decision_types(config: &Config, diagnostics: &mut Vec<String>) {
    let mut directories = HashSet::new();
    for (slug, entry) in &config.decision_types {
        let location = format!("decision_types.{slug}");
        validate_slug(slug, &location, diagnostics);
        if !is_valid_prefix(&entry.prefix) {
            diagnostics.push(format!("{location}.prefix: must be a non-empty prefix"));
        }
        validate_directory(&entry.directory, &location, &mut directories, diagnostics);
    }
}

fn validate_slug(slug: &str, location: &str, diagnostics: &mut Vec<String>) {
    if !is_valid_slug(slug) {
        diagnostics.push(format!("{location}: invalid slug {slug}"));
    }
}

fn validate_directory(
    value: &str,
    location: &str,
    seen: &mut HashSet<String>,
    diagnostics: &mut Vec<String>,
) {
    if !sanitize::is_valid_relative_directory(value) {
        diagnostics.push(format!(
            "{location}.directory: must be a relative directory inside the project"
        ));
    } else if !seen.insert(value.to_owned()) {
        diagnostics.push(format!("{location}.directory: duplicate directory {value}"));
    }
}

fn collect_prefixes(config: &Config) -> Vec<(String, String)> {
    let mut prefixes = vec![
        (config.task_prefix.clone(), "task_prefix".to_owned()),
        (
            config.milestone_prefix.clone(),
            "milestone_prefix".to_owned(),
        ),
        (config.release_prefix.clone(), "release_prefix".to_owned()),
    ];
    for (slug, entry) in &config.document_types {
        prefixes.push((
            entry.prefix.clone(),
            format!("document_types.{slug}.prefix"),
        ));
    }
    for (slug, entry) in &config.decision_types {
        prefixes.push((
            entry.prefix.clone(),
            format!("decision_types.{slug}.prefix"),
        ));
    }
    prefixes
}

fn report_duplicates(items: Vec<(String, String)>, label: &str, diagnostics: &mut Vec<String>) {
    let mut seen = HashSet::new();
    for (value, location) in items {
        if !seen.insert(value.clone()) {
            diagnostics.push(format!("{location}: duplicate {label} {value}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::validate;
    use crate::seed::seed_config;

    fn seed() -> crate::model::Config {
        seed_config().expect("Seed must parse")
    }

    #[test]
    fn should_accept_the_compiled_seed() {
        validate(&seed()).expect("Seed must validate");
    }

    #[test]
    fn should_reject_id_padding_outside_the_range() {
        let mut config = seed();
        config.id_padding = 0;
        assert!(validate(&config).is_err());
        config.id_padding = 7;
        assert!(validate(&config).is_err());
    }

    #[test]
    fn should_reject_a_duplicate_prefix() {
        let mut config = seed();
        config.document_types["audit"].prefix = "GLO".to_owned();
        assert!(validate(&config).is_err());
    }

    #[test]
    fn should_reject_statuses_on_a_formatted_record() {
        let mut config = seed();
        let entry = config
            .document_types
            .get_mut("ui-mockup")
            .expect("Seed declares ui-mockup");
        entry.statuses = Some(Vec::new());
        assert!(validate(&config).is_err());
    }

    #[test]
    fn should_reject_a_field_default_without_a_field() {
        let mut config = seed();
        let entry = config
            .document_types
            .get_mut("audit")
            .expect("Seed declares audit");
        entry
            .field_defaults
            .insert("missing".to_owned(), serde_yaml::Value::Null);
        assert!(validate(&config).is_err());
    }

    #[test]
    fn should_reject_a_reserved_slug() {
        let mut config = seed();
        let entry = config
            .document_types
            .shift_remove("audit")
            .expect("Seed declares audit");
        config.document_types.insert("release".to_owned(), entry);
        assert!(validate(&config).is_err());
    }

    fn config_with_decision_slug(slug: &str) -> crate::model::Config {
        let mut config = seed();
        let entry = config
            .decision_types
            .shift_remove("adr")
            .expect("Seed declares adr");
        config.decision_types.shift_remove("bdr");
        config.decision_types.insert(slug.to_owned(), entry);
        config
    }

    #[test]
    fn should_apply_the_document_type_slug_rules_to_decision_types() {
        for slug in ["dtest", "d-test", "d_test"] {
            validate(&config_with_decision_slug(slug))
                .unwrap_or_else(|diagnostics| panic!("{slug}: {diagnostics:?}"));
        }
        for slug in ["d.test", "-dtest", "config", "version"] {
            let diagnostics = validate(&config_with_decision_slug(slug))
                .expect_err("decision-type slug is invalid");
            assert!(
                diagnostics.iter().any(|diagnostic| {
                    diagnostic.contains(&format!("decision_types.{slug}"))
                        && diagnostic.contains("invalid slug")
                }),
                "{slug}: {diagnostics:?}"
            );
        }
    }
}
