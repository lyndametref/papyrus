//! Integration tests for the browser Markdown single-record view.

// TASK-023: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use common::{
    NOTES_TYPES, PAGE_TYPES, Project, assert_ordered, browser, bundle_project, document_with,
    set_status, widget_project,
};

fn page_project() -> Project {
    let project = Project::new(PAGE_TYPES);
    project.write(
        "docs/widgets/WGT-001.md",
        &document_with(
            "WGT-001",
            "Access review",
            "review",
            &["WGT-002", "REQ-001"],
            "\n## Summary\n\nA **bold** summary.\n\n## Notes\n\nSome notes.\n",
            "owner: platform\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T10:00:00Z'\n",
        ),
    );
    project.write(
        "docs/widgets/WGT-002.md",
        &document_with("WGT-002", "Second review", "active", &[], "", ""),
    );
    project
}

fn open(project: &Project, target: &str) -> String {
    let response = browser(project).handle(target);
    set_status(&response, 200);
    response.body
}

#[test]
fn should_render_every_declared_field_in_order_with_its_metadata() {
    let project = page_project();
    let body = open(&project, "/records/WGT-001");
    assert_ordered(
        &body,
        &[
            "<h1>Access review</h1>",
            "<dt>ID</dt><dd>WGT-001</dd>",
            "<dt>Status</dt><dd>review</dd>",
            "class=\"label\">alpha",
            "<dt>Created</dt><dd>2026-12-01T10:00:00Z</dd>",
            "<dt>Updated</dt><dd>2026-12-02T10:00:00Z</dd>",
            "<summary>References</summary>",
            "<h2>Summary</h2>",
            "<strong>bold</strong>",
            "<h2>Notes</h2>",
            "Some notes.",
            "<h2>Owner</h2>",
            "platform",
        ],
    );
}

#[test]
fn should_omit_an_empty_optional_field_and_keep_a_required_empty_section() {
    let project = Project::new(PAGE_TYPES);
    project.write(
        "docs/widgets/WGT-010.md",
        &document_with("WGT-010", "Empty", "active", &[], "", ""),
    );
    let body = open(&project, "/records/WGT-010");
    assert!(body.contains("<h2>Summary</h2>"), "{body}");
    assert!(!body.contains("<h2>Notes</h2>"), "{body}");
    assert!(!body.contains("<h2>Owner</h2>"), "{body}");
}

#[test]
fn should_convert_markdown_and_escape_raw_html() {
    let project = Project::new(PAGE_TYPES);
    let summary = "# Heading\n\nA **bold** <script>alert(1)</script>.\n\n- one\n- two\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n> quote\n\n```\ncode\n```\n\n[link](/records/WGT-002)\n";
    project.write(
        "docs/widgets/WGT-011.md",
        &document_with(
            "WGT-011",
            "Markdown",
            "active",
            &[],
            &format!("\n## Summary\n\n{summary}"),
            "",
        ),
    );
    let body = open(&project, "/records/WGT-011");
    for expected in [
        "<h1>Heading</h1>",
        "<strong>bold</strong>",
        "&lt;script&gt;alert(1)&lt;/script&gt;",
        "<ul><li>one</li><li>two</li></ul>",
        "<table><thead><tr><th>A</th><th>B</th></tr></thead>",
        "<th>A</th>",
        "<blockquote><p>quote</p></blockquote>",
        "<pre><code>code\n</code></pre>",
        "<a href=\"/records/WGT-002\">link</a>",
    ] {
        assert!(body.contains(expected), "missing {expected:?} in {body}");
    }
}

#[test]
fn should_show_a_resolved_reference_as_a_link_and_an_unresolved_one_as_text() {
    let project = page_project();
    let view = open(&project, "/records/WGT-001");
    assert!(view.contains("<details class=\"references\">"), "{view}");
    assert!(view.contains("<summary>References</summary>"), "{view}");
    assert!(
        view.contains("<li><a href=\"/records/WGT-002\">WGT-002</a></li>"),
        "{view}"
    );
    assert!(view.contains("<li>REQ-001</li>"), "{view}");
    assert!(!view.contains("href=\"/records/REQ-001\""), "{view}");
    let list = open(&project, "/types/widget/records");
    assert!(!list.contains("References"), "{list}");
    assert!(!list.contains("REQ-001"), "{list}");
}

#[test]
fn should_render_group_fields_members_and_a_member_group_link_read_only() {
    let project = bundle_project();
    let group = open(&project, "/records/BND-001");
    assert_ordered(
        &group,
        &[
            "<h1>First bundle</h1>",
            "<h2>Owner</h2>",
            "<h2>Summary</h2>",
            "A group summary.",
            "<h2>Members</h2>",
            "data-member=\"BND-001.1\"",
            "data-member=\"BND-001.2\"",
        ],
    );
    assert!(
        group.contains("<a href=\"/records/BND-001.1\">BND-001.1</a>"),
        "{group}"
    );
    for absent in ["<form", "<input", "/edit", "group-toggle"] {
        assert!(!group.contains(absent), "found {absent:?} in {group}");
    }
    let member = open(&project, "/records/BND-001.1");
    assert!(member.contains("<h2>Notes</h2>"), "{member}");
    assert!(member.contains("Member notes."), "{member}");
    assert!(
        member.contains("Group: <a href=\"/records/BND-001\">BND-001</a>"),
        "{member}"
    );
    for absent in ["<form", "<input", "/edit", "data-member"] {
        assert!(!member.contains(absent), "found {absent:?} in {member}");
    }
}

#[test]
fn should_return_not_found_for_unknown_and_unconfigured_and_serve_archived() {
    let project = widget_project();
    let archived = browser(&project).handle("/records/WGT-003");
    set_status(&archived, 200);
    assert!(archived.body.contains("Archived"), "{}", archived.body);
    assert!(
        archived.body.contains("<h2>Owner</h2>"),
        "{}",
        archived.body
    );
    for target in ["/records/WGT-999", "/records/XYZ-001"] {
        let missing = browser(&project).handle(target);
        set_status(&missing, 404);
        assert!(missing.body.contains("Page not found"), "{}", missing.body);
    }
}

#[test]
fn should_reject_an_identifier_with_an_embedded_newline() {
    let project = widget_project();
    let response = browser(&project).handle("/records/WGT%0A001");
    set_status(&response, 400);
    assert!(
        response.body.contains("The identifier is invalid"),
        "{}",
        response.body
    );
    assert!(
        response
            .body
            .contains("must not contain control characters"),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains("Page not found"),
        "{}",
        response.body
    );
}

#[test]
fn should_show_references_on_each_configured_types_detail_view() {
    let project = Project::new(&format!("{PAGE_TYPES}{NOTES_TYPES}"));
    project.write(
        "docs/widgets/WGT-020.md",
        &document_with("WGT-020", "Widget", "active", &["WGT-021"], "", ""),
    );
    project.write(
        "docs/notes/NTE-001.md",
        &document_with(
            "NTE-001",
            "Note",
            "active",
            &["NTE-002"],
            "\n## Summary\n\nNote body.\n",
            "",
        ),
    );
    for target in ["/records/WGT-020", "/records/NTE-001"] {
        let body = open(&project, target);
        assert!(
            body.contains("<details class=\"references\"><summary>References</summary>"),
            "missing references on {target}: {body}"
        );
    }
}

#[test]
fn should_render_without_javascript_and_without_an_outbound_request() {
    let project = page_project();
    let body = open(&project, "/records/WGT-001");
    assert!(body.contains("<details class=\"references\">"), "{body}");
    assert!(body.contains("<summary>References</summary>"), "{body}");
    for absent in ["<script", "http://", "https://", "//cdn"] {
        assert!(
            !body.contains(absent),
            "found outbound {absent:?} in {body}"
        );
    }
    let css = browser(&project).handle("/assets/app.css");
    set_status(&css, 200);
    assert_eq!(css.content_type, "text/css; charset=utf-8");
}
