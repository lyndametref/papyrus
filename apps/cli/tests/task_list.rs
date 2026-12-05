//! Integration tests for `papyrus task list`.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use common::{
    TempProject, assert_contains_all, assert_success, json_stdout, run, stdout, write_file,
};

#[path = "../../test-fixtures/task/task_markdown.rs"]
mod task_markdown;

use task_markdown::task;

fn initialized() -> TempProject {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    project
}

fn write_task(project: &TempProject, id: &str, text: &str) {
    write_file(project, &format!("backlog/tasks/{id}.md"), text);
}

fn write_milestone(project: &TempProject, id: &str, release: &str) {
    write_file(
        project,
        &format!("backlog/milestones/{id}.md"),
        &format!("---\nid: {id}\ntitle: Milestone\nstatus: open\nrelease: {release}\n---\n"),
    );
}

fn write_at_assignee_task(project: &TempProject, milestone: Option<&str>) {
    write_task(
        project,
        "TASK-144",
        &task(
            "TASK-144",
            "At assignees",
            "In-Progress",
            milestone,
            &[],
            &["@alice"],
        ),
    );
}

fn listed_ids(output: &Output) -> Vec<String> {
    json_stdout(output)
        .as_array()
        .expect("task list json is an array")
        .iter()
        .map(|row| {
            row["id"]
                .as_str()
                .expect("task list row carries an id")
                .to_owned()
        })
        .collect()
}

fn filtered_ids(project: &TempProject, arguments: &[&str]) -> Vec<String> {
    let mut command = vec!["task", "list", "--json"];
    command.extend_from_slice(arguments);
    let output = run(project, &command);
    assert_success(&output);
    listed_ids(&output)
}

#[test]
fn should_list_one_plain_line_per_task_and_carry_the_same_tasks_in_json() {
    let project = initialized();
    write_task(
        &project,
        "TASK-001",
        &task(
            "TASK-001",
            "First task",
            "ToDo",
            None,
            &["alpha", "shared"],
            &[],
        ),
    );
    write_task(
        &project,
        "TASK-002",
        &task("TASK-002", "Second task", "Done", None, &[], &[]),
    );

    let plain = run(&project, &["task", "list"]);
    assert_success(&plain);
    let text = stdout(&plain);
    assert_eq!(text.lines().count(), 2);
    assert_contains_all(
        &text,
        &[
            "TASK-001: First task [alpha, shared]",
            "TASK-002: Second task",
        ],
    );

    let json = run(&project, &["task", "list", "--json"]);
    assert_success(&json);
    assert_eq!(listed_ids(&json), ["TASK-001", "TASK-002"]);
    assert_eq!(
        json_stdout(&json)[0]["labels"],
        serde_json::json!(["alpha", "shared"])
    );
}

fn write_filter_fixture(project: &TempProject) {
    write_milestone(project, "MS-001", "REL-001");
    write_milestone(project, "MS-002", "REL-002");
    write_task(
        project,
        "TASK-001",
        &task(
            "TASK-001",
            "Alpha work",
            "ToDo",
            Some("MS-001"),
            &["alpha"],
            &["@alice"],
        ),
    );
    write_task(
        project,
        "TASK-002",
        &task(
            "TASK-002",
            "Beta work",
            "Done",
            Some("MS-002"),
            &["beta"],
            &["@bob"],
        ),
    );
}

#[test]
fn should_restrict_results_by_status_milestone_and_release() {
    let project = initialized();
    write_filter_fixture(&project);

    assert_eq!(filtered_ids(&project, &["--status", "ToDo"]), ["TASK-001"]);
    assert_eq!(
        filtered_ids(&project, &["--milestone", "MS-001"]),
        ["TASK-001"]
    );
    assert_eq!(
        filtered_ids(&project, &["--release", "REL-001"]),
        ["TASK-001"]
    );
}

#[test]
fn should_restrict_results_by_label_assignee_and_free_text_and_combine_filters() {
    let project = initialized();
    write_filter_fixture(&project);

    assert_eq!(filtered_ids(&project, &["--label", "beta"]), ["TASK-002"]);
    assert_eq!(
        filtered_ids(&project, &["--assignee", "@alice"]),
        ["TASK-001"]
    );
    assert_eq!(filtered_ids(&project, &["Alpha"]), ["TASK-001"]);
    assert!(filtered_ids(&project, &["--milestone", "MS-001", "--label", "beta"]).is_empty());
}

#[test]
fn should_cap_the_rows_and_sort_by_the_named_field() {
    let project = initialized();
    for (id, title) in [
        ("TASK-001", "Delta"),
        ("TASK-002", "Alpha"),
        ("TASK-003", "Echo"),
        ("TASK-004", "Bravo"),
        ("TASK-005", "Charlie"),
    ] {
        write_task(&project, id, &task(id, title, "ToDo", None, &[], &[]));
    }

    let limited = run(&project, &["task", "list", "--limit", "2", "--json"]);
    assert_success(&limited);
    assert_eq!(listed_ids(&limited).len(), 2);

    let sorted = run(&project, &["task", "list", "--sort", "title", "--json"]);
    assert_success(&sorted);
    assert_eq!(
        listed_ids(&sorted),
        ["TASK-002", "TASK-004", "TASK-005", "TASK-001", "TASK-003"]
    );
}

#[test]
fn should_omit_created_and_updated_dates_from_list_rows() {
    let project = initialized();
    write_task(
        &project,
        "TASK-001",
        &task("TASK-001", "Dated task", "ToDo", None, &[], &[]),
    );

    let plain = run(&project, &["task", "list"]);
    assert_success(&plain);
    let text = stdout(&plain);
    assert!(!text.contains("Created"));
    assert!(!text.contains("Updated"));
    assert!(!text.contains("2026-12-01T10:00:00Z"));

    let json = run(&project, &["task", "list", "--json"]);
    assert_success(&json);
    let value = json_stdout(&json);
    assert!(value[0].get("created_date").is_none());
    assert!(value[0].get("updated_date").is_none());
}

#[test]
fn should_show_the_real_title_for_at_prefixed_assignees() {
    let project = initialized();
    write_at_assignee_task(&project, None);

    let output = run(&project, &["task", "list"]);
    assert_success(&output);
    assert!(stdout(&output).contains("TASK-144: At assignees"));
}

#[test]
fn should_include_at_prefixed_assignee_tasks_under_the_milestone_filter() {
    let project = initialized();
    write_milestone(&project, "MS-001", "REL-001");
    write_at_assignee_task(&project, Some("MS-001"));

    let all = run(&project, &["task", "list"]);
    assert_success(&all);
    assert!(stdout(&all).contains("TASK-144: At assignees"));

    let milestone = run(&project, &["task", "list", "--milestone", "MS-001"]);
    assert_success(&milestone);
    assert!(stdout(&milestone).contains("TASK-144: At assignees"));

    let assignee = run(
        &project,
        &["task", "list", "--assignee", "@alice", "--json"],
    );
    assert_success(&assignee);
    assert_eq!(listed_ids(&assignee), ["TASK-144"]);
}

#[test]
fn should_exclude_archived_tasks_from_the_list() {
    let project = initialized();
    write_task(
        &project,
        "TASK-001",
        &task("TASK-001", "Active", "ToDo", None, &[], &[]),
    );
    write_file(
        &project,
        "backlog/tasks/archive/TASK-002.md",
        &task("TASK-002", "Archived", "Done", None, &[], &[]),
    );

    let output = run(&project, &["task", "list"]);
    assert_success(&output);
    assert_eq!(stdout(&output).lines().count(), 1);
    assert!(!stdout(&output).contains("Archived"));
}

#[test]
fn should_reject_an_unknown_sort_field_as_a_usage_error() {
    let project = initialized();
    let output = run(&project, &["task", "list", "--sort", "bogus"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

fn write_task_atomically(project: &TempProject, id: &str, text: &str) {
    let folder = project.path().join("backlog/tasks");
    std::fs::create_dir_all(&folder).expect("task folder is created");
    let staged = folder.join(format!("{id}.md.staged"));
    std::fs::write(&staged, text).expect("staged task is written");
    std::fs::rename(&staged, folder.join(format!("{id}.md"))).expect("staged task is made visible");
}

fn wait_for_line(receiver: &Receiver<String>, needle: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero(), "watch output never showed {needle:?}");
        match receiver.recv_timeout(remaining.min(Duration::from_millis(200))) {
            Ok(line) if line.contains(needle) => return,
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                panic!("watch process ended before {needle:?} appeared")
            }
        }
    }
}

fn spawn_watch(project: &TempProject) -> (Child, Receiver<String>, thread::JoinHandle<()>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .arg("--dir")
        .arg(project.path())
        .args(["task", "list", "--watch"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("watch process starts");
    let stdout = child.stdout.take().expect("watch stdout is piped");
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    (child, receiver, reader)
}

#[test]
fn should_keep_the_list_open_and_show_a_task_created_while_watching() {
    let project = initialized();
    write_task(
        &project,
        "TASK-001",
        &task("TASK-001", "First task", "ToDo", None, &[], &[]),
    );

    let (mut child, receiver, reader) = spawn_watch(&project);
    wait_for_line(&receiver, "TASK-001: First task");

    write_task_atomically(
        &project,
        "TASK-002",
        &task("TASK-002", "Second task", "ToDo", None, &[], &[]),
    );
    wait_for_line(&receiver, "TASK-002: Second task");

    assert!(
        child
            .try_wait()
            .expect("watch status is readable")
            .is_none(),
        "the list must stay open after the refresh"
    );
    let _ = child.kill();
    let _ = child.wait();
    reader.join().expect("watch reader finishes");
}
