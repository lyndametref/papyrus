use std::fs;

use crate::model::Config;
use crate::test_support::{TestDir, demo_config};

use super::{OutputFormat, Task, TaskError, ViewMode};

const FULL_TASK: &str = include_str!("../../../../../test-fixtures/task/full-task.md");

fn parsed() -> Task {
    Task::parse(FULL_TASK).expect("full task fixture parses")
}

fn write_task(dir: &TestDir, relative: &str) {
    let path = dir.path().join(relative);
    fs::create_dir_all(path.parent().expect("task folder has a parent"))
        .expect("task folder is created");
    fs::write(path, FULL_TASK).expect("task fixture is written");
}

#[test]
fn should_parse_the_task_metadata() {
    let task = parsed();
    assert_eq!(task.id, "TASK-001");
    assert_eq!(task.title, "Full task");
    assert_eq!(task.status.as_deref(), Some("In-Progress"));
    assert_eq!(task.description.as_deref(), Some("A described task."));
    assert_eq!(task.milestone.as_deref(), Some("MS-001"));
    assert_eq!(task.assignees, ["@alice", "@bob"]);
    assert_eq!(task.labels, ["alpha", "beta"]);
    assert_eq!(task.references, ["REQ-001", "TECH-001"]);
    assert_eq!(task.blocked_by, ["TASK-002"]);
    assert_eq!(task.created_date.as_deref(), Some("2026-12-01T10:00:00Z"));
    assert_eq!(task.updated_date.as_deref(), Some("2026-12-02T11:30:00Z"));
}

#[test]
fn should_parse_only_the_numbered_criteria_in_the_acceptance_criteria_section() {
    let task = parsed();
    assert_eq!(task.criteria.len(), 2);
    assert_eq!(task.criteria[0].number, 1);
    assert_eq!(task.criteria[0].text, "first criterion");
    assert_eq!(task.criteria[1].number, 2);
    assert_eq!(task.criteria[1].text, "second criterion");
}

#[test]
fn should_parse_at_prefixed_assignees_without_defaulting() {
    let task = Task::parse(
        "---
id: TASK-144
title: Quoted
status: ToDo
created_date: '2026-12-01T10:00:00Z'
updated_date: '2026-12-01T10:00:00Z'
assignee:
  - @alice
  - @bob
---
",
    )
    .expect("at-prefixed assignees parse");
    assert_eq!(task.assignees, ["@alice", "@bob"]);
    assert_eq!(task.title, "Quoted");
}

#[test]
fn should_load_a_task_from_the_active_task_folder() {
    let dir = TestDir::new();
    write_task(&dir, "backlog/tasks/TASK-001.md");
    let task = Task::load(dir.path(), &demo_config(), "TASK-001").expect("active task loads");
    assert_eq!(task.id, "TASK-001");
}

#[test]
fn should_load_an_archived_task_when_no_active_task_exists() {
    let dir = TestDir::new();
    write_task(&dir, "backlog/tasks/archive/TASK-001.md");
    let task = Task::load(dir.path(), &demo_config(), "TASK-001").expect("archived task loads");
    assert_eq!(task.id, "TASK-001");
}

#[test]
fn should_report_not_found_for_an_absent_task() {
    let dir = TestDir::new();
    let error = Task::load(dir.path(), &demo_config(), "TASK-404").expect_err("absent task");
    assert!(matches!(&error, TaskError::NotFound(id) if id == "TASK-404"));
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn should_not_load_a_path_that_is_not_a_task_identifier() {
    let dir = TestDir::new();
    fs::write(dir.path().join("ESCAPE.md"), FULL_TASK).expect("outside file is written");
    let error = Task::load(dir.path(), &demo_config(), "../ESCAPE").expect_err("not an identifier");
    assert!(matches!(&error, TaskError::NotFound(id) if id == "../ESCAPE"));
}

#[test]
fn should_render_the_full_task_as_plain_text() {
    let rendered = parsed()
        .render(ViewMode::Full, OutputFormat::PlainText)
        .expect("plain text renders");
    assert_eq!(
        rendered,
        "TASK-001: Full task
Status: In-Progress
Description:
A described task.
Acceptance criteria:
1. first criterion
2. second criterion
Milestone: MS-001
Assignees: @alice, @bob
Labels: alpha, beta
References: REQ-001, TECH-001
Blocked by: TASK-002
Created: 2026-12-01T10:00:00Z
Updated: 2026-12-02T11:30:00Z"
    );
}

#[test]
fn should_render_the_full_task_as_json_values() {
    let rendered = parsed()
        .render(ViewMode::Full, OutputFormat::Json)
        .expect("json renders");
    let value: serde_json::Value = serde_json::from_str(&rendered).expect("output is json");
    assert_eq!(
        value,
        serde_json::json!({
            "id": "TASK-001",
            "title": "Full task",
            "status": "In-Progress",
            "description": "A described task.",
            "acceptance_criteria": ["first criterion", "second criterion"],
            "milestone": "MS-001",
            "assignee": ["@alice", "@bob"],
            "labels": ["alpha", "beta"],
            "references": ["REQ-001", "TECH-001"],
            "blocked_by": ["TASK-002"],
            "created_date": "2026-12-01T10:00:00Z",
            "updated_date": "2026-12-02T11:30:00Z"
        })
    );
}

#[test]
fn should_render_only_the_identifier_title_and_criteria_for_the_ac_projection() {
    let rendered = parsed()
        .render(ViewMode::AcceptanceCriteria, OutputFormat::PlainText)
        .expect("ac plain text renders");
    assert_eq!(
        rendered,
        "TASK-001: Full task
1. first criterion
2. second criterion"
    );
}

#[test]
fn should_render_only_id_title_and_criteria_for_the_ac_json_projection() {
    let rendered = parsed()
        .render(ViewMode::AcceptanceCriteria, OutputFormat::Json)
        .expect("ac json renders");
    let value: serde_json::Value = serde_json::from_str(&rendered).expect("output is json");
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
fn should_use_the_configured_backlog_directory_when_loading() {
    let dir = TestDir::new();
    write_task(&dir, "work/tasks/TASK-001.md");
    let mut config: Config = demo_config();
    config.backlog_directory = "work/".to_owned();
    let task =
        Task::load(dir.path(), &config, "TASK-001").expect("task loads from the configured folder");
    assert_eq!(task.id, "TASK-001");
}
