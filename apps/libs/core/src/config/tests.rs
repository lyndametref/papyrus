//! Tests for loading the effective configuration and listing its leaves.

use std::fs;

use crate::test_support::{TestDir, write_decision};

use super::{ConfigError, LoadMode, load};

const BASE: &str = include_str!("../../../../test-fixtures/config/base.yml");
const DEFAULT_LEAVES: &str = include_str!("../../../../test-fixtures/config/default-leaves.txt");
const UNKNOWN_KIND: &str = include_str!("../../../../test-fixtures/config/unknown-kind.yml");

fn write_config(dir: &TestDir, body: &str) -> std::path::PathBuf {
    let path = dir.path().join("papyrus.config.yml");
    fs::write(&path, format!("{BASE}{body}")).expect("configuration is written");
    path
}

fn position(lines: &[String], needle: &str) -> usize {
    lines
        .iter()
        .position(|line| line.starts_with(needle))
        .unwrap_or_else(|| panic!("missing {needle:?}"))
}

fn assert_before(lines: &[String], first: &str, second: &str) {
    assert!(
        position(lines, first) < position(lines, second),
        "{first:?} should precede {second:?}"
    );
}

fn assert_in_order(lines: &[String], selectors: &[&str]) {
    for pair in selectors.windows(2) {
        assert_before(lines, pair[0], pair[1]);
    }
}

#[test]
fn should_resolve_global_and_document_type_defaults_when_omitted() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let lines = loaded.list_lines();
    let mut expected: Vec<String> = DEFAULT_LEAVES.lines().map(str::to_owned).collect();
    expected.extend([
        "statuses[1].name: In-Progress".to_owned(),
        "statuses[2].name: Done".to_owned(),
        "document_types.widget.model: simple-record".to_owned(),
        "document_types.widget.record_name: Widget".to_owned(),
        "document_types.widget.plural: Widgets".to_owned(),
        "document_types.widget.summary: ".to_owned(),
        "document_types.widget.fields[content].key: content".to_owned(),
        "document_types.widget.fields[content].kind: multiline".to_owned(),
        "document_types.widget.fields[content].required: false".to_owned(),
    ]);
    for expected in &expected {
        assert!(
            lines.contains(expected),
            "missing {expected:?} in {lines:#?}"
        );
    }
    assert!(!lines.iter().any(|line| line.contains("Audit")));
}

#[test]
fn should_keep_a_declared_empty_field_sequence_empty() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    fields: []\n",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let lines = loaded.list_lines();
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("document_types.widget.fields[")),
        "unexpected fields in {lines:#?}"
    );
    assert!(loaded.effective().document_types["widget"].slots.is_empty());
}

#[test]
fn should_warn_once_for_each_unknown_attribute() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "\
unknown_top: 1
document_types:
  bundle:
    prefix: BND
    directory: bundles/
    template: x
    fields:
      - key: story
        heading: Story
        kind: text
        unexpected: y
",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let warnings = loaded.warnings();
    for location in [
        "unknown_top",
        "document_types.bundle.template",
        "document_types.bundle.fields[0].unexpected",
    ] {
        let count = warnings
            .iter()
            .filter(|warning| warning.as_str() == location)
            .count();
        assert_eq!(count, 1, "warning {location:?} in {warnings:?}");
    }
}

#[test]
fn should_reject_missing_required_keys_in_strict_mode() {
    let dir = TestDir::new();
    let path = dir.path().join("papyrus.config.yml");
    fs::write(&path, "document_types: {}\n").expect("configuration is written");
    let error = load(dir.path(), &path, LoadMode::Strict).expect_err("required keys are absent");
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected validation error");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("project_name")),
        "diagnostics: {diagnostics:?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("backlog_directory")),
        "diagnostics: {diagnostics:?}"
    );
}

#[test]
fn should_list_document_and_decision_types_in_configuration_order() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "\
document_types:
  zeta:
    prefix: Z
    directory: z/
  alpha:
    prefix: A
    directory: a/
decision_types:
  zd:
    prefix: ZD
    directory: zd
  ad:
    prefix: AD
    directory: ad
",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let lines = loaded.list_lines();
    assert_in_order(
        &lines,
        &[
            "project_name:",
            "statuses[0].name:",
            "document_types.zeta.prefix:",
            "document_types.alpha.prefix:",
            "decision_types.zd.prefix:",
            "decision_types.ad.prefix:",
        ],
    );
    assert!(lines.contains(&"decision_types.ad.prefix: AD".to_owned()));
    assert!(lines.contains(&"decision_types.ad.directory: ad".to_owned()));
}

#[test]
fn should_list_entry_keys_in_configuration_order() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "\
document_types:
  widget:
    directory: widgets/
    prefix: WGT
    field_defaults:
      group-field: Default
    group:
      fields:
        - heading: Group Heading
          key: group-field
          kind: text
    fields:
      - required: true
        kind: text
        key: body
",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let lines = loaded.list_lines();
    let directory = "document_types.widget.directory:";
    let prefix = "document_types.widget.prefix:";
    let field_default = "document_types.widget.field_defaults.group-field:";
    let grouped_key = "document_types.widget.group.fields[group-field].key:";
    let body = "document_types.widget.fields[body]";
    assert_before(&lines, directory, prefix);
    assert_before(&lines, field_default, grouped_key);
    assert_before(
        &lines,
        &format!("{body}.required:"),
        &format!("{body}.kind:"),
    );
    assert_before(&lines, &format!("{body}.kind:"), &format!("{body}.key:"));
}

#[test]
fn should_list_an_unknown_field_kind_tolerantly_and_reject_it_strictly() {
    let dir = TestDir::new();
    let path = write_config(&dir, UNKNOWN_KIND);
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    assert!(
        loaded
            .list_lines()
            .contains(&"document_types.widget.fields[description].kind: paragraph".to_owned())
    );
    let error = load(dir.path(), &path, LoadMode::Strict).expect_err("unknown kind is invalid");
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected validation error");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| { diagnostic.contains("document_types.widget.fields[0].kind") }),
        "diagnostics: {diagnostics:?}"
    );
}

#[test]
fn should_preserve_unknown_attributes_in_the_source_document() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    template: x\n",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let source = serde_yaml::to_string(loaded.source()).expect("source serializes");
    assert!(source.contains("template"));
}

#[test]
fn should_reject_a_misplaced_decision_in_strict_mode_and_still_load_tolerantly() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "decision_types:\n  adr:\n    prefix: ADR\n    directory: adr\n",
    );
    write_decision(&dir, "decisions/nested/ADR-001-test.md", "ADR-001");
    let error = load(dir.path(), &path, LoadMode::Strict).expect_err("layout is invalid");
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected validation error");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("ADR-001")),
        "diagnostics: {diagnostics:?}"
    );
    load(dir.path(), &path, LoadMode::Tolerant).expect("repair surface loads");
}
