//! Integration tests for `papyrus <slug> view <ID>` on formatted records.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{
    TempProject, assert_success, config_text, document_project, json_stdout, run, stdout,
    write_file,
};

const MOCK_TYPES: &str = "  mock:
    model: formatted-record
    prefix: MCK
    directory: mockups/
    fields: []
";

fn formatted_project() -> TempProject {
    document_project(MOCK_TYPES)
}

fn record(title: &str, status: &str, references: &[&str]) -> String {
    let references: String = references
        .iter()
        .map(|reference| format!("  - {reference}\n"))
        .collect();
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<!--\nstatus: {status}\nreferences:\n{references}-->\n</head>\n<body><main>Artifact</main></body>\n</html>\n"
    )
}

fn view(project: &TempProject, args: &[&str]) -> String {
    let output = run(project, args);
    assert_success(&output);
    stdout(&output)
}

#[test]
fn should_show_the_fixed_metadata_block_for_a_formatted_record() {
    let project = formatted_project();
    write_file(
        &project,
        "docs/mockups/MCK-001.html",
        &record("Checkout flow", "approved", &["TASK-001", "TECH-032"]),
    );
    let text = view(&project, &["mock", "view", "MCK-001"]);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "MCK-001: Checkout flow",
            "Status: approved",
            "References: TASK-001, TECH-032",
        ]
    );
}

#[test]
fn should_emit_identifier_title_status_and_references_as_json() {
    let project = formatted_project();
    write_file(
        &project,
        "docs/mockups/MCK-001.html",
        &record("Checkout flow", "approved", &["TASK-001", "TECH-032"]),
    );
    let output = run(&project, &["mock", "view", "MCK-001", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(
        value,
        serde_json::json!({
            "id": "MCK-001",
            "title": "Checkout flow",
            "status": "approved",
            "references": ["TASK-001", "TECH-032"],
        })
    );
}

#[test]
fn should_keep_the_content_readable_without_colour() {
    let project = formatted_project();
    write_file(
        &project,
        "docs/mockups/MCK-001.html",
        &record("Checkout flow", "approved", &["TASK-001"]),
    );
    let text = view(&project, &["mock", "view", "MCK-001", "--no-color"]);
    assert!(!text.contains('\u{1b}'), "{text}");
    assert!(text.contains("Checkout flow"), "{text}");
    assert!(text.contains("approved"), "{text}");
    assert!(text.contains("TASK-001"), "{text}");
}

#[test]
fn should_view_an_archived_formatted_record_with_its_stored_status() {
    let project = formatted_project();
    write_file(
        &project,
        "docs/mockups/archive/MCK-001.html",
        &record("Checkout flow", "draft", &[]),
    );
    let text = view(&project, &["mock", "view", "MCK-001"]);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["MCK-001: Checkout flow", "Status: draft", "References: ",]
    );
}

#[test]
fn should_fail_with_exit_three_for_an_unknown_formatted_record() {
    let project = formatted_project();
    let output = run(&project, &["mock", "view", "MCK-404"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_reject_an_identifier_with_an_embedded_newline_and_write_nothing() {
    let project = formatted_project();
    let record = record("Checkout flow", "approved", &["TASK-001"]);
    write_file(&project, "docs/mockups/MCK-001.html", &record);
    let output = run(&project, &["mock", "view", "MCK-001\nbad"]);
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty());
    assert_eq!(
        fs::read_to_string(project.path().join("docs/mockups/MCK-001.html"))
            .expect("the record reads"),
        record
    );
}

#[test]
fn should_write_no_file_when_viewing_a_formatted_record() {
    let project = formatted_project();
    let record = record("Checkout flow", "approved", &["TASK-001"]);
    write_file(&project, "docs/mockups/MCK-001.html", &record);
    let configuration = config_text(&project);
    let output = run(&project, &["mock", "view", "MCK-001"]);
    assert_success(&output);
    assert_eq!(
        fs::read_to_string(project.path().join("docs/mockups/MCK-001.html"))
            .expect("the record reads"),
        record
    );
    assert_eq!(config_text(&project), configuration);
    let entries: Vec<_> = fs::read_dir(project.path().join("docs/mockups"))
        .expect("the mockup folder reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .collect();
    assert_eq!(entries, [std::ffi::OsString::from("MCK-001.html")]);
}
