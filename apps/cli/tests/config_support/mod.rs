//! Shared fixtures for the `config` CLI integration tests.

use std::fs;
use std::process::Output;

use crate::common::{TempProject, config_text, run};

/// The baseline configuration document written before each test body.
pub const BASE: &str = include_str!("../../../test-fixtures/config/base.yml");

/// A minimal `widget` document type used by the `config` write tests.
// TASK-008: used by the config set and unset targets only; remove once the
// fixtures are split per test target.
#[allow(dead_code)]
pub const WIDGET: &str = "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n";

/// Writes the baseline configuration followed by `body`.
pub fn write_config(project: &TempProject, body: &str) {
    fs::write(project.config_path(), format!("{BASE}{body}")).expect("configuration is written");
}

/// Runs `config set` with one selector and value.
// TASK-008: used by the config set targets only; remove once the fixtures are
// split per test target.
#[allow(dead_code)]
pub fn run_set(project: &TempProject, selector: &str, value: &str) -> Output {
    run(project, &["config", "set", selector, value])
}

/// Creates a temporary project holding the minimal `widget` configuration.
// TASK-008: used by the config set and unset targets only; remove once the
// fixtures are split per test target.
#[allow(dead_code)]
pub fn widget_project() -> TempProject {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    project
}

/// Asserts that a command failed with one validation outcome and exit code 4.
// TASK-008: used by the config set and unset targets only; remove once the
// fixtures are split per test target.
#[allow(dead_code)]
pub fn assert_validation_outcome(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(4), "{stderr}");
    assert_eq!(
        stderr
            .lines()
            .filter(|line| line.starts_with("error:"))
            .count(),
        1,
        "one validation outcome expected: {stderr}"
    );
}

/// Asserts that the configuration file still holds the captured bytes.
// TASK-008: used by the config set and unset targets only; remove once the
// fixtures are split per test target.
#[allow(dead_code)]
pub fn assert_file_unchanged(project: &TempProject, before: &[u8]) {
    assert_eq!(
        fs::read(project.config_path()).expect("configuration reads"),
        before
    );
}

/// Asserts that every unknown and untouched attribute survived a write.
// TASK-008: used by the config set and unset targets only; remove once the
// fixtures are split per test target.
#[allow(dead_code)]
pub fn assert_preserved_attributes(project: &TempProject) {
    let after = config_text(project);
    for expected in [
        "unknown_top: 1",
        "task_prefix: PROJ",
        "template: x",
        "prefix: FMT",
        "directory: formats/",
    ] {
        assert!(after.contains(expected), "missing {expected:?} in {after}");
    }
}

/// Asserts a selector-naming validation outcome and an unchanged file.
// TASK-008: used by the config set and unset targets only; remove once the
// fixtures are split per test target.
#[allow(dead_code)]
pub fn assert_selector_validation(
    project: &TempProject,
    before: &[u8],
    output: &Output,
    needle: &str,
) {
    assert_validation_outcome(output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(needle), "missing {needle:?} in {stderr}");
    assert_file_unchanged(project, before);
}
