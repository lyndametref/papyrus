//! Integration tests for `papyrus config list` and `papyrus config get`.

// TASK-004: this binary uses a subset of the shared CLI test helpers in
// `tests/common`; the configuration fixtures live in `apps/test-fixtures/config/`.
// Remove this allowance once every shared helper is exercised from this binary
// or the helpers are split per test target.
#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{TempProject, assert_success, run};
use config_support::write_config;

const DEFAULT_LEAVES: &str = include_str!("../../test-fixtures/config/default-leaves.txt");
const UNKNOWN_KIND: &str = include_str!("../../test-fixtures/config/unknown-kind.yml");
const GROUPED: &str = "\
document_types:
  grouped:
    model: grouped-record
    prefix: GRP
    directory: grouped/
    group:
      fields:
        - key: title
          heading: Title
          kind: text
        - key: subtitle
          heading: Subtitle
          kind: text
    member:
      fields:
        - key: body
          heading: Body
          kind: multiline
decision_types:
  adr:
    prefix: ADR
    directory: adr
";

fn path_text(path: &Path) -> &str {
    path.to_str().expect("path is UTF-8")
}

#[test]
fn should_list_global_and_document_type_defaults() {
    let project = TempProject::new();
    write_config(
        &project,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let output = run(&project, &["config", "list"]);
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut expected: Vec<String> = DEFAULT_LEAVES.lines().map(str::to_owned).collect();
    expected.extend([
        "document_types.widget.record_name: Widget".to_owned(),
        "document_types.widget.plural: Widgets".to_owned(),
        "document_types.widget.fields[content].key: content".to_owned(),
        "document_types.widget.fields[content].kind: multiline".to_owned(),
        "document_types.widget.fields[content].required: false".to_owned(),
    ]);
    for expected in &expected {
        assert!(
            stdout.contains(expected.as_str()),
            "missing {expected:?} in {stdout}"
        );
    }
    assert!(!stdout.contains("Audit"), "Seed value leaked into {stdout}");
}

#[test]
fn should_print_json_when_the_global_flag_is_set() {
    let project = TempProject::new();
    write_config(
        &project,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let output = run(&project, &["--json", "config", "list"]);
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.trim_start().starts_with('['), "stdout: {stdout}");
    assert!(
        stdout.contains(r#""path":"project_name""#),
        "stdout: {stdout}"
    );
}

#[test]
fn should_tolerate_an_invalid_field_kind() {
    let project = TempProject::new();
    write_config(&project, UNKNOWN_KIND);
    let output = run(&project, &["config", "list"]);
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("document_types.widget.fields[description].kind: paragraph"),
        "stdout: {stdout}"
    );
}

#[test]
fn should_fail_with_a_runtime_error_when_the_configuration_is_missing() {
    let project = TempProject::new();
    let output = run(&project, &["config", "list"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("papyrus init"), "stderr: {stderr}");
}

#[test]
fn should_reject_a_configuration_path_outside_the_project() {
    let project = TempProject::new();
    let outside = TempProject::new();
    write_config(&outside, "");
    let output = run(
        &project,
        &[
            "--config",
            path_text(&outside.config_path()),
            "config",
            "list",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("outside the project"), "stderr: {stderr}");
}

#[cfg(unix)]
#[test]
fn should_reject_a_configuration_symlink_that_escapes_the_project() {
    let project = TempProject::new();
    let outside = TempProject::new();
    write_config(&outside, "");
    std::os::unix::fs::symlink(outside.config_path(), project.config_path())
        .expect("configuration symlink is created");
    let output = run(&project, &["config", "list"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("outside the project"), "stderr: {stderr}");
}

#[test]
fn should_warn_once_for_an_unknown_entry_attribute() {
    let project = TempProject::new();
    write_config(
        &project,
        "document_types:\n  bundle:\n    prefix: BND\n    directory: bundles/\n    template: x\n",
    );
    let output = run(&project, &["config", "list"]);
    assert_success(&output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let warning = "warning: unknown attribute document_types.bundle.template";
    assert_eq!(stderr.matches(warning).count(), 1, "stderr: {stderr}");
}

#[test]
fn should_show_help_and_version_without_a_configuration() {
    let project = TempProject::new();
    for (argument, expected) in [
        ("--help", "Usage"),
        ("--version", env!("CARGO_PKG_VERSION")),
    ] {
        let output = run(&project, &[argument]);
        assert_success(&output);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains(expected), "{argument} stdout: {stdout}");
        assert!(!project.config_path().exists());
    }
}

#[test]
fn should_reject_non_utf8_configuration_as_a_parse_error() {
    let project = TempProject::new();
    fs::write(project.config_path(), b"project_name: \xff\n").expect("configuration is written");
    let output = run(&project, &["config", "list"]);
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr).to_lowercase();
    assert!(stderr.contains("utf-8"), "stderr: {stderr}");
}

#[test]
fn should_not_write_the_configuration() {
    let project = TempProject::new();
    write_config(
        &project,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let before = fs::read(project.config_path()).expect("configuration reads");
    let output = run(&project, &["config", "list"]);
    assert_success(&output);
    let after = fs::read(project.config_path()).expect("configuration reads");
    assert_eq!(before, after);
}

#[test]
fn should_resolve_the_configuration_from_papyrus_config() {
    let project = TempProject::new();
    let cwd = TempProject::new();
    write_config(
        &project,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .current_dir(cwd.path())
        .env("PAPYRUS_DIR", project.path())
        .env("PAPYRUS_CONFIG", path_text(&project.config_path()))
        .args(["config", "list"])
        .output()
        .expect("papyrus binary runs");
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("document_types.widget.prefix: WGT"));
}

#[test]
fn should_prefer_dir_over_papyrus_dir() {
    let chosen = TempProject::new();
    let ignored = TempProject::new();
    write_config(
        &chosen,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    write_config(
        &ignored,
        "document_types:\n  widget:\n    prefix: IGN\n    directory: ignored/\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .arg("--dir")
        .arg(chosen.path())
        .env("PAPYRUS_DIR", ignored.path())
        .env_remove("PAPYRUS_CONFIG")
        .args(["config", "list"])
        .output()
        .expect("papyrus binary runs");
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("document_types.widget.prefix: WGT"),
        "stdout: {stdout}"
    );
    assert!(!stdout.contains("IGN"), "stdout: {stdout}");
}

#[test]
fn should_resolve_the_configuration_from_the_current_directory() {
    let project = TempProject::new();
    write_config(
        &project,
        "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .current_dir(project.path())
        .env_remove("PAPYRUS_DIR")
        .env_remove("PAPYRUS_CONFIG")
        .args(["config", "list"])
        .output()
        .expect("papyrus binary runs");
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("document_types.widget.prefix: WGT"));
}

#[test]
fn should_list_grouped_record_role_field_selectors() {
    let project = TempProject::new();
    write_config(&project, GROUPED);
    let output = run(&project, &["config", "list"]);
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "document_types.grouped.group.fields[title].key: title",
        "document_types.grouped.group.fields[title].heading: Title",
        "document_types.grouped.group.fields[title].kind: text",
        "document_types.grouped.member.fields[body].key: body",
        "document_types.grouped.member.fields[body].heading: Body",
        "document_types.grouped.member.fields[body].kind: multiline",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in {stdout}"
        );
    }
}

#[test]
fn should_get_global_task_document_and_decision_leaves() {
    let project = TempProject::new();
    write_config(&project, GROUPED);
    for (selector, expected) in [
        ("project_name", "demo"),
        ("statuses[1].name", "In-Progress"),
        ("document_types.grouped.prefix", "GRP"),
        (
            "document_types.grouped.group.fields[title].heading",
            "Title",
        ),
        ("document_types.grouped.member.fields[body].heading", "Body"),
        ("decision_types.adr.prefix", "ADR"),
        ("decision_types.adr.directory", "adr"),
    ] {
        let output = run(&project, &["config", "get", selector]);
        assert_success(&output);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            expected,
            "selector {selector}"
        );
    }
}

#[test]
fn should_get_the_same_heading_by_field_key_and_by_index() {
    let project = TempProject::new();
    write_config(&project, GROUPED);
    let keyed = run(
        &project,
        &[
            "config",
            "get",
            "document_types.grouped.group.fields[title].heading",
        ],
    );
    let indexed = run(
        &project,
        &[
            "config",
            "get",
            "document_types.grouped.group.fields[0].heading",
        ],
    );
    assert_success(&keyed);
    assert_success(&indexed);
    assert_eq!(
        String::from_utf8_lossy(&keyed.stdout),
        String::from_utf8_lossy(&indexed.stdout)
    );
    assert_eq!(String::from_utf8_lossy(&keyed.stdout).trim(), "Title");
}

#[test]
fn should_get_the_selected_value_as_json() {
    let project = TempProject::new();
    write_config(&project, GROUPED);
    let output = run(
        &project,
        &["--json", "config", "get", "document_types.grouped.prefix"],
    );
    assert_success(&output);
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "\"GRP\"");
}

#[test]
fn should_reject_an_unresolvable_selector_with_exit_four_and_no_value() {
    let project = TempProject::new();
    write_config(&project, GROUPED);
    for selector in [
        "document_types.grouped.member.fields[unknown].heading",
        "document_types.grouped.group.fields[9].required",
    ] {
        let output = run(&project, &["config", "get", selector]);
        assert_eq!(output.status.code(), Some(4), "selector {selector}");
        assert!(output.stdout.is_empty(), "stdout: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(selector),
            "stderr does not name {selector:?}: {stderr}"
        );
    }
}

#[test]
fn should_reject_zero_or_multiple_selectors_as_usage_errors() {
    let project = TempProject::new();
    write_config(&project, GROUPED);
    for arguments in [
        vec!["config", "get"],
        vec!["config", "get", "project_name", "project_name"],
    ] {
        let output = run(&project, &arguments);
        assert_eq!(output.status.code(), Some(2), "arguments: {arguments:?}");
    }
}
