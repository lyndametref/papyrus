//! Integration tests for `papyrus milestone view`.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use common::{
    TempProject, assert_contains_all, assert_shared_view_fields, assert_success, json_stdout, run,
    stdout, write_file,
};

const FULL_MILESTONE: &str = include_str!("../../test-fixtures/milestone/full-milestone.md");

fn initialized() -> TempProject {
    let project = TempProject::new();
    assert_success(&run(&project, &["init", "demo"]));
    project
}

#[test]
fn should_show_every_documented_field_including_implement_and_criteria() {
    let project = initialized();
    write_file(&project, "backlog/milestones/MS-001.md", FULL_MILESTONE);

    let output = run(&project, &["milestone", "view", "MS-001"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_contains_all(
        &text,
        &[
            "MS-001: Full milestone",
            "Status: open",
            "Description:",
            "A described milestone.",
            "Acceptance criteria:",
            "1. first criterion",
            "2. second criterion",
            "Release: REL-001",
            "Implement: REQ-002.008, ADR-001",
            "Labels: alpha, beta",
            "References: REQ-002.002, TECH-032",
            "Created: 2026-12-01T10:00:00Z",
            "Updated: 2026-12-02T11:30:00Z",
        ],
    );
}

#[test]
fn should_show_only_identifier_title_and_numbered_criteria_for_ac() {
    let project = initialized();
    write_file(&project, "backlog/milestones/MS-001.md", FULL_MILESTONE);

    let output = run(&project, &["milestone", "view", "MS-001", "--ac"]);
    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "MS-001: Full milestone\n1. first criterion\n2. second criterion\n"
    );

    let json = run(&project, &["milestone", "view", "MS-001", "--ac", "--json"]);
    assert_success(&json);
    let value = json_stdout(&json);
    assert_eq!(
        value,
        serde_json::json!({
            "id": "MS-001",
            "title": "Full milestone",
            "acceptance_criteria": ["first criterion", "second criterion"]
        })
    );
}

#[test]
fn should_view_an_archived_milestone_with_its_stored_status() {
    let project = initialized();
    write_file(
        &project,
        "backlog/milestones/archive/MS-001.md",
        FULL_MILESTONE,
    );

    let output = run(&project, &["milestone", "view", "MS-001"]);
    assert_success(&output);
    assert!(stdout(&output).contains("Status: open"));
}

#[test]
fn should_render_the_full_milestone_as_json_values() {
    let project = initialized();
    write_file(&project, "backlog/milestones/MS-001.md", FULL_MILESTONE);

    let output = run(&project, &["milestone", "view", "MS-001", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(value["id"], "MS-001");
    assert_eq!(value["title"], "Full milestone");
    assert_eq!(value["status"], "open");
    assert_eq!(value["description"], "A described milestone.");
    assert_eq!(
        value["acceptance_criteria"],
        serde_json::json!(["first criterion", "second criterion"])
    );
    assert_eq!(value["release"], "REL-001");
    assert_eq!(
        value["implement"],
        serde_json::json!(["REQ-002.008", "ADR-001"])
    );
    assert_shared_view_fields(&value);
}

#[test]
fn should_fail_with_exit_three_for_an_unknown_milestone() {
    let project = initialized();
    let output = run(&project, &["milestone", "view", "MS-404"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
}
