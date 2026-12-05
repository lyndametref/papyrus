//! Integration tests for rejecting an all-digit field key (TC-224).

// TASK-006: this binary uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use std::fs;

use common::{TempProject, assert_success, run};
use config_support::write_config;

const NUMERIC_KEY: &str = include_str!("../../test-fixtures/config/numeric-key.yml");

#[test]
fn should_reject_an_all_digit_field_key_strictly_and_list_tolerantly() {
    let project = TempProject::new();
    write_config(&project, NUMERIC_KEY);
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = run(&project, &["init", "demo"]);
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty(), "stdout: {output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("document_types.grouped.group.fields[1].key"),
        "stderr: {stderr}"
    );
    assert_eq!(
        stderr
            .lines()
            .filter(|line| line.starts_with("error:"))
            .count(),
        1,
        "one validation outcome expected: {stderr}"
    );
    assert_eq!(
        fs::read(project.config_path()).expect("configuration reads"),
        before,
        "no command work must run"
    );

    let list = run(&project, &["config", "list"]);
    assert_success(&list);
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(
        stdout.contains("document_types.grouped.group.fields[1].key: 1"),
        "stdout: {stdout}"
    );
}
