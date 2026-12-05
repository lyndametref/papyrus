//! Tests for setting one scalar configuration leaf and persisting it.

use std::fs;

use crate::test_support::{TestDir, write_config, write_decision};

use super::{ConfigError, LoadMode, load};

const WIDGET: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n";

fn assert_validation(error: ConfigError) -> Vec<String> {
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected a validation outcome, got {error:?}");
    };
    assert_eq!(diagnostics.len(), 1, "diagnostics: {diagnostics:?}");
    assert_eq!(ConfigError::Validation(diagnostics.clone()).exit_code(), 4);
    diagnostics
}

#[test]
fn should_materialize_only_the_set_key_and_keep_the_other_defaults() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let outcome = loaded
        .set(
            dir.path(),
            &path,
            "document_types.widget.record_name",
            "Term",
        )
        .expect("scalar set succeeds");
    assert_eq!(outcome.line(), "document_types.widget.record_name: Term");

    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    assert_eq!(
        reloaded
            .get_text("document_types.widget.record_name")
            .expect("record_name resolves"),
        "Term"
    );
    assert_eq!(
        reloaded
            .get_text("document_types.widget.model")
            .expect("model default resolves"),
        "simple-record"
    );
    let text = fs::read_to_string(&path).expect("configuration reads");
    assert!(text.contains("record_name: Term"), "text: {text}");
    assert!(!text.contains("plural:"), "text: {text}");
    assert!(!text.contains("fields:"), "text: {text}");
}

#[test]
fn should_parse_a_comma_inside_a_scalar_as_part_of_the_value() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .set(
            dir.path(),
            &path,
            "document_types.widget.summary",
            "a, b and c",
        )
        .expect("scalar set succeeds");

    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    assert_eq!(
        reloaded
            .get_text("document_types.widget.summary")
            .expect("summary resolves"),
        "a, b and c"
    );
}

#[test]
fn should_parse_a_numeric_value_as_a_yaml_scalar() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .set(dir.path(), &path, "id_padding", "4")
        .expect("scalar set succeeds");

    let text = fs::read_to_string(&path).expect("configuration reads");
    assert!(text.contains("id_padding: 4"), "text: {text}");
    let reloaded = load(dir.path(), &path, LoadMode::Tolerant).expect("reload succeeds");
    assert_eq!(
        reloaded
            .get_text("id_padding")
            .expect("id_padding resolves"),
        "4"
    );
}

#[test]
fn should_preserve_unknown_and_untouched_attributes_when_writing() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "\
unknown_top: 1
document_types:
  widget:
    prefix: WGT
    directory: widgets/
    template: x
  format:
    prefix: FMT
    directory: formats/
",
    );
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    loaded
        .set(
            dir.path(),
            &path,
            "document_types.widget.record_name",
            "Term",
        )
        .expect("scalar set succeeds");

    let text = fs::read_to_string(&path).expect("configuration reads");
    for expected in [
        "unknown_top: 1",
        "template: x",
        "prefix: FMT",
        "record_name: Term",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text}");
    }
}

#[test]
fn should_refuse_a_result_that_is_invalid_and_leave_the_file_unchanged() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let before = fs::read(&path).expect("configuration reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let error = loaded
        .set(dir.path(), &path, "id_padding", "99")
        .expect_err("out-of-range padding is refused");
    let diagnostics = assert_validation(error);
    assert!(
        diagnostics[0].contains("id_padding") && diagnostics[0].contains("1 to 6"),
        "diagnostics: {diagnostics:?}"
    );
    assert_eq!(fs::read(&path).expect("configuration reads"), before);
}

#[test]
fn should_refuse_a_value_that_is_not_a_scalar_and_leave_the_file_unchanged() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let before = fs::read(&path).expect("configuration reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let error = loaded
        .set(dir.path(), &path, "project_name", "a: b")
        .expect_err("a mapping is not a scalar value");
    assert!(!assert_validation(error).is_empty());
    assert_eq!(fs::read(&path).expect("configuration reads"), before);
}

#[test]
fn should_refuse_a_control_character_value_and_leave_the_file_unchanged() {
    let dir = TestDir::new();
    let path = write_config(&dir, WIDGET);
    let before = fs::read(&path).expect("configuration reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let error = loaded
        .set(
            dir.path(),
            &path,
            "document_types.widget.summary",
            "first\nsecond",
        )
        .expect_err("an embedded newline is not a single-line scalar");
    let diagnostics = assert_validation(error);
    assert!(
        diagnostics[0].contains("document_types.widget.summary"),
        "diagnostics: {diagnostics:?}"
    );
    assert_eq!(fs::read(&path).expect("configuration reads"), before);
}

#[test]
fn should_leave_the_file_unchanged_when_the_assigned_selector_no_longer_resolves() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "\
document_types:
  widget:
    prefix: WGT
    directory: widgets/
    fields:
      - key: content
        kind: text
",
    );
    let before = fs::read(&path).expect("configuration reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let error = loaded
        .set(
            dir.path(),
            &path,
            "document_types.widget.fields[content].key",
            "other",
        )
        .expect_err("the renamed key no longer matches the addressed selector");
    assert_validation(error);
    assert_eq!(fs::read(&path).expect("configuration reads"), before);
}

#[test]
fn should_refuse_changing_a_decision_prefix_that_still_has_decisions() {
    let dir = TestDir::new();
    let path = write_config(
        &dir,
        "decision_types:\n  dtest:\n    prefix: DTS\n    directory: dtest\n",
    );
    let decision = write_decision(&dir, "decisions/DTS-001-test.md", "DTS-001");
    let before_config = fs::read(&path).expect("configuration reads");
    let before_decision = fs::read(&decision).expect("decision reads");
    let mut loaded = load(dir.path(), &path, LoadMode::Tolerant).expect("load succeeds");

    let error = loaded
        .set(dir.path(), &path, "decision_types.dtest.prefix", "DTSX")
        .expect_err("a prefix change orphans existing decisions");
    let diagnostics = assert_validation(error);
    assert!(
        diagnostics[0].contains("DTS-001"),
        "diagnostics: {diagnostics:?}"
    );
    assert_eq!(fs::read(&path).expect("configuration reads"), before_config);
    assert_eq!(
        fs::read(&decision).expect("decision reads"),
        before_decision
    );
}
