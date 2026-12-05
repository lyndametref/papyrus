//! Integration tests for `papyrus milestone list`.

// TASK-016: this binary uses a subset of the shared CLI test helpers in
// `tests/common`; remove once the helpers are split per test target.
#[allow(dead_code)]
mod common;

use common::{
    TempProject, assert_contains_all, assert_success, initialized, json_stdout, listed_ids, run,
    stdout, write_file,
};

// TASK-016: this target uses only the dependency fixture builder; remove once
// the fixtures are split per test target.
#[allow(dead_code)]
#[path = "../../test-fixtures/task/task_markdown.rs"]
mod task_markdown;

use task_markdown::task_with_dependencies;

fn write_milestone(project: &TempProject, id: &str, title: &str, status: &str, labels: &[&str]) {
    let mut text = format!(
        "---\nid: {id}\ntitle: \"{title}\"\nstatus: {status}\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T11:30:00Z'\n"
    );
    if !labels.is_empty() {
        text.push_str("labels:\n");
        for label in labels {
            text.push_str(&format!("  - {label}\n"));
        }
    }
    text.push_str("implement:\n  - REQ-002.008\n---\n\n## Description\n\nA milestone.\n");
    write_file(project, &format!("backlog/milestones/{id}.md"), &text);
}

fn write_archived_milestone(project: &TempProject, id: &str) {
    write_file(
        project,
        &format!("backlog/milestones/archive/{id}.md"),
        &format!(
            "---\nid: {id}\ntitle: \"Archived milestone\"\nstatus: open\n---\n\n## Description\n\nA milestone.\n"
        ),
    );
}

fn write_task(
    project: &TempProject,
    id: &str,
    status: &str,
    milestone: Option<&str>,
    blocked_by: &[&str],
    references: &[&str],
) {
    let text = task_with_dependencies(id, id, status, milestone, &[], blocked_by, references);
    write_file(project, &format!("backlog/tasks/{id}.md"), &text);
}

fn ready_ids(project: &TempProject) -> Vec<String> {
    let output = run(project, &["milestone", "list", "--ready", "--json"]);
    assert_success(&output);
    listed_ids(&output)
}

#[test]
fn should_list_open_and_closed_milestones_without_archived_rows_dates_or_implement() {
    let project = initialized();
    write_archived_milestone(&project, "MS-006");
    write_milestone(
        &project,
        "MS-007",
        "Open milestone",
        "open",
        &["alpha", "beta"],
    );
    write_milestone(&project, "MS-008", "Closed milestone", "closed", &["gamma"]);

    let plain = run(&project, &["milestone", "list"]);
    assert_success(&plain);
    let text = stdout(&plain);
    assert_eq!(text.lines().count(), 2);
    assert_contains_all(
        &text,
        &[
            "MS-007: Open milestone [alpha, beta]",
            "MS-008: Closed milestone [gamma]",
        ],
    );
    assert!(!text.contains("MS-006"));
    assert!(!text.contains("Created"));
    assert!(!text.contains("Updated"));
    assert!(!text.contains("2026-12-01T10:00:00Z"));
    assert!(!text.contains("Implement"));

    let json = run(&project, &["milestone", "list", "--json"]);
    assert_success(&json);
    let value = json_stdout(&json);
    assert_eq!(listed_ids(&json), ["MS-007", "MS-008"]);
    assert_eq!(value[0]["labels"], serde_json::json!(["alpha", "beta"]));
    assert!(value[0].get("created_date").is_none());
    assert!(value[0].get("updated_date").is_none());
    assert!(value[0].get("implement").is_none());
}

#[test]
fn should_list_a_milestone_whose_remaining_blockers_are_in_the_same_milestone() {
    let project = initialized();
    write_milestone(&project, "MS-001", "Same milestone", "open", &[]);
    write_milestone(&project, "MS-002", "Outside blocker", "open", &[]);
    write_milestone(&project, "MS-003", "Empty", "open", &[]);
    write_milestone(&project, "MS-004", "Closed", "closed", &[]);
    write_archived_milestone(&project, "MS-005");

    write_task(
        &project,
        "TASK-001",
        "ToDo",
        Some("MS-001"),
        &["TASK-002"],
        &[],
    );
    write_task(&project, "TASK-002", "ToDo", Some("MS-001"), &[], &[]);
    write_task(
        &project,
        "TASK-003",
        "ToDo",
        Some("MS-002"),
        &["TASK-004"],
        &[],
    );
    write_task(&project, "TASK-004", "ToDo", Some("MS-004"), &[], &[]);
    write_task(&project, "TASK-005", "ToDo", Some("MS-005"), &[], &[]);

    assert_eq!(ready_ids(&project), ["MS-001"]);
}

#[test]
fn should_exclude_an_open_milestone_whose_tasks_are_all_final() {
    let project = initialized();
    write_milestone(&project, "MS-001", "All final", "open", &[]);
    write_milestone(&project, "MS-002", "Ready", "open", &[]);
    write_task(&project, "TASK-001", "Done", Some("MS-001"), &[], &[]);
    write_task(&project, "TASK-002", "ToDo", Some("MS-002"), &[], &[]);

    assert_eq!(ready_ids(&project), ["MS-002"]);
}

fn write_todo(project: &TempProject, id: &str, milestone: Option<&str>, blocked_by: &[&str]) {
    write_task(project, id, "ToDo", milestone, blocked_by, &[]);
}

fn write_invalid_dependency_fixture(project: &TempProject) {
    for (id, title) in [
        ("MS-001", "Missing"),
        ("MS-002", "Non-task"),
        ("MS-003", "Self"),
        ("MS-004", "Reference only"),
        ("MS-005", "Cycle"),
    ] {
        write_milestone(project, id, title, "open", &[]);
    }
    write_todo(project, "TASK-001", Some("MS-001"), &["TASK-MISSING"]);
    write_todo(project, "TASK-002", Some("MS-002"), &["MS-003"]);
    write_todo(project, "TASK-003", Some("MS-003"), &["TASK-003"]);
    write_task(
        project,
        "TASK-004",
        "ToDo",
        Some("MS-004"),
        &[],
        &["TASK-005"],
    );
    write_todo(project, "TASK-005", None, &[]);
    write_todo(project, "TASK-006", Some("MS-005"), &["TASK-007"]);
    write_todo(project, "TASK-007", Some("MS-005"), &["TASK-006"]);
}

#[test]
fn should_fail_closed_for_invalid_blocked_by_values_and_ignore_references() {
    let project = initialized();
    write_invalid_dependency_fixture(&project);

    assert_eq!(ready_ids(&project), ["MS-004"]);
}
