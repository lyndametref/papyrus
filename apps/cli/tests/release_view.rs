//! Integration tests for `papyrus release view`.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use common::{
    TempProject, assert_contains_all, assert_shared_view_fields, assert_success, json_stdout, run,
    stdout, write_file,
};

const FULL_RELEASE: &str = include_str!("../../test-fixtures/release/full-release.md");

fn initialized() -> TempProject {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    project
}

#[test]
fn should_show_every_documented_release_field() {
    let project = initialized();
    write_file(&project, "backlog/releases/REL-001.md", FULL_RELEASE);

    let output = run(&project, &["release", "view", "REL-001"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_contains_all(
        &text,
        &[
            "REL-001: Full release",
            "Status: planned",
            "Description:",
            "A described release.",
            "Labels: alpha, beta",
            "References: REQ-002.002, TECH-032",
            "Created: 2026-12-01T10:00:00Z",
            "Updated: 2026-12-02T11:30:00Z",
        ],
    );
}

#[test]
fn should_view_an_archived_release_with_its_stored_status() {
    let project = initialized();
    write_file(
        &project,
        "backlog/releases/archive/REL-001.md",
        FULL_RELEASE,
    );

    let output = run(&project, &["release", "view", "REL-001"]);
    assert_success(&output);
    assert!(stdout(&output).contains("Status: planned"));
}

#[test]
fn should_render_the_full_release_as_json_values() {
    let project = initialized();
    write_file(&project, "backlog/releases/REL-001.md", FULL_RELEASE);

    let output = run(&project, &["release", "view", "REL-001", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(value["id"], "REL-001");
    assert_eq!(value["title"], "Full release");
    assert_eq!(value["status"], "planned");
    assert_eq!(value["description"], "A described release.");
    assert_shared_view_fields(&value);
}

#[test]
fn should_fail_with_exit_three_for_an_unknown_release() {
    let project = initialized();
    let output = run(&project, &["release", "view", "REL-404"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
}
