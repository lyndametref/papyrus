//! Integration tests for `papyrus <slug> list` on configured document types.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{
    BUNDLE_TYPES, MOCK_TYPES, TempProject, WIDGET_TYPES, assert_success, config_text,
    document_project, document_record, json_stdout, run, stdout, write_file,
};

fn widget() -> String {
    document_record(
        "WGT-001",
        "Access review",
        "",
        "\n## Summary\n\nA summary that lists must not render.\n",
    )
}

fn formatted(title: &str, status: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<!--\nstatus: {status}\nreferences:\n  - TASK-001\n-->\n</head>\n<body><main>Artifact</main></body>\n</html>\n"
    )
}

fn group(id: &str, title: &str) -> String {
    document_record(id, title, "", "")
}

fn member(group: &str, number: &str, title: &str) -> String {
    format!(
        "---\nid: {group}.{number}\ntitle: {title}\nstatus: active\ngroup: {group}\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-01T10:00:00Z'\n---\n"
    )
}

fn widget_project() -> TempProject {
    document_project(WIDGET_TYPES)
}

fn group_project() -> TempProject {
    let project = document_project(BUNDLE_TYPES);
    write_file(
        &project,
        "docs/bundles/BND-001.md",
        &group("BND-001", "First bundle"),
    );
    write_file(
        &project,
        "docs/bundles/BND-001.1.md",
        &member("BND-001", "1", "First"),
    );
    project
}

fn list(project: &TempProject, args: &[&str]) -> String {
    let output = run(project, args);
    assert_success(&output);
    stdout(&output)
}

#[test]
fn should_list_a_simple_record_with_identifier_title_and_labels_only() {
    let project = widget_project();
    write_file(&project, "docs/widgets/WGT-001.md", &widget());
    let text = list(&project, &["widget", "list"]);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["WGT-001: Access review [alpha]"]
    );
    for absent in ["References", "REQ-001", "Summary", "A summary"] {
        assert!(!text.contains(absent), "unexpected {absent:?} in {text}");
    }
}

#[test]
fn should_list_no_archived_simple_record() {
    let project = widget_project();
    write_file(&project, "docs/widgets/WGT-001.md", &widget());
    write_file(
        &project,
        "docs/widgets/archive/WGT-002.md",
        &document_record("WGT-002", "Archived", "", ""),
    );
    let text = list(&project, &["widget", "list"]);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["WGT-001: Access review [alpha]"]
    );
    assert!(!text.contains("WGT-002"), "{text}");
}

#[test]
fn should_list_a_formatted_record_with_identifier_and_title_only() {
    let project = document_project(MOCK_TYPES);
    write_file(
        &project,
        "docs/mockups/MCK-001.html",
        &formatted("Checkout flow", "approved"),
    );
    write_file(
        &project,
        "docs/mockups/archive/MCK-002.html",
        &formatted("Archived artifact", "draft"),
    );
    let text = list(&project, &["mock", "list"]);
    assert_eq!(text.lines().collect::<Vec<_>>(), ["MCK-001: Checkout flow"]);
    for absent in [
        "Labels",
        "Status",
        "References",
        "approved",
        "TASK-001",
        "MCK-002",
        "Archived artifact",
    ] {
        assert!(!text.contains(absent), "unexpected {absent:?} in {text}");
    }
}

#[test]
fn should_emit_a_formatted_row_with_only_identifier_and_title_as_json() {
    let project = document_project(MOCK_TYPES);
    write_file(
        &project,
        "docs/mockups/MCK-001.html",
        &formatted("Checkout flow", "approved"),
    );
    let output = run(&project, &["mock", "list", "--json"]);
    assert_success(&output);
    assert_eq!(
        json_stdout(&output),
        serde_json::json!([{ "id": "MCK-001", "title": "Checkout flow" }])
    );
}

#[test]
fn should_merge_group_rows_and_member_rows_in_group_then_member_order() {
    let project = group_project();
    write_file(
        &project,
        "docs/bundles/BND-001.2.md",
        &member("BND-001", "2", "Second"),
    );
    write_file(
        &project,
        "docs/bundles/BND-002.md",
        &group("BND-002", "Second bundle"),
    );
    write_file(
        &project,
        "docs/bundles/BND-002.1.md",
        &member("BND-002", "1", "Only"),
    );
    let text = list(&project, &["bundle", "list"]);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "BND-001: First bundle [alpha]",
            "BND-001.1: First",
            "BND-001.2: Second",
            "BND-002: Second bundle [alpha]",
            "BND-002.1: Only",
        ]
    );
    assert!(!text.contains("References"), "{text}");
}

#[test]
fn should_exclude_archived_group_and_member_rows() {
    let project = group_project();
    write_file(
        &project,
        "docs/bundles/archive/BND-001.2.md",
        &member("BND-001", "2", "Archived member"),
    );
    write_file(
        &project,
        "docs/bundles/archive/BND-002.md",
        &group("BND-002", "Archived group"),
    );
    let text = list(&project, &["bundle", "list"]);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["BND-001: First bundle [alpha]", "BND-001.1: First"]
    );
}

#[test]
fn should_fail_with_exit_two_for_an_unconfigured_type_list() {
    let project = widget_project();
    let output = run(&project, &["unknown", "list"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_emit_simple_rows_as_json_values_without_console_formatting() {
    let project = widget_project();
    write_file(&project, "docs/widgets/WGT-001.md", &widget());
    let output = run(&project, &["widget", "list", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(
        value,
        serde_json::json!([{ "id": "WGT-001", "title": "Access review", "labels": ["alpha"] }])
    );
}

#[test]
fn should_keep_references_in_the_view_while_the_list_omits_them() {
    let project = widget_project();
    write_file(&project, "docs/widgets/WGT-001.md", &widget());
    let listed = list(&project, &["widget", "list"]);
    assert!(!listed.contains("REQ-001"), "{listed}");
    let viewed = list(&project, &["widget", "view", "WGT-001"]);
    assert!(viewed.contains("References: REQ-001"), "{viewed}");
}

#[test]
fn should_print_nothing_when_the_type_has_no_active_record() {
    let project = document_project(BUNDLE_TYPES);
    let text = list(&project, &["bundle", "list"]);
    assert!(text.is_empty(), "{text}");
}

fn assert_unchanged(project: &TempProject, relative: &str, expected: &str) {
    assert_eq!(
        fs::read(project.path().join(relative)).expect("the file reads"),
        expected.as_bytes(),
        "{relative} changed"
    );
}

fn entry_names(project: &TempProject, relative: &str) -> Vec<std::ffi::OsString> {
    let mut names: Vec<std::ffi::OsString> = fs::read_dir(project.path().join(relative))
        .expect("the folder reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .collect();
    names.sort();
    names
}

#[test]
fn should_write_no_file_when_listing_records() {
    let project = document_project(&format!("{WIDGET_TYPES}{BUNDLE_TYPES}{MOCK_TYPES}"));
    let widget = widget();
    let group = group("BND-001", "First bundle");
    let member = member("BND-001", "1", "First");
    let mock = formatted("Checkout flow", "approved");
    write_file(&project, "docs/widgets/WGT-001.md", &widget);
    write_file(&project, "docs/bundles/BND-001.md", &group);
    write_file(&project, "docs/bundles/BND-001.1.md", &member);
    write_file(&project, "docs/mockups/MCK-001.html", &mock);
    let configuration = config_text(&project);
    for arguments in [
        &["widget", "list"][..],
        &["widget", "list", "--json"][..],
        &["bundle", "list"][..],
        &["bundle", "list", "--json"][..],
        &["mock", "list"][..],
        &["mock", "list", "--json"][..],
    ] {
        assert_success(&run(&project, arguments));
    }
    assert_unchanged(&project, "docs/widgets/WGT-001.md", &widget);
    assert_unchanged(&project, "docs/bundles/BND-001.md", &group);
    assert_unchanged(&project, "docs/bundles/BND-001.1.md", &member);
    assert_unchanged(&project, "docs/mockups/MCK-001.html", &mock);
    assert_eq!(config_text(&project), configuration);
    assert_eq!(entry_names(&project, "docs/widgets"), ["WGT-001.md"]);
    assert_eq!(
        entry_names(&project, "docs/bundles"),
        ["BND-001.1.md", "BND-001.md"]
    );
    assert_eq!(entry_names(&project, "docs/mockups"), ["MCK-001.html"]);
}
