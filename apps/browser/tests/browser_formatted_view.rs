//! Integration tests for the browser formatted-record single-record view.

// TASK-024: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use common::{MOCK_TYPES, Project, assert_identifier_rejected, browser, formatted, set_status};

fn mock_project() -> Project {
    let project = Project::new(MOCK_TYPES);
    project.write(
        "docs/mockups/MCK-001.html",
        &formatted("Checkout flow", "draft"),
    );
    project.write(
        "docs/mockups/MCK-002.html",
        &formatted("Payment flow", "approved"),
    );
    project.write(
        "docs/mockups/archive/MCK-003.html",
        &formatted("Retired flow", "approved"),
    );
    project
}

#[test]
fn should_serve_the_formatted_record_html_document_unchanged() {
    let project = mock_project();
    for (id, document) in [
        ("MCK-001", formatted("Checkout flow", "draft")),
        ("MCK-002", formatted("Payment flow", "approved")),
    ] {
        let response = browser(&project).handle(&format!("/records/{id}"));
        set_status(&response, 200);
        assert_eq!(response.content_type, "text/html; charset=utf-8");
        assert_eq!(response.body, document);
    }
}

#[test]
fn should_not_apply_the_uniform_markdown_metadata_layout() {
    let project = mock_project();
    let response = browser(&project).handle("/records/MCK-002");
    set_status(&response, 200);
    for absent in [
        "class=\"surface-header\"",
        "class=\"record-metadata\"",
        "class=\"record-field\"",
        "<summary>References</summary>",
        "<h2>",
    ] {
        assert!(
            !response.body.contains(absent),
            "found {absent:?} in {}",
            response.body
        );
    }
}

#[test]
fn should_serve_an_archived_record_and_return_not_found_for_unknown_and_unconfigured() {
    let project = mock_project();
    project.write(
        "docs/unconfigured/XYZ-001.html",
        &formatted("Unconfigured flow", "approved"),
    );
    let archived = browser(&project).handle("/records/MCK-003");
    set_status(&archived, 200);
    assert_eq!(archived.body, formatted("Retired flow", "approved"));
    for target in ["/records/MCK-999", "/records/XYZ-001"] {
        let missing = browser(&project).handle(target);
        set_status(&missing, 404);
        assert!(missing.body.contains("Page not found"), "{}", missing.body);
    }
}

#[test]
fn should_reject_an_identifier_with_an_embedded_newline() {
    let project = mock_project();
    let response = browser(&project).handle("/records/MCK%0A001");
    assert_identifier_rejected(&response);
}
