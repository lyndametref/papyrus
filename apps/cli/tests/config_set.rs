//! Integration tests for accepted `papyrus config set` writes.

// TASK-007: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use common::{TempProject, assert_success, config_text, run};
use config_support::{WIDGET, assert_preserved_attributes, run_set, write_config};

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

    let output = run_set(&project, "document_types.widget.summary", "a, b and c");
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
    assert_preserved_attributes(&project);
    assert!(
        after.contains("record_name: Term"),
        "configuration: {after}"
    );
}

#[test]
fn should_store_slots_as_an_ordered_list() {
    let project = TempProject::new();
    write_config(&project, WIDGET);

    let output = run_set(&project, "document_types.widget.slots", "status,labels");
    assert_success(&output);

    let after = config_text(&project);
    assert!(
        after.contains("slots: [status, labels]"),
        "configuration: {after}"
    );
    let listing = run(&project, &["config", "list"]);
    assert_success(&listing);
    let stdout = String::from_utf8_lossy(&listing.stdout);
    let first = stdout
        .find("document_types.widget.slots[0]: status")
        .unwrap_or_else(|| panic!("missing status slot in {stdout}"));
    let second = stdout
        .find("document_types.widget.slots[1]: labels")
        .unwrap_or_else(|| panic!("missing labels slot in {stdout}"));
    assert!(first < second, "slots not in order in {stdout}");
}

#[test]
fn should_report_set_outcomes_as_json() {
    let project = TempProject::new();
    write_config(&project, WIDGET);

    let cases: [(&str, &str, [&str; 2]); 2] = [
        (
            "document_types.widget.record_name",
            "Term",
            [
                "\"path\":\"document_types.widget.record_name\"",
                "\"value\":\"Term\"",
            ],
        ),
        (
            "document_types.widget.slots",
            "status,labels",
            [
                "\"path\":\"document_types.widget.slots\"",
                "\"value\":[\"status\",\"labels\"]",
            ],
        ),
    ];
    for (selector, value, expected) in cases {
        let output = run(&project, &["--json", "config", "set", selector, value]);
        assert_success(&output);
        let stdout = String::from_utf8_lossy(&output.stdout);
        for needle in expected {
            assert!(stdout.contains(needle), "missing {needle:?} in {stdout}");
        }
    }
}
