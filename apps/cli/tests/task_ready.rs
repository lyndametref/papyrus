//! Integration tests for `papyrus task list --ready`.

// TASK-015: this target uses a subset of the shared CLI helpers in `tests/common`;
// remove once the helpers are split per test target.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{TempProject, filtered_ids, initialized, write_file};

#[path = "../../test-fixtures/task/task_markdown.rs"]
mod task_markdown;

use task_markdown::{task, task_with_dependencies};

const BASE: &str = include_str!("../../test-fixtures/config/base.yml");

fn write_task(project: &TempProject, id: &str, text: &str) {
    write_file(project, &format!("backlog/tasks/{id}.md"), text);
}

fn write_plain(project: &TempProject, id: &str, status: &str) {
    write_task(project, id, &task(id, id, status, None, &[], &[]));
}

fn write_dependent(
    project: &TempProject,
    id: &str,
    status: &str,
    blocked_by: &[&str],
    references: &[&str],
) {
    let text = task_with_dependencies(id, id, status, None, &[], blocked_by, references);
    write_task(project, id, &text);
}

fn write_labeled(project: &TempProject, id: &str, status: &str, label: &str, blocked_by: &[&str]) {
    let text = task_with_dependencies(id, id, status, None, &[label], blocked_by, &[]);
    write_task(project, id, &text);
}

#[test]
fn should_list_only_ready_tasks_and_ignore_references() {
    let project = initialized();
    write_plain(&project, "TASK-001", "Done");
    write_dependent(&project, "TASK-002", "ToDo", &["TASK-001"], &[]);
    write_dependent(&project, "TASK-003", "ToDo", &[], &["TASK-002"]);
    write_dependent(&project, "TASK-004", "ToDo", &["TASK-005"], &[]);
    write_plain(&project, "TASK-005", "ToDo");

    let ready = filtered_ids(&project, &["--ready"]);

    assert!(ready.contains(&"TASK-002".to_owned()), "ready: {ready:?}");
    assert!(ready.contains(&"TASK-003".to_owned()), "ready: {ready:?}");
    assert!(!ready.contains(&"TASK-004".to_owned()), "ready: {ready:?}");
    assert!(!ready.contains(&"TASK-001".to_owned()), "ready: {ready:?}");
}

#[test]
fn should_fail_closed_for_unusable_dependencies() {
    let project = initialized();
    write_dependent(&project, "TASK-001", "ToDo", &["TASK-MISSING"], &[]);
    write_dependent(&project, "TASK-002", "ToDo", &["MS-001"], &[]);
    write_dependent(&project, "TASK-003", "ToDo", &["TASK-003"], &[]);
    write_dependent(&project, "TASK-004", "ToDo", &["TASK-005"], &[]);
    write_dependent(&project, "TASK-005", "ToDo", &["TASK-004"], &[]);

    assert!(filtered_ids(&project, &["--ready"]).is_empty());
}

#[test]
fn should_fail_closed_for_a_cycle_that_contains_a_final_status_task() {
    let project = initialized();
    write_dependent(&project, "TASK-001", "Done", &["TASK-002"], &[]);
    write_dependent(&project, "TASK-002", "ToDo", &["TASK-001"], &[]);
    write_plain(&project, "TASK-003", "ToDo");

    assert_eq!(filtered_ids(&project, &["--ready"]), ["TASK-003"]);
}

fn custom_status_project() -> TempProject {
    let project = TempProject::new();
    let statuses = "statuses:\n  - name: ToDo\n    verb: todo\n  - name: In-Progress\n    verb: start\n  - name: Done\n    verb: done\n  - name: Delivered\n    verb: deliver\n";
    write_file(&project, "papyrus.config.yml", &format!("{BASE}{statuses}"));
    project
}

#[test]
fn should_use_the_last_status_and_resolve_an_archived_final_dependency() {
    let project = custom_status_project();
    write_dependent(&project, "TASK-001", "ToDo", &["TASK-002"], &[]);
    write_file(
        &project,
        "backlog/tasks/archive/TASK-002.md",
        &task("TASK-002", "Archived", "Delivered", None, &[], &[]),
    );
    write_dependent(&project, "TASK-003", "ToDo", &["TASK-004"], &[]);
    write_file(
        &project,
        "backlog/tasks/archive/TASK-004.md",
        &task("TASK-004", "Archived", "Done", None, &[], &[]),
    );
    let record = project.path().join("backlog/tasks/TASK-001.md");
    let before = fs::read(&record).expect("task record reads");

    let ready = filtered_ids(&project, &["--ready"]);

    assert!(ready.contains(&"TASK-001".to_owned()), "ready: {ready:?}");
    assert!(!ready.contains(&"TASK-003".to_owned()), "ready: {ready:?}");
    let after = fs::read(&record).expect("task record reads");
    assert_eq!(before, after, "readiness must not be stored on the record");
}

#[test]
fn should_combine_readiness_with_label_and_status_filters() {
    let project = initialized();
    write_labeled(&project, "TASK-001", "ToDo", "alpha", &[]);
    write_labeled(&project, "TASK-002", "ToDo", "beta", &[]);
    write_labeled(&project, "TASK-003", "In-Progress", "alpha", &["TASK-002"]);

    assert_eq!(
        filtered_ids(&project, &["--ready", "--label", "alpha"]),
        ["TASK-001"]
    );
    assert_eq!(
        filtered_ids(&project, &["--ready", "--status", "ToDo"]),
        ["TASK-001", "TASK-002"]
    );
}
