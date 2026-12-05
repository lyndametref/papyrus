//! Integration tests for folder relocation during `papyrus config set`.

#[allow(dead_code)]
mod common;
#[path = "config_support/mod.rs"]
mod config_support;

use std::fs;
use std::path::PathBuf;
use std::process::Output;

use common::{TempProject, assert_success, run, stderr};
use config_support::{WIDGET, assert_file_unchanged, assert_validation_outcome, write_config};

fn write_file(project: &TempProject, relative: &str, contents: &str) -> PathBuf {
    let path = project.path().join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("folder is created");
    }
    fs::write(&path, contents).expect("file is written");
    path
}

fn read_file(project: &TempProject, relative: &str) -> String {
    fs::read_to_string(project.path().join(relative)).expect("file reads")
}

fn set_widget_directory(project: &TempProject, value: &str) -> Output {
    run(
        project,
        &["config", "set", "document_types.widget.directory", value],
    )
}

#[test]
fn should_move_the_whole_type_folder_during_config_set() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    let record = "---\nid: WGT-001\n---\n# Record\n";
    write_file(&project, "docs/widgets/WGT-001-record.md", record);
    write_file(&project, "docs/widgets/notes/readme.md", "unmanaged");

    let output = set_widget_directory(&project, "drafts/");
    assert_success(&output);

    assert_eq!(read_file(&project, "docs/drafts/WGT-001-record.md"), record);
    assert_eq!(
        read_file(&project, "docs/drafts/notes/readme.md"),
        "unmanaged"
    );
    assert!(!project.path().join("docs/widgets").exists());
    let value = run(
        &project,
        &["config", "get", "document_types.widget.directory"],
    );
    assert_success(&value);
    assert_eq!(String::from_utf8_lossy(&value.stdout).trim(), "drafts/");
}

#[test]
fn should_move_the_backlog_folder_when_the_backlog_directory_changes() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    write_file(&project, "backlog/tasks/TASK-001-demo.md", "task");
    write_file(&project, "backlog/notes/readme.md", "note");

    let output = run(&project, &["config", "set", "backlog_directory", "work/"]);
    assert_success(&output);

    assert_eq!(read_file(&project, "work/tasks/TASK-001-demo.md"), "task");
    assert_eq!(read_file(&project, "work/notes/readme.md"), "note");
    assert!(!project.path().join("backlog").exists());
}

#[test]
fn should_report_a_conflict_and_leave_both_folders_and_configuration_unchanged() {
    let project = TempProject::new();
    write_config(&project, WIDGET);
    let source = write_file(&project, "docs/widgets/notes", "source");
    let destination = write_file(&project, "docs/drafts/notes", "destination");
    let before = fs::read(project.config_path()).expect("configuration reads");

    let output = set_widget_directory(&project, "drafts/");
    assert_validation_outcome(&output);
    assert!(
        stderr(&output).contains("conflict"),
        "stderr: {}",
        stderr(&output)
    );
    assert_file_unchanged(&project, &before);
    assert_eq!(fs::read_to_string(&source).expect("source reads"), "source");
    assert_eq!(
        fs::read_to_string(&destination).expect("destination reads"),
        "destination"
    );
}
