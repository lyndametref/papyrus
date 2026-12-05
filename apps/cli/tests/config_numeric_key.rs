//! Integration tests for rejecting an all-digit field key (TC-224).

// TASK-006: this binary uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use std::fs;

use common::{TempProject, assert_success, run};
use config_support::{assert_selector_validation, write_config};

const NUMERIC_KEY: &str = include_str!("../../test-fixtures/config/numeric-key.yml");

#[test]
fn should_reject_an_all_digit_field_key_strictly_and_list_tolerantly() {
    let project = TempProject::new();
    write_config(&project, NUMERIC_KEY);
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = run(&project, &["init", "demo"]);
    assert!(output.stdout.is_empty(), "stdout: {output:?}");
    assert_selector_validation(
        &project,
        &before,
        &output,
        "document_types.grouped.group.fields[1].key",
    );

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(
        stdout.contains("document_types.grouped.group.fields[1].key: 1"),
        "stdout: {stdout}"
    );
}
