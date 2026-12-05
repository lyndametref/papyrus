//! Integration tests for `papyrus release list`.

// TASK-017: this binary uses a subset of the shared CLI test helpers in
// `tests/common`; remove once the helpers are split per test target.
#[allow(dead_code)]
mod common;

use common::{
    TempProject, assert_contains_all, assert_success, initialized, json_stdout, listed_ids, run,
    stdout, write_file,
};

const FULL_RELEASE: &str = include_str!("../../test-fixtures/release/full-release.md");

fn release_markdown(id: &str, title: &str, labels: &[&str]) -> String {
    let mut text = format!(
        "---\nid: {id}\ntitle: \"{title}\"\nstatus: planned\ncreated_date: '2026-12-03T09:00:00Z'\nupdated_date: '2026-12-04T10:15:00Z'\n"
    );
    if !labels.is_empty() {
        text.push_str("labels:\n");
        for label in labels {
            text.push_str(&format!("  - {label}\n"));
        }
    }
    text.push_str("---\n\n## Description\n\nA release.\n");
    text
}

fn write_release(project: &TempProject, id: &str, text: &str) {
    write_file(project, &format!("backlog/releases/{id}.md"), text);
}

#[test]
fn should_list_active_releases_without_dates_or_archived_rows() {
    let project = initialized();
    write_release(&project, "REL-001", FULL_RELEASE);
    write_release(
        &project,
        "REL-002",
        &release_markdown("REL-002", "Second release", &["gamma"]),
    );
    write_file(
        &project,
        "backlog/releases/archive/REL-003.md",
        &release_markdown("REL-003", "Archived release", &["delta"]),
    );

    let plain = run(&project, &["release", "list"]);
    assert_success(&plain);
    let text = stdout(&plain);
    assert_eq!(text.lines().count(), 2);
    assert_contains_all(
        &text,
        &[
            "REL-001: Full release [alpha, beta]",
            "REL-002: Second release [gamma]",
        ],
    );
    assert!(!text.contains("REL-003"));
    assert!(!text.contains("Created"));
    assert!(!text.contains("Updated"));
    assert!(!text.contains("2026-12-01T10:00:00Z"));
    assert!(!text.contains("2026-12-03T09:00:00Z"));

    let json = run(&project, &["release", "list", "--json"]);
    assert_success(&json);
    assert_eq!(listed_ids(&json), ["REL-001", "REL-002"]);
    let value = json_stdout(&json);
    assert_eq!(value[0]["labels"], serde_json::json!(["alpha", "beta"]));
    assert_eq!(value[1]["labels"], serde_json::json!(["gamma"]));
    assert!(value[0].get("created_date").is_none());
    assert!(value[0].get("updated_date").is_none());
}

#[test]
fn should_reject_a_filter_beyond_the_global_options_as_a_usage_error() {
    let project = initialized();

    let output = run(&project, &["release", "list", "--status", "planned"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}
