//! Integration tests for accepted `papyrus config set` writes.

// TASK-007: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use common::{TempProject, assert_success, config_text, run};
use config_support::write_config;

const WIDGET: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n";

#[test]
fn should_materialize_only_the_set_document_type_key() {
    let project = TempProject::new();
    write_config(&project, WIDGET);

    let output = run(
        &project,
        &["config", "set", "document_types.widget.record_name", "Term"],
    );
    assert_success(&output);

    let after = config_text(&project);
    for expected in ["prefix: WGT", "directory: widgets/", "record_name: Term"] {
        assert!(after.contains(expected), "missing {expected:?} in {after}");
    }
    for absent in [
        "model:",
        "plural:",
        "summary:",
        "statuses:",
        "slots:",
        "fields:",
    ] {
        assert!(!after.contains(absent), "unexpected {absent:?} in {after}");
    }
    assert_eq!(
        after.matches("document_types:").count(),
        1,
        "unexpected entry in {after}"
    );

    let model = run(&project, &["config", "get", "document_types.widget.model"]);
    assert_success(&model);
    assert_eq!(
        String::from_utf8_lossy(&model.stdout).trim(),
        "simple-record"
    );
}

#[test]
fn should_keep_a_comma_inside_a_scalar_value() {
    let project = TempProject::new();
    write_config(&project, WIDGET);

    let output = run(
        &project,
        &[
            "config",
            "set",
            "document_types.widget.summary",
            "a, b and c",
        ],
    );
    assert_success(&output);

    let value = run(
        &project,
        &["config", "get", "document_types.widget.summary"],
    );
    assert_success(&value);
    assert_eq!(String::from_utf8_lossy(&value.stdout).trim(), "a, b and c");
}

#[test]
fn should_preserve_unknown_attributes_and_untouched_keys() {
    let project = TempProject::new();
    write_config(
        &project,
        "\
unknown_top: 1
task_prefix: PROJ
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

    let output = run(
        &project,
        &["config", "set", "document_types.widget.record_name", "Term"],
    );
    assert_success(&output);

    let after = config_text(&project);
    for expected in [
        "unknown_top: 1",
        "task_prefix: PROJ",
        "template: x",
        "prefix: FMT",
        "directory: formats/",
        "record_name: Term",
    ] {
        assert!(after.contains(expected), "missing {expected:?} in {after}");
    }
}

#[test]
fn should_report_the_set_outcome_as_json() {
    let project = TempProject::new();
    write_config(&project, WIDGET);

    let output = run(
        &project,
        &[
            "--json",
            "config",
            "set",
            "document_types.widget.record_name",
            "Term",
        ],
    );
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "\"path\":\"document_types.widget.record_name\"",
        "\"value\":\"Term\"",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in {stdout}"
        );
    }
}
