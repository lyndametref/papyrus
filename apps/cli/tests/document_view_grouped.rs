//! Integration tests for grouped-record document views.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{
    TempProject, assert_contains_all, assert_success, document_project, document_record,
    json_stdout, run, stdout, write_file,
};

const BUNDLE_TYPES: &str = "  bundle:
    model: grouped-record
    prefix: BND
    directory: bundles/
    group:
      fields:
        - key: summary
          heading: Summary
          kind: multiline
    member:
      fields:
        - key: notes
          heading: Notes
          kind: multiline
";

fn group() -> String {
    document_record(
        "BND-001",
        "First bundle",
        "",
        "\n## Summary\n\nA group summary.\n",
    )
}

fn member(number: &str, title: &str) -> String {
    format!(
        "---\nid: BND-001.{number}\ntitle: {title}\nstatus: active\ngroup: BND-001\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-01T10:00:00Z'\n---\n\n## Notes\n\nMember notes.\n"
    )
}

fn bundle_project() -> TempProject {
    let project = document_project(BUNDLE_TYPES);
    write_file(&project, "docs/bundles/BND-001.md", &group());
    write_file(
        &project,
        "docs/bundles/BND-001.2.md",
        &member("2", "Second"),
    );
    write_file(&project, "docs/bundles/BND-001.1.md", &member("1", "First"));
    project
}

#[test]
fn should_show_group_sections_and_members_in_identifier_order() {
    let project = bundle_project();
    let output = run(&project, &["bundle", "view", "BND-001"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_contains_all(
        &text,
        &[
            "BND-001: First bundle",
            "Summary:",
            "A group summary.",
            "Members:",
        ],
    );
    let first = text
        .find("BND-001.1: First")
        .expect("first member is shown");
    let second = text
        .find("BND-001.2: Second")
        .expect("second member is shown");
    assert!(first < second, "{text}");
}

#[test]
fn should_show_member_sections_and_a_read_only_group_link() {
    let project = bundle_project();
    let output = run(&project, &["bundle", "view", "BND-001.1"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_contains_all(
        &text,
        &[
            "BND-001.1: First",
            "Group: BND-001",
            "Notes:",
            "Member notes.",
        ],
    );
    assert!(!text.contains("Members:"), "{text}");
}

#[test]
fn should_render_group_members_as_json_values() {
    let project = bundle_project();
    let output = run(&project, &["bundle", "view", "BND-001", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(value["id"], "BND-001");
    assert_eq!(value["summary"], "A group summary.");
    assert_eq!(
        value["members"],
        serde_json::json!([
            { "id": "BND-001.1", "title": "First" },
            { "id": "BND-001.2", "title": "Second" }
        ])
    );
}

#[test]
fn should_render_a_member_group_link_as_json() {
    let project = bundle_project();
    let output = run(&project, &["bundle", "view", "BND-001.1", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(value["group"], "BND-001");
    assert_eq!(value["notes"], "Member notes.");
}

#[test]
fn should_view_an_archived_group_member() {
    let project = bundle_project();
    write_file(
        &project,
        "docs/bundles/archive/BND-001.1.md",
        &member("1", "First"),
    );
    fs::remove_file(project.path().join("docs/bundles/BND-001.1.md"))
        .expect("active member is removed");
    let output = run(&project, &["bundle", "view", "BND-001.1"]);
    assert_success(&output);
    assert!(stdout(&output).contains("Group: BND-001"));
}
