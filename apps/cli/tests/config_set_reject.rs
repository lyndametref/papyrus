//! Integration tests for refused `papyrus config set` writes.

// TASK-007: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use std::fs;

use common::{TempProject, config_text, run, stderr, write_decision};
use config_support::write_config;

const WIDGET: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n";

fn assert_one_validation_outcome(output: &std::process::Output) {
    assert_eq!(output.status.code(), Some(4), "{}", stderr(output));
    assert_eq!(
        stderr(output)
            .lines()
            .filter(|line| line.starts_with("error:"))
            .count(),
        1,
        "one validation outcome expected: {}",
        stderr(output)
    );
}

fn assert_file_unchanged(project: &TempProject, before: &[u8]) {
    assert_eq!(
        fs::read(project.config_path()).expect("configuration reads"),
        before
    );
}

#[test]
fn should_refuse_an_id_padding_outside_the_range_without_writing() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = run(&project, &["config", "set", "id_padding", "99"]);
    assert_one_validation_outcome(&output);
    let message = stderr(&output);
    assert!(message.contains("id_padding"), "stderr: {message}");
    assert!(message.contains("1 to 6"), "stderr: {message}");
    assert_file_unchanged(&project, &before);
}

#[test]
fn should_refuse_a_value_that_is_not_a_scalar_or_does_not_fit() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    let before = fs::read(project.config_path()).expect("configuration reads");

    for (selector, value) in [("project_name", "a: b"), ("id_padding", "abc")] {
        let output = run(&project, &["config", "set", selector, value]);
        assert_one_validation_outcome(&output);
        assert!(
            stderr(&output).contains(selector),
            "selector {selector}: {}",
            stderr(&output)
        );
        assert_file_unchanged(&project, &before);
    }
}

#[test]
fn should_refuse_a_scalar_value_with_an_embedded_newline() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = run(
        &project,
        &[
            "config",
            "set",
            "document_types.widget.summary",
            "first\nsecond",
        ],
    );
    assert_one_validation_outcome(&output);
    assert!(
        stderr(&output).contains("document_types.widget.summary"),
        "stderr: {}",
        stderr(&output)
    );
    assert_file_unchanged(&project, &before);
}

#[test]
fn should_refuse_changing_a_decision_prefix_that_still_has_decisions() {
    let project = TempProject::new();
    write_config(
        &project,
        "decision_types:\n  dtest:\n    prefix: DTS\n    directory: dtest\n",
    );
    let decision = write_decision(&project, "decisions/DTS-001-test.md", "DTS-001");
    let before_config = fs::read(project.config_path()).expect("configuration reads");
    let before_decision = fs::read(&decision).expect("decision reads");

    let output = run(
        &project,
        &["config", "set", "decision_types.dtest.prefix", "DTSX"],
    );
    assert_one_validation_outcome(&output);
    assert!(
        stderr(&output).contains("DTS-001"),
        "stderr: {}",
        stderr(&output)
    );
    assert_file_unchanged(&project, &before_config);
    assert_eq!(
        fs::read(&decision).expect("decision reads"),
        before_decision
    );
    assert!(!project.path().join("decisions/dtest").exists());
}

#[test]
fn should_reject_an_unresolvable_selector_without_writing() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = run(
        &project,
        &["config", "set", "document_types.widget.unknown", "1"],
    );
    assert_one_validation_outcome(&output);
    assert!(
        stderr(&output).contains("document_types.widget.unknown"),
        "stderr: {}",
        stderr(&output)
    );
    assert_file_unchanged(&project, &before);
}

#[test]
fn should_reject_zero_or_multiple_selectors_as_usage_errors() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    for arguments in [
        vec!["config", "set"],
        vec!["config", "set", "project_name"],
        vec!["config", "set", "project_name", "demo", "extra"],
    ] {
        let output = run(&project, &arguments);
        assert_eq!(output.status.code(), Some(2), "arguments: {arguments:?}");
        assert!(config_text(&project).contains("project_name: demo"));
    }
}
