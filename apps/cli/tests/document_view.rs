//! Integration tests for `papyrus <slug> view <ID>` on Markdown documents.

// This binary uses a subset of the shared CLI test helpers in `tests/common`.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{
    TempProject, assert_contains_all, assert_success, config_text, document_project,
    document_record, json_stdout, run, stderr, stdout, write_file,
};

const WIDGET_TYPES: &str = "  widget:
    prefix: WGT
    directory: widgets/
    fields:
      - key: summary
        heading: Summary
        kind: multiline
        required: true
      - key: notes
        heading: Notes
        kind: multiline
        required: false
      - key: review_type
        kind: text
      - key: content
        heading: Content
        kind: multiline
      - key: tags
        heading: Tags
        kind: list
";

const CONTENT_BODY: &str = "\
# Heading

A *plain* and **strong** line.

- first
- second

1. one
2. two

| Name | Value |
| --- | --- |
| alpha | 1 |

    let indented = 1;

```rust
let x = 1;
```

> quoted text

## Tags

- **urgent**
- *later*
";

fn record() -> String {
    document_record(
        "WGT-001",
        "Access review",
        "review_type: licence\nowner: platform\n",
        &format!("\n## Summary\n\nA **bold** summary.\n\n## Content\n\n{CONTENT_BODY}"),
    )
}

fn widget_project() -> TempProject {
    document_project(WIDGET_TYPES)
}

fn with_record() -> (TempProject, String) {
    let project = widget_project();
    write_file(&project, "docs/widgets/WGT-001.md", &record());
    let path = project.path().join("docs/widgets/WGT-001.md");
    let before = fs::read_to_string(&path).expect("record reads");
    (project, before)
}

fn view(project: &TempProject, args: &[&str]) -> String {
    let output = run(project, args);
    assert_success(&output);
    stdout(&output)
}

#[test]
fn should_show_references_and_metadata_when_viewing_a_document() {
    let (project, _) = with_record();
    let text = view(&project, &["widget", "view", "WGT-001"]);
    assert_contains_all(
        &text,
        &[
            "WGT-001: Access review",
            "Status: active",
            "Labels: alpha",
            "References: REQ-001",
            "Created: 2026-12-01T10:00:00Z",
            "Updated: 2026-12-02T10:00:00Z",
        ],
    );
}

#[test]
fn should_read_a_metadata_only_field_from_the_front_matter_without_a_body_section() {
    let (project, _) = with_record();
    let text = view(&project, &["widget", "view", "WGT-001"]);
    assert!(text.contains("Review Type:"), "{text}");
    assert!(text.contains("licence"), "{text}");
    assert_eq!(text.matches("licence").count(), 1, "{text}");
}

#[test]
fn should_show_an_undeclared_key_after_the_declared_fields() {
    let (project, _) = with_record();
    let text = view(&project, &["widget", "view", "WGT-001"]);
    let owner = text.find("owner: platform").expect("owner is shown");
    let content = text.find("Content:").expect("content section is shown");
    assert!(owner > content, "{text}");
}

#[test]
fn should_keep_a_required_empty_section_and_omit_an_empty_optional_section() {
    let project = widget_project();
    let record = "\
---
id: WGT-002
title: Empty fields
status: active
created_date: '2026-12-01T10:00:00Z'
updated_date: '2026-12-01T10:00:00Z'
---
";
    write_file(&project, "docs/widgets/WGT-002.md", record);
    let text = view(&project, &["widget", "view", "WGT-002"]);
    assert!(text.contains("Summary:"), "{text}");
    assert!(!text.contains("Notes:"), "{text}");
}

#[test]
fn should_render_markdown_field_content_for_the_terminal() {
    let (project, _) = with_record();
    let text = view(&project, &["widget", "view", "WGT-001"]);
    assert_contains_all(
        &text,
        &[
            "Heading",
            "A plain and strong line.",
            "A bold summary.",
            "let indented = 1;",
            "urgent",
            "later",
        ],
    );
    for absent in [
        "# Heading",
        "**",
        "*plain*",
        "- first",
        "1. one",
        "| Name |",
        "```",
        "    let indented",
        "> quoted",
    ] {
        assert!(!text.contains(absent), "unexpected {absent:?} in {text}");
    }
    assert!(text.contains("alpha"), "{text}");
    assert!(text.contains("quoted text"), "{text}");
    assert!(text.contains("let x = 1;"), "{text}");
}

#[test]
fn should_emit_no_ansi_and_keep_every_word_under_no_color() {
    let (project, _) = with_record();
    let text = view(&project, &["widget", "view", "WGT-001", "--no-color"]);
    assert!(!text.contains('\u{1b}'), "{text}");
    for word in [
        "Heading", "plain", "strong", "first", "one", "alpha", "quoted", "let",
    ] {
        assert!(text.contains(word), "missing {word} in {text}");
    }
}

#[test]
fn should_emit_field_values_as_json_without_formatting() {
    let (project, _) = with_record();
    let output = run(&project, &["widget", "view", "WGT-001", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(value["id"], "WGT-001");
    assert_eq!(value["title"], "Access review");
    assert_eq!(value["status"], "active");
    assert_eq!(value["references"], serde_json::json!(["REQ-001"]));
    assert_eq!(value["review_type"], "licence");
    assert_eq!(value["summary"], "A **bold** summary.");
    assert_eq!(value["unknown"]["owner"], "platform");
    assert_eq!(value["tags"], serde_json::json!(["**urgent**", "*later*"]));
    assert!(
        value["content"]
            .as_str()
            .expect("content is text")
            .contains("# Heading")
    );
}

#[test]
fn should_view_an_archived_document_with_its_stored_status() {
    let project = widget_project();
    write_file(&project, "docs/widgets/archive/WGT-001.md", &record());
    let text = view(&project, &["widget", "view", "WGT-001"]);
    assert!(text.contains("Status: active"), "{text}");
}

#[test]
fn should_fail_with_exit_three_for_an_unknown_document() {
    let project = widget_project();
    let output = run(&project, &["widget", "view", "WGT-404"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_fail_with_exit_two_for_an_unconfigured_type() {
    let project = widget_project();
    let output = run(&project, &["unknown", "view", "WGT-001"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn should_write_no_file_when_viewing_a_document() {
    let (project, before) = with_record();
    let configuration = config_text(&project);
    let output = run(&project, &["widget", "view", "WGT-001"]);
    assert_success(&output);
    assert_eq!(
        fs::read_to_string(project.path().join("docs/widgets/WGT-001.md")).expect("record reads"),
        before
    );
    assert_eq!(config_text(&project), configuration);
}

#[test]
fn should_reject_an_unregistered_repair_surface_as_a_usage_error() {
    let project = TempProject::new();
    for args in [&["check"][..], &["check", "view", "WGT-001"][..]] {
        let output = run(&project, args);
        assert_eq!(output.status.code(), Some(2), "stderr: {}", stderr(&output));
        assert!(output.stdout.is_empty());
        assert!(!stderr(&output).contains("panicked"), "{}", stderr(&output));
    }
}

#[test]
fn should_reject_an_identifier_with_an_embedded_newline_and_write_nothing() {
    let (project, before) = with_record();
    let output = run(&project, &["widget", "view", "WGT-001\nbad"]);
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stdout.is_empty());
    let after =
        fs::read_to_string(project.path().join("docs/widgets/WGT-001.md")).expect("record reads");
    assert_eq!(before, after);
}
