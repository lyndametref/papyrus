//! Tests for loading the effective configuration and listing its leaves.

use std::fs;

use crate::test_support::{TestDir, write_decision};

use super::{ConfigError, LoadMode, LoadedConfig, load};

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

const BUNDLE_HEADER: &str = "\
document_types:
  bundle:
    model: grouped-record
    prefix: BND
    directory: bundles/
";

const GROUPED_BODY: &str = concat!(
    "    group:\n",
    "      fields:\n",
    "        - key: story\n",
    "          heading: Story\n",
    "          kind: text\n",
    "        - key: description\n",
    "          kind: multiline\n",
    "    member:\n",
    "      fields:\n",
    "        - key: body\n",
    "          heading: Body\n",
    "          kind: multiline\n",
    "decision_types:\n",
    "  adr:\n",
    "    prefix: ADR\n",
    "    directory: adr\n",
);

fn write_grouped_config(dir: &TestDir, body: &str) -> std::path::PathBuf {
    write_config(dir, &format!("{BUNDLE_HEADER}{body}"))
}

fn write_group_fields(dir: &TestDir, fields: &str) -> std::path::PathBuf {
    write_grouped_config(dir, &format!("    group:\n      fields:\n{fields}"))
}

fn grouped_loaded(dir: &TestDir) -> std::path::PathBuf {
    write_grouped_config(dir, GROUPED_BODY)
}

fn assert_one_validation_outcome(loaded: &LoadedConfig, selector: &str) {
    let error = loaded
        .get_text(selector)
        .expect_err("selector does not resolve to one leaf");
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected validation error for {selector}");
    };
    assert_eq!(
        ConfigError::Validation(diagnostics.clone()).exit_code(),
        4,
        "selector {selector}"
    );
    assert_eq!(
        diagnostics.len(),
        1,
        "one validation outcome expected for {selector}: {diagnostics:?}"
    );
    assert!(
        diagnostics[0].contains(selector),
        "diagnostic does not name {selector:?}: {diagnostics:?}"
    );
}

#[test]
fn should_resolve_global_task_and_document_leaves_by_selector() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    assert_eq!(
        loaded
            .get_text("project_name")
            .expect("global leaf resolves"),
        "demo"
    );
    assert_eq!(
        loaded
            .get_text("id_padding")
            .expect("numeric leaf resolves"),
        "3"
    );
    assert_eq!(
        loaded
            .get_text("statuses[1].name")
            .expect("status leaf resolves"),
        "In-Progress"
    );
    assert_eq!(
        loaded
            .get_text("document_types.widget.prefix")
            .expect("document leaf resolves"),
        "WGT"
    );
    assert_eq!(
        loaded
            .get_text("document_types.widget.fields[content].kind")
            .expect("field leaf resolves"),
        "multiline"
    );
}

#[test]
fn should_resolve_a_field_by_key_and_by_index_to_the_same_leaf() {
    let dir = TestDir::new();
    let path = grouped_loaded(&dir);
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let keyed = loaded
        .get_text("document_types.bundle.group.fields[story].heading")
        .expect("keyed field leaf resolves");
    let indexed = loaded
        .get_text("document_types.bundle.group.fields[0].heading")
        .expect("indexed field leaf resolves");
    assert_eq!(keyed, "Story");
    assert_eq!(indexed, keyed);
}

#[test]
fn should_resolve_decision_type_leaves_by_selector() {
    let dir = TestDir::new();
    let path = grouped_loaded(&dir);
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    assert_eq!(
        loaded
            .get_text("decision_types.adr.prefix")
            .expect("decision prefix resolves"),
        "ADR"
    );
    assert_eq!(
        loaded
            .get_text("decision_types.adr.directory")
            .expect("decision directory resolves"),
        "adr"
    );
}

#[test]
fn should_reject_an_unresolvable_selector_with_its_path() {
    let dir = TestDir::new();
    let path = grouped_loaded(&dir);
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    for selector in [
        "document_types.bundle.member.fields[unknown].heading",
        "document_types.bundle.group.fields[9].required",
        "document_types.unknown.prefix",
    ] {
        assert_one_validation_outcome(&loaded, selector);
    }
}

#[test]
fn should_reject_a_keyed_selector_that_matches_duplicate_field_keys() {
    let dir = TestDir::new();
    let path = write_group_fields(
        &dir,
        concat!(
            "        - {key: story, heading: First Story, kind: text}\n",
            "        - {key: story, heading: Second Story, kind: text}\n",
        ),
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let selector = "document_types.bundle.group.fields[story].heading";
    assert_one_validation_outcome(&loaded, selector);
}

#[test]
fn should_reject_a_duplicate_field_key_when_only_one_declares_the_property() {
    let dir = TestDir::new();
    let path = write_group_fields(
        &dir,
        concat!(
            "        - {key: story, heading: First Story, kind: text}\n",
            "        - {key: story, kind: text}\n",
        ),
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    let selector = "document_types.bundle.group.fields[story].heading";
    assert_one_validation_outcome(&loaded, selector);
}

#[test]
fn should_reject_an_all_digit_field_key_strictly_and_load_tolerantly() {
    let dir = TestDir::new();
    let path = write_grouped_config(
        &dir,
        concat!(
            "    group:\n",
            "      fields:\n",
            "        - key: '1'\n",
            "          heading: Numeric Key\n",
            "          kind: text\n",
            "    member:\n",
            "      fields:\n",
            "        - key: body\n",
            "          heading: Body\n",
            "          kind: multiline\n",
        ),
    );
    let error = load(dir.path(), &path, LoadMode::Strict).expect_err("all-digit key is invalid");
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected validation error");
    };
    assert_eq!(diagnostics.len(), 1, "diagnostics: {diagnostics:?}");
    assert_eq!(ConfigError::Validation(diagnostics.clone()).exit_code(), 4);
    assert!(
        diagnostics[0].contains("document_types.bundle.group.fields[1].key"),
        "diagnostics: {diagnostics:?}"
    );
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    assert!(
        loaded
            .list_lines()
            .contains(&"document_types.bundle.group.fields[1].key: 1".to_owned()),
        "lines: {:#?}",
        loaded.list_lines()
    );
}

#[test]
fn should_emit_the_selected_value_as_json() {
    let dir = TestDir::new();
    let path = grouped_loaded(&dir);
    let loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("tolerant load succeeds");
    assert_eq!(
        loaded
            .get_json("document_types.bundle.prefix")
            .expect("document leaf resolves"),
        "\"BND\""
    );
    assert_eq!(
        loaded
            .get_json("document_types.bundle.group.fields[description].required")
            .expect("boolean leaf resolves"),
        "false"
    );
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
