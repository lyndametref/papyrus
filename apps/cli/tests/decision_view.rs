//! Integration tests for viewing a decision record in the console.

// TASK-025: this target uses a subset of the shared CLI test helpers in
// `tests/common`; remove this allowance once the helpers are split per target.
#[allow(dead_code)]
mod common;

use std::fs;

use common::{
    assert_contains_all, assert_success, decision_project, json_stdout, run, stderr, stdout,
    write_file,
};

const ADR_TYPE: &str = "  adr:\n    prefix: ADR\n    directory: adr\n";
const BDR_TYPE: &str = "  bdr:\n    prefix: BDR\n    directory: bdr\n";

fn decision_text(id: &str, status: &str, successor: Option<&str>) -> String {
    let successor = successor
        .map(|successor| format!("superseded_by: {successor}\n"))
        .unwrap_or_default();
    format!(
        "---\nid: {id}\ntitle: \"Decision {id}\"\nstatus: {status}\nlabels:\n  - alpha\nreferences:\n  - REQ-004.003\ncreated_date: '2026-12-01T10:00:00Z'\nupdated_date: '2026-12-02T11:30:00Z'\n{successor}---\n# {id}\n\n## Decision\n\nUse the console.\n\n## Context\n\nA contributor reads decisions.\n\n## Consequences\n\n- One renderer.\n"
    )
}

#[test]
fn should_view_every_field_of_a_proposed_decision() {
    let project = decision_project(ADR_TYPE);
    let path = "decisions/ADR-001.md";
    write_file(&project, path, &decision_text("ADR-001", "proposed", None));
    let before = fs::read(project.path().join(path)).expect("record reads");

    let output = run(&project, &["adr", "view", "ADR-001"]);
    assert_success(&output);
    assert_contains_all(
        &stdout(&output),
        &[
            "ADR-001: Decision ADR-001",
            "Type: adr",
            "Status: proposed",
            "Decision:",
            "Use the console.",
            "Context:",
            "A contributor reads decisions.",
            "Consequences:",
            "- One renderer.",
            "Created: 2026-12-01T10:00:00Z",
            "Updated: 2026-12-02T11:30:00Z",
            "Labels: alpha",
            "References: REQ-004.003",
        ],
    );
    assert!(!stdout(&output).contains("Superseded by"));
    assert_eq!(
        fs::read(project.path().join(path)).expect("record reads"),
        before
    );
}

#[test]
fn should_view_the_same_values_as_json() {
    let project = decision_project(ADR_TYPE);
    write_file(
        &project,
        "decisions/ADR-001.md",
        &decision_text("ADR-001", "proposed", None),
    );

    let output = run(&project, &["adr", "view", "ADR-001", "--json"]);
    assert_success(&output);
    let value = json_stdout(&output);
    assert_eq!(value["id"], "ADR-001");
    assert_eq!(value["title"], "Decision ADR-001");
    assert_eq!(value["type"], "adr");
    assert_eq!(value["status"], "proposed");
    assert_eq!(value["decision"], "Use the console.");
    assert_eq!(value["context"], "A contributor reads decisions.");
    assert_eq!(value["consequences"], "- One renderer.");
    assert_eq!(value["superseded_by"], serde_json::Value::Null);
    assert_eq!(value["labels"], serde_json::json!(["alpha"]));
    assert_eq!(value["references"], serde_json::json!(["REQ-004.003"]));
    assert_eq!(value["created_date"], "2026-12-01T10:00:00Z");
    assert_eq!(value["updated_date"], "2026-12-02T11:30:00Z");
}

#[test]
fn should_name_the_successor_of_a_superseded_decision() {
    let project = decision_project(ADR_TYPE);
    write_file(
        &project,
        "decisions/ADR-002.md",
        &decision_text("ADR-002", "superseded", Some("ADR-003")),
    );

    let output = run(&project, &["adr", "view", "ADR-002"]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("Superseded by: ADR-003"),
        "{}",
        stdout(&output)
    );

    let json = run(&project, &["adr", "view", "ADR-002", "--json"]);
    assert_success(&json);
    assert_eq!(json_stdout(&json)["superseded_by"], "ADR-003");
}

#[test]
fn should_view_an_archived_decision_with_its_stored_status() {
    let project = decision_project(ADR_TYPE);
    write_file(
        &project,
        "decisions/archive/ADR-003.md",
        &decision_text("ADR-003", "deprecated", None),
    );

    let output = run(&project, &["adr", "view", "ADR-003"]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("Status: deprecated"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn should_read_typed_directories_when_several_types_are_configured() {
    let project = decision_project(&format!("{ADR_TYPE}{BDR_TYPE}"));
    write_file(
        &project,
        "decisions/adr/ADR-001.md",
        &decision_text("ADR-001", "proposed", None),
    );
    write_file(
        &project,
        "decisions/bdr/BDR-001.md",
        &decision_text("BDR-001", "accepted", None),
    );

    let adr = run(&project, &["adr", "view", "ADR-001"]);
    assert_success(&adr);
    assert!(stdout(&adr).contains("Type: adr"), "{}", stdout(&adr));

    let bdr = run(&project, &["bdr", "view", "BDR-001"]);
    assert_success(&bdr);
    assert!(stdout(&bdr).contains("Type: bdr"), "{}", stdout(&bdr));

    // The type is derived from the identifier prefix, not the invoked slug.
    let adr_json = run(&project, &["adr", "view", "ADR-001", "--json"]);
    assert_success(&adr_json);
    assert_eq!(json_stdout(&adr_json)["type"], "adr");
}

#[test]
fn should_not_view_a_decision_through_another_type_family() {
    let project = decision_project(&format!("{ADR_TYPE}{BDR_TYPE}"));
    write_file(
        &project,
        "decisions/bdr/BDR-001.md",
        &decision_text("BDR-001", "proposed", None),
    );

    let output = run(&project, &["adr", "view", "BDR-001"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
}

#[test]
fn should_exit_three_when_the_identifier_prefix_is_not_configured() {
    let project = decision_project(ADR_TYPE);

    let output = run(&project, &["adr", "view", "UNK-001"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
}

#[test]
fn should_exit_three_for_an_unknown_identifier() {
    let project = decision_project(ADR_TYPE);
    let output = run(&project, &["adr", "view", "ADR-404"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
}

#[test]
fn should_reject_a_newline_identifier_with_the_validation_outcome_and_write_nothing() {
    let project = decision_project(ADR_TYPE);
    let path = project.path().join("decisions/ADR-001.md");
    write_file(
        &project,
        "decisions/ADR-001.md",
        &decision_text("ADR-001", "proposed", None),
    );
    let record_before = fs::read(&path).expect("record reads");
    let config_before = common::config_text(&project);

    let output = run(&project, &["adr", "view", "ADR-001\n"]);
    assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
    assert_eq!(fs::read(&path).expect("record reads"), record_before);
    assert_eq!(common::config_text(&project), config_before);
}

#[test]
fn should_reject_a_decision_identifier_without_a_verb() {
    let project = decision_project(ADR_TYPE);
    write_file(
        &project,
        "decisions/ADR-001.md",
        &decision_text("ADR-001", "proposed", None),
    );

    let output = run(&project, &["adr", "ADR-001"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn should_list_each_configured_decision_family_in_root_help_without_a_shared_command() {
    let project = decision_project(&format!("{ADR_TYPE}{BDR_TYPE}"));
    let output = run(&project, &["--help"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_contains_all(&text, &["adr", "bdr"]);
    assert!(
        !text
            .lines()
            .any(|line| line.trim_start().starts_with("decision ")),
        "{text}"
    );

    let family = run(&project, &["adr", "--help"]);
    assert_success(&family);
    assert!(stdout(&family).contains("view"), "{}", stdout(&family));
}

#[test]
fn should_keep_the_view_readable_under_no_color() {
    let project = decision_project(ADR_TYPE);
    write_file(
        &project,
        "decisions/ADR-001.md",
        &decision_text("ADR-001", "proposed", None),
    );

    let plain = run(&project, &["adr", "view", "ADR-001"]);
    assert_success(&plain);
    let no_color = run(&project, &["adr", "view", "ADR-001", "--no-color"]);
    assert_success(&no_color);
    assert_eq!(stdout(&no_color), stdout(&plain));
    assert!(!stdout(&no_color).contains('\u{1b}'));
}
