//! Integration tests for `papyrus task view` and the task identifier shorthand.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{TempProject, assert_success, run};

const FULL_TASK: &str = include_str!("../../test-fixtures/task/full-task.md");

const DEPENDENCY_TASK: &str = "---
id: TASK-002
title: Dependency
status: ToDo
created_date: '2026-12-01T10:00:00Z'
updated_date: '2026-12-01T10:00:00Z'
---

## Description

A dependency.
";

const AT_TASK: &str = "---
id: TASK-144
title: At assignees
status: In-Progress
created_date: '2026-12-01T10:00:00Z'
updated_date: '2026-12-01T10:00:00Z'
labels:
  - ops
references:
  - REQ-001
assignee:
  - @alice
  - @bob
milestone: MS-001
blocked_by:
  - TASK-001
---

## Acceptance Criteria

- #1 retained
";

fn initialized() -> TempProject {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    project
}

fn write_file(project: &TempProject, relative: &str, contents: &str) {
    let path = project.path().join(relative);
    fs::create_dir_all(path.parent().expect("fixture has a parent"))
        .expect("fixture folder is created");
    fs::write(path, contents).expect("fixture file is written");
}

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn should_show_every_documented_task_field_and_match_the_shorthand() {
    let project = initialized();
    write_file(&project, "backlog/tasks/TASK-001.md", FULL_TASK);
    write_file(&project, "backlog/tasks/TASK-002.md", DEPENDENCY_TASK);

    let explicit = run(&project, &["task", "view", "TASK-001"]);
    let shorthand = run(&project, &["task", "TASK-001"]);

    assert_success(&explicit);
    assert_success(&shorthand);
    assert_eq!(explicit.stdout, shorthand.stdout);

    let text = stdout(&explicit);
    for expected in [
        "TASK-001: Full task",
        "Status: In-Progress",
        "Description:",
        "A described task.",
        "Acceptance criteria:",
        "1. first criterion",
        "2. second criterion",
        "Milestone: MS-001",
        "Assignees: @alice, @bob",
        "Labels: alpha, beta",
        "References: REQ-001, TECH-001",
        "Blocked by: TASK-002",
        "Created: 2026-12-01T10:00:00Z",
        "Updated: 2026-12-02T11:30:00Z",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text}");
    }
}

#[test]
fn should_reject_milestone_and_release_identifiers_as_view_shorthands() {
    let project = initialized();
    write_file(
        &project,
        "backlog/milestones/MS-001.md",
        "---\nid: MS-001\ntitle: Milestone\nstatus: open\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-01T10:00:00Z'\n---\n",
    );
    write_file(
        &project,
        "backlog/releases/REL-001.md",
        "---\nid: REL-001\ntitle: Release\nstatus: planned\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-01T10:00:00Z'\n---\n",
    );

    for arguments in [["milestone", "MS-001"], ["release", "REL-001"]] {
        let output = run(&project, &arguments);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn should_show_only_the_identifier_title_and_numbered_criteria_for_ac() {
    let project = initialized();
    write_file(&project, "backlog/tasks/TASK-001.md", FULL_TASK);

    let output = run(&project, &["task", "view", "TASK-001", "--ac"]);
    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "TASK-001: Full task\n1. first criterion\n2. second criterion\n"
    );

    let json = run(&project, &["task", "view", "TASK-001", "--ac", "--json"]);
    assert_success(&json);
    let value: serde_json::Value =
        serde_json::from_str(stdout(&json).trim()).expect("ac output is json");
    assert_eq!(
        value,
        serde_json::json!({
            "id": "TASK-001",
            "title": "Full task",
            "acceptance_criteria": ["first criterion", "second criterion"]
        })
    );
}

#[test]
fn should_show_blocked_by_and_the_numbered_criteria() {
    let project = initialized();
    write_file(&project, "backlog/tasks/TASK-001.md", FULL_TASK);
    write_file(&project, "backlog/tasks/TASK-002.md", DEPENDENCY_TASK);

    let output = run(&project, &["task", "view", "TASK-001"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("Blocked by: TASK-002"));
    assert!(text.contains("1. first criterion"));
    assert!(text.contains("2. second criterion"));
}

#[test]
fn should_parse_at_prefixed_assignees_and_retain_the_stored_metadata() {
    let project = initialized();
    write_file(&project, "backlog/tasks/TASK-144.md", AT_TASK);

    let output = run(&project, &["task", "view", "TASK-144"]);
    assert_success(&output);
    let text = stdout(&output);
    for expected in [
        "TASK-144: At assignees",
        "Status: In-Progress",
        "Assignees: @alice, @bob",
        "Milestone: MS-001",
        "Labels: ops",
        "Blocked by: TASK-001",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text}");
    }
}

#[test]
fn should_view_an_archived_task_with_its_stored_status() {
    let project = initialized();
    write_file(&project, "backlog/tasks/archive/TASK-001.md", FULL_TASK);

    let output = run(&project, &["task", "view", "TASK-001"]);
    assert_success(&output);
    assert!(stdout(&output).contains("Status: In-Progress"));
}

#[test]
fn should_fail_with_exit_three_for_an_unknown_task() {
    let project = initialized();
    let output = run(&project, &["task", "view", "TASK-404"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_fail_with_exit_two_when_the_shorthand_is_not_a_task_identifier() {
    let project = initialized();
    let output = run(&project, &["task", "MS-001"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_render_the_full_task_as_json_values() {
    let project = initialized();
    write_file(&project, "backlog/tasks/TASK-001.md", FULL_TASK);
    write_file(&project, "backlog/tasks/TASK-002.md", DEPENDENCY_TASK);

    let output = run(&project, &["task", "view", "TASK-001", "--json"]);
    assert_success(&output);
    let value: serde_json::Value =
        serde_json::from_str(stdout(&output).trim()).expect("full output is json");
    assert_eq!(value["id"], "TASK-001");
    assert_eq!(value["title"], "Full task");
    assert_eq!(value["status"], "In-Progress");
    assert_eq!(value["description"], "A described task.");
    assert_eq!(
        value["acceptance_criteria"],
        serde_json::json!(["first criterion", "second criterion"])
    );
    assert_eq!(value["assignee"], serde_json::json!(["@alice", "@bob"]));
    assert_eq!(value["blocked_by"], serde_json::json!(["TASK-002"]));
}
