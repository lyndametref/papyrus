//! Integration tests for `papyrus config unset`.

// TASK-008: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use std::fs;

use common::{TempProject, assert_success, config_text, run};
use config_support::{
    assert_preserved_attributes, assert_selector_validation, widget_project, write_config,
};

const WIDGET_RECORD_NAME: &str =
    "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    record_name: Term\n";
const WIDGET_STATUSES: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    statuses:\n      - name: Review\n        verb: review\n      - name: Draft\n        verb: draft\n";
const TASK_STATUSES: &str =
    "statuses:\n  - name: Review\n    verb: review\n  - name: Draft\n    verb: draft\n";
const WIDGET_SLOTS: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    slots:\n      - term\n      - status\n";
const PRESERVED: &str = "unknown_top: 1\ntask_prefix: PROJ\ndocument_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    record_name: Term\n    template: x\n  format:\n    prefix: FMT\n    directory: formats/\n";

fn unset(project: &TempProject, selector: &str) {
    let output = run(project, &["config", "unset", selector]);
    assert_success(&output);
}

fn listing(project: &TempProject) -> String {
    let output = run(project, &["config", "list"]);
    assert_success(&output);
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn should_remove_a_scalar_key_and_list_its_default() {
    let project = TempProject::new();
    write_config(&project, WIDGET_RECORD_NAME);

    unset(&project, "document_types.widget.record_name");

    let after = config_text(&project);
    assert!(!after.contains("record_name"), "configuration: {after}");
    let stdout = listing(&project);
    assert!(
        stdout.contains("document_types.widget.record_name: Widget"),
        "stdout: {stdout}"
    );
}

#[test]
fn should_remove_a_document_type_statuses_list() {
    let project = TempProject::new();
    write_config(&project, WIDGET_STATUSES);

    unset(&project, "document_types.widget.statuses");

    let after = config_text(&project);
    assert!(!after.contains("statuses:"), "configuration: {after}");
    let stdout = listing(&project);
    assert!(
        !stdout.contains("document_types.widget.statuses"),
        "stdout: {stdout}"
    );
}

#[test]
fn should_remove_the_task_statuses_list_and_list_the_builtin_pairs() {
    let project = TempProject::new();
    write_config(&project, TASK_STATUSES);

    unset(&project, "statuses");

    let stdout = listing(&project);
    assert!(
        stdout.contains("statuses[0].name: ToDo"),
        "stdout: {stdout}"
    );
    assert!(
        !stdout.contains("Review") && !stdout.contains("Draft"),
        "stdout: {stdout}"
    );
}

#[test]
fn should_remove_the_slots_list() {
    let project = TempProject::new();
    write_config(&project, WIDGET_SLOTS);

    unset(&project, "document_types.widget.slots");

    let after = config_text(&project);
    assert!(!after.contains("slots:"), "configuration: {after}");
    let stdout = listing(&project);
    assert!(
        !stdout.contains("document_types.widget.slots"),
        "stdout: {stdout}"
    );
}

#[test]
fn should_preserve_unknown_attributes_and_untouched_keys() {
    let project = TempProject::new();
    write_config(&project, PRESERVED);

    unset(&project, "document_types.widget.record_name");

    assert_preserved_attributes(&project);
    let after = config_text(&project);
    assert!(!after.contains("record_name"), "configuration: {after}");
}

#[test]
fn should_refuse_an_invalid_result_without_writing() {
    let project = widget_project();
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = run(
        &project,
        &["config", "unset", "document_types.widget.prefix"],
    );
    assert_selector_validation(&project, &before, &output, "prefix");
}

#[test]
fn should_reject_an_unresolvable_selector_without_writing() {
    let project = widget_project();
    let before = fs::read(project.config_path()).expect("configuration reads");

    for selector in [
        "document_types.widget.unknown",
        "document_types.missing.statuses",
    ] {
        let output = run(&project, &["config", "unset", selector]);
        assert_selector_validation(&project, &before, &output, selector);
    }
}

#[test]
fn should_report_the_unset_outcome_as_json() {
    let project = TempProject::new();
    write_config(&project, WIDGET_RECORD_NAME);

    let output = run(
        &project,
        &[
            "--json",
            "config",
            "unset",
            "document_types.widget.record_name",
        ],
    );
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "\"path\":\"document_types.widget.record_name\"",
        "\"value\":\"Widget\"",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in {stdout}"
        );
    }
}

#[test]
fn should_reject_zero_or_multiple_selectors_as_usage_errors() {
    let project = widget_project();
    for arguments in [
        vec!["config", "unset"],
        vec!["config", "unset", "project_name", "project_name"],
    ] {
        let output = run(&project, &arguments);
        assert_eq!(output.status.code(), Some(2), "arguments: {arguments:?}");
        assert!(config_text(&project).contains("project_name: demo"));
    }
}
