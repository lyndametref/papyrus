use std::fs;

use crate::backlog::record::RecordError;
use crate::model::Config;
use crate::test_support::{TestDir, assert_json, demo_config};

use super::{FilterField, OutputFormat, SortField, Task, TaskListOptions, ViewMode};

#[path = "../../../../../test-fixtures/task/task_markdown.rs"]
mod task_markdown;

use task_markdown::task as list_task;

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
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "TASK-404"));
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn should_not_load_a_path_that_is_not_a_task_identifier() {
    let dir = TestDir::new();
    fs::write(dir.path().join("ESCAPE.md"), FULL_TASK).expect("outside file is written");
    let error = Task::load(dir.path(), &demo_config(), "../ESCAPE").expect_err("not an identifier");
    assert!(matches!(&error, RecordError::NotFound { id, .. } if id == "../ESCAPE"));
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
    assert_json(
        parsed().render(ViewMode::Full, OutputFormat::Json),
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
        }),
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
    assert_json(
        parsed().render(ViewMode::AcceptanceCriteria, OutputFormat::Json),
        serde_json::json!({
            "id": "TASK-001",
            "title": "Full task",
            "acceptance_criteria": ["first criterion", "second criterion"]
        }),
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

fn write_named(dir: &TestDir, folder: &str, id: &str, text: &str) {
    let path = dir
        .path()
        .join("backlog")
        .join(folder)
        .join(format!("{id}.md"));
    fs::create_dir_all(path.parent().expect("record folder has a parent"))
        .expect("record folder is created");
    fs::write(path, text).expect("record fixture is written");
}

fn write_milestone(dir: &TestDir, id: &str, release: &str) {
    write_named(
        dir,
        "milestones",
        id,
        &format!("---\nid: {id}\ntitle: Milestone\nstatus: open\nrelease: {release}\n---\n"),
    );
}

fn listed_ids(tasks: &[Task]) -> Vec<&str> {
    tasks.iter().map(|task| task.id.as_str()).collect()
}

#[test]
fn should_list_only_active_tasks_when_loading_the_task_list() {
    let dir = TestDir::new();
    write_named(
        &dir,
        "tasks",
        "TASK-001",
        &list_task("TASK-001", "Active", "ToDo", None, &[], &[]),
    );
    write_named(
        &dir,
        "tasks/archive",
        "TASK-002",
        &list_task("TASK-002", "Archived", "Done", None, &[], &[]),
    );

    let tasks = Task::list(dir.path(), &demo_config(), &TaskListOptions::default())
        .expect("task list loads");

    assert_eq!(listed_ids(&tasks), ["TASK-001"]);
}

fn write_filter_fixture(dir: &TestDir) {
    write_named(
        dir,
        "tasks",
        "TASK-001",
        &list_task(
            "TASK-001",
            "Alpha task",
            "ToDo",
            Some("MS-001"),
            &["alpha"],
            &["@alice"],
        ),
    );
    write_named(
        dir,
        "tasks",
        "TASK-002",
        &list_task(
            "TASK-002",
            "Beta task",
            "Done",
            Some("MS-002"),
            &["beta"],
            &["@bob"],
        ),
    );
    write_named(
        dir,
        "tasks",
        "TASK-003",
        &list_task("TASK-003", "Gamma task", "ToDo", None, &["alpha"], &[]),
    );
}

fn filtered_ids(dir: &TestDir, options: TaskListOptions) -> Vec<String> {
    Task::list(dir.path(), &demo_config(), &options)
        .expect("task list loads")
        .iter()
        .map(|task| task.id.clone())
        .collect()
}

#[test]
fn should_restrict_the_task_list_by_status_milestone_and_label() {
    let dir = TestDir::new();
    write_filter_fixture(&dir);

    assert_eq!(
        filtered_ids(
            &dir,
            TaskListOptions::default().with_filter(FilterField::Status, "ToDo"),
        ),
        ["TASK-001", "TASK-003"]
    );
    assert_eq!(
        filtered_ids(
            &dir,
            TaskListOptions::default().with_filter(FilterField::Milestone, "MS-001"),
        ),
        ["TASK-001"]
    );
    assert_eq!(
        filtered_ids(
            &dir,
            TaskListOptions::default().with_filter(FilterField::Label, "alpha"),
        ),
        ["TASK-001", "TASK-003"]
    );
}

#[test]
fn should_restrict_the_task_list_by_assignee_and_text_and_combine_filters() {
    let dir = TestDir::new();
    write_filter_fixture(&dir);

    assert_eq!(
        filtered_ids(
            &dir,
            TaskListOptions::default().with_filter(FilterField::Assignee, "@bob"),
        ),
        ["TASK-002"]
    );
    assert_eq!(
        filtered_ids(
            &dir,
            TaskListOptions::default().with_filter(FilterField::Text, "beta"),
        ),
        ["TASK-002"]
    );
    assert!(
        filtered_ids(
            &dir,
            TaskListOptions::default()
                .with_filter(FilterField::Status, "ToDo")
                .with_filter(FilterField::Label, "beta"),
        )
        .is_empty()
    );
}

#[test]
fn should_resolve_a_release_filter_through_its_milestones() {
    let dir = TestDir::new();
    write_milestone(&dir, "MS-001", "REL-001");
    write_milestone(&dir, "MS-002", "REL-002");
    write_named(
        &dir,
        "tasks",
        "TASK-001",
        &list_task("TASK-001", "Released", "ToDo", Some("MS-001"), &[], &[]),
    );
    write_named(
        &dir,
        "tasks",
        "TASK-002",
        &list_task("TASK-002", "Other", "ToDo", Some("MS-002"), &[], &[]),
    );
    write_named(
        &dir,
        "tasks",
        "TASK-003",
        &list_task("TASK-003", "Unassigned", "ToDo", None, &[], &[]),
    );

    let tasks = Task::list(
        dir.path(),
        &demo_config(),
        &TaskListOptions::default().with_filter(FilterField::Release, "REL-001"),
    )
    .expect("task list loads");

    assert_eq!(listed_ids(&tasks), ["TASK-001"]);
}

fn write_sort_fixture(dir: &TestDir) {
    for (id, title, status, milestone) in [
        ("TASK-001", "Delta", "ToDo", "MS-002"),
        ("TASK-002", "Alpha", "Done", "MS-001"),
        ("TASK-003", "Echo", "ToDo", "MS-001"),
        ("TASK-004", "Bravo", "Done", "MS-002"),
        ("TASK-005", "Charlie", "ToDo", "MS-001"),
    ] {
        write_named(
            dir,
            "tasks",
            id,
            &list_task(id, title, status, Some(milestone), &[], &[]),
        );
    }
}

#[test]
fn should_sort_the_task_list_rows_by_the_named_field() {
    let dir = TestDir::new();
    write_sort_fixture(&dir);

    for (field, expected) in [
        (
            SortField::Title,
            ["TASK-002", "TASK-004", "TASK-005", "TASK-001", "TASK-003"],
        ),
        (
            SortField::Status,
            ["TASK-002", "TASK-004", "TASK-001", "TASK-003", "TASK-005"],
        ),
        (
            SortField::Milestone,
            ["TASK-002", "TASK-003", "TASK-005", "TASK-001", "TASK-004"],
        ),
    ] {
        let sorted = Task::list(
            dir.path(),
            &demo_config(),
            &TaskListOptions::default().with_sort(field),
        )
        .expect("task list loads");
        assert_eq!(listed_ids(&sorted), expected);
    }
}

#[test]
fn should_limit_the_task_list_rows() {
    let dir = TestDir::new();
    write_sort_fixture(&dir);

    let limited = Task::list(
        dir.path(),
        &demo_config(),
        &TaskListOptions::default().with_limit(2),
    )
    .expect("task list loads");

    assert_eq!(listed_ids(&limited), ["TASK-001", "TASK-002"]);
}
