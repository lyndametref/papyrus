//! Integration tests for the unattended `papyrus init` path.

mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use common::TempProject;

fn run_at(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .arg("--dir")
        .arg(directory)
        .args(args)
        .output()
        .expect("papyrus binary runs")
}

fn run(project: &TempProject, args: &[&str]) -> Output {
    run_at(project.path(), args)
}

fn run_in(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .current_dir(directory)
        .env_remove("PAPYRUS_DIR")
        .args(args)
        .output()
        .expect("papyrus binary runs")
}

fn assert_success(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn config_text(project: &TempProject) -> String {
    fs::read_to_string(project.config_path()).expect("configuration file reads")
}

#[test]
fn should_initialize_an_empty_directory() {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    assert!(project.path().join("backlog/tasks").is_dir());
    assert!(project.path().join("backlog/milestones").is_dir());
    assert!(project.path().join("backlog/releases").is_dir());
    assert!(project.path().join("docs/audits").is_dir());
    assert!(project.path().join("decisions").is_dir());
    assert!(!project.path().join("backlog/archive").exists());
    assert!(config_text(&project).contains("project_name: demo"));
}

#[test]
fn should_create_an_absent_dir_target() {
    let parent = TempProject::new();
    let target = parent.path().join("nested/project");
    assert_success(&run_at(&target, &["init", "demo"]));
    assert!(target.join("papyrus.config.yml").is_file());
}

#[test]
fn should_write_every_seed_entry_without_a_terminal() {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    let text = config_text(&project);
    for slug in [
        "audit",
        "glossary",
        "nfr",
        "req",
        "tech-spec",
        "test-case",
        "ui-mockup",
        "release-reports",
        "request",
        "adr",
        "bdr",
    ] {
        assert!(text.contains(&format!("  {slug}:")), "missing {slug}");
    }
    assert!(text.contains("decision_directory: decisions/"));
}

#[test]
fn should_conflict_without_force_and_change_no_file() {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    let before = fs::read(project.config_path()).expect("configuration exists");
    let output = run(&project, &["init", "other"]);
    assert_eq!(output.status.code(), Some(4));
    assert_eq!(
        fs::read(project.config_path()).expect("configuration exists"),
        before
    );
}

#[test]
fn should_replace_an_invalid_configuration_with_force() {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    fs::write(project.config_path(), "widget:\n  kind: invalid\n")
        .expect("invalid configuration is written");
    assert_success(&run(&project, &["init", "other", "--force"]));
    let text = config_text(&project);
    assert!(text.contains("project_name: other"));
    assert!(!text.contains("widget:"));
}

#[test]
fn should_preserve_preexisting_files_in_a_non_empty_directory() {
    let project = TempProject::new();
    let notes = project.path().join("notes.txt");
    fs::write(&notes, "keep me").expect("preexisting file is written");
    assert_success(&run(&project, &["init", "demo"]));
    assert_eq!(fs::read_to_string(&notes).expect("notes read"), "keep me");
}

#[test]
fn should_write_utf8_yaml_without_binary_content() {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    let bytes = fs::read(project.config_path()).expect("configuration reads");
    std::str::from_utf8(&bytes).expect("configuration is UTF-8");
    assert!(!bytes.contains(&0));
}

#[test]
fn should_reject_an_unsanitizable_name_and_write_nothing() {
    let project = TempProject::new();
    let output = run(&project, &["init", "../escape"]);
    assert_eq!(output.status.code(), Some(4));
    assert!(!project.config_path().exists());
    assert!(!project.path().join("backlog").exists());
}

#[test]
fn should_use_the_current_directory_when_dir_is_absent() {
    let project = TempProject::new();
    assert_success(&run_in(project.path(), &["init", "demo"]));
    assert!(project.config_path().is_file());
}

#[test]
fn should_use_papyrus_dir_when_dir_is_absent() {
    let cwd = TempProject::new();
    let target = TempProject::new();
    let output = Command::new(env!("CARGO_BIN_EXE_papyrus"))
        .current_dir(cwd.path())
        .env("PAPYRUS_DIR", target.path())
        .args(["init", "demo"])
        .output()
        .expect("papyrus binary runs");
    assert_success(&output);
    assert!(target.config_path().is_file());
    assert!(!cwd.config_path().exists());
}

#[test]
fn should_not_create_an_absent_target_when_the_name_is_invalid() {
    let parent = TempProject::new();
    let target = parent.path().join("missing/project");
    let output = run_at(&target, &["init", "../escape"]);
    assert_eq!(output.status.code(), Some(4));
    assert!(!target.exists());
}

#[cfg(unix)]
#[test]
fn should_exit_1_without_a_partial_tree_when_a_root_escapes() {
    let project = TempProject::new();
    let outside = TempProject::new();
    std::os::unix::fs::symlink(outside.path(), project.path().join("backlog"))
        .expect("root symlink is created");
    let output = run(&project, &["init", "demo"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!outside.path().join("tasks").exists());
    assert!(!outside.path().join("milestones").exists());
    assert!(!project.config_path().exists());
    assert!(!project.path().join("docs").exists());
    assert!(!project.path().join("decisions").exists());
}

#[cfg(unix)]
#[test]
fn should_not_write_through_an_escaping_configuration_symlink() {
    let project = TempProject::new();
    let outside = TempProject::new();
    let outside_file = outside.path().join("target.yml");
    fs::write(&outside_file, "outside").expect("outside file is written");
    std::os::unix::fs::symlink(&outside_file, project.config_path())
        .expect("configuration symlink is created");
    let output = run(&project, &["init", "demo", "--force"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&outside_file).expect("outside file reads"),
        "outside"
    );
    assert!(!project.path().join("backlog").exists());
}
