//! Integration tests for the browser document list content.

// TASK-021: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use common::{
    MOCK_TYPES, NOTES_TYPES, Project, RECIPES_TYPES, WIDGET_TYPES, assert_ordered, browser,
    document, formatted, row, set_status, widget_project,
};

#[test]
fn should_render_identifier_title_labels_status_and_slots_in_configured_order() {
    let project = widget_project();
    let response = browser(&project).handle("/types/widget/records");
    set_status(&response, 200);
    let first = row(&response.body, "WGT-001");
    assert_ordered(
        first,
        &[
            "WGT-001",
            "Access review",
            "alpha",
            "review",
            "platform",
            "ada",
        ],
    );
    assert!(!response.body.contains("WGT-003"), "archived record listed");
    assert!(!response.body.contains("REQ-001"), "reference listed");
}

#[test]
fn should_show_an_empty_cell_for_a_missing_slot() {
    let project = widget_project();
    let response = browser(&project).handle("/types/widget/records");
    set_status(&response, 200);
    let second = row(&response.body, "WGT-002");
    assert!(
        second.ends_with("<td class=\"slot\" data-slot=\"reviewer\"></td></tr>"),
        "the reviewer cell is empty: {second}"
    );
}

#[test]
fn should_omit_the_reference_list_from_every_row() {
    let project = Project::new(NOTES_TYPES);
    project.write(
        "docs/notes/NTE-001.md",
        &document("NTE-001", "First note", "active", ""),
    );
    project.write(
        "docs/notes/NTE-002.md",
        &document("NTE-002", "Second note", "active", ""),
    );
    let response = browser(&project).handle("/types/notes/records");
    set_status(&response, 200);
    for absent in ["references", "References", "REQ-001", "expandable"] {
        assert!(!response.body.contains(absent), "found {absent:?}");
    }
    for id in ["NTE-001", "NTE-002"] {
        let listed = row(&response.body, id);
        assert!(listed.contains("First note") || listed.contains("Second note"));
        assert!(listed.contains("alpha"), "the labels are shown: {listed}");
    }
}

#[test]
fn should_serve_a_newly_configured_type_without_per_type_presentation() {
    let project = Project::new(RECIPES_TYPES);
    project.write(
        "docs/recipes/RCP-001.md",
        &document("RCP-001", "Lemon cake", "active", ""),
    );
    let response = browser(&project).handle("/types/recipes/records");
    set_status(&response, 200);
    let listed = row(&response.body, "RCP-001");
    assert!(listed.contains("Lemon cake"), "{listed}");
    assert!(listed.contains("alpha"), "the labels are shown: {listed}");
    assert!(!response.body.contains("REQ-001"));
}

#[test]
fn should_keep_the_shared_list_column_order() {
    let project = Project::new(WIDGET_TYPES);
    project.write(
        "docs/widgets/WGT-001.md",
        &document(
            "WGT-001",
            "Access review",
            "active",
            "owner: platform\nreviewer: ada\n",
        ),
    );
    let response = browser(&project).handle("/types/widget/records");
    set_status(&response, 200);
    assert!(response.body.contains("class=\"surface\""));
    assert_ordered(
        &response.body,
        &[
            "class=\"surface\"",
            ">ID<",
            ">Title<",
            ">Status<",
            ">Owner<",
            ">Reviewer<",
        ],
    );
}

#[test]
fn should_omit_references_from_every_document_list() {
    let project = Project::new(&format!("{NOTES_TYPES}{WIDGET_TYPES}{MOCK_TYPES}"));
    project.write(
        "docs/notes/NTE-001.md",
        &document("NTE-001", "First note", "active", ""),
    );
    project.write(
        "docs/widgets/WGT-001.md",
        &document("WGT-001", "Access review", "active", ""),
    );
    project.write(
        "docs/mockups/MCK-001.html",
        &formatted("Checkout flow", "approved"),
    );
    let browser = browser(&project);
    for (slug, title) in [
        ("notes", "First note"),
        ("widget", "Access review"),
        ("mock", "Checkout flow"),
    ] {
        let response = browser.handle(&format!("/types/{slug}/records"));
        set_status(&response, 200);
        assert!(response.body.contains(title), "missing {title} in {slug}");
        for absent in ["REQ-001", "TASK-001", "references", "References"] {
            assert!(
                !response.body.contains(absent),
                "found {absent:?} in the {slug} list"
            );
        }
    }
}

#[test]
fn should_render_a_formatted_row_with_title_only_in_the_title_cell() {
    let project = Project::new(MOCK_TYPES);
    project.write(
        "docs/mockups/MCK-001.html",
        &formatted("Checkout flow", "approved"),
    );
    let response = browser(&project).handle("/types/mock/records");
    set_status(&response, 200);
    let listed = row(&response.body, "MCK-001");
    assert!(listed.contains(">MCK-001<"), "{listed}");
    assert!(listed.contains(">approved<"), "{listed}");
    assert!(
        listed.contains("<td class=\"title\">Checkout flow</td>"),
        "{listed}"
    );
    assert!(!listed.contains("class=\"label\""), "{listed}");
    assert!(!response.body.contains("TASK-001"));
}
