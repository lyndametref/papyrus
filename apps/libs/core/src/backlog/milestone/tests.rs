use crate::test_support::{TestDir, assert_json, demo_config, write_text};

use super::{Milestone, OutputFormat, ViewMode};

const FULL_MILESTONE: &str =
    include_str!("../../../../../test-fixtures/milestone/full-milestone.md");

fn parsed() -> Milestone {
    Milestone::parse(FULL_MILESTONE).expect("full milestone fixture parses")
}

#[test]
fn should_parse_the_milestone_metadata() {
    let milestone = parsed();
    assert_eq!(milestone.id, "MS-001");
    assert_eq!(milestone.title, "Full milestone");
    assert_eq!(milestone.status.as_deref(), Some("open"));
    assert_eq!(
        milestone.description.as_deref(),
        Some("A described milestone.")
    );
    assert_eq!(milestone.release.as_deref(), Some("REL-001"));
    assert_eq!(milestone.implement, ["REQ-002.008", "ADR-001"]);
    assert_eq!(milestone.labels, ["alpha", "beta"]);
    assert_eq!(milestone.references, ["REQ-002.002", "TECH-032"]);
    assert_eq!(
        milestone.created_date.as_deref(),
        Some("2026-12-01T10:00:00Z")
    );
    assert_eq!(
        milestone.updated_date.as_deref(),
        Some("2026-12-02T11:30:00Z")
    );
}

#[test]
fn should_parse_only_the_numbered_criteria_in_the_acceptance_criteria_section() {
    let milestone = parsed();
    assert_eq!(milestone.criteria.len(), 2);
    assert_eq!(milestone.criteria[0].number, 1);
    assert_eq!(milestone.criteria[0].text, "first criterion");
    assert_eq!(milestone.criteria[1].number, 2);
    assert_eq!(milestone.criteria[1].text, "second criterion");
}

#[test]
fn should_load_a_milestone_with_its_folder_prefix_and_parser_wiring() {
    let dir = TestDir::new();
    write_text(&dir, "backlog/milestones/MS-001.md", FULL_MILESTONE);

    let milestone =
        Milestone::load(dir.path(), &demo_config(), "MS-001").expect("active milestone loads");

    assert_eq!(milestone.id, "MS-001");
    assert_eq!(milestone.title, "Full milestone");
    assert_eq!(milestone.status.as_deref(), Some("open"));
}

#[test]
fn should_render_the_full_milestone_as_plain_text() {
    let rendered = parsed()
        .render(ViewMode::Full, OutputFormat::PlainText)
        .expect("plain text renders");
    assert_eq!(
        rendered,
        "MS-001: Full milestone
Status: open
Description:
A described milestone.
Acceptance criteria:
1. first criterion
2. second criterion
Release: REL-001
Implement: REQ-002.008, ADR-001
Labels: alpha, beta
References: REQ-002.002, TECH-032
Created: 2026-12-01T10:00:00Z
Updated: 2026-12-02T11:30:00Z"
    );
}

#[test]
fn should_render_the_full_milestone_as_json_values() {
    assert_json(
        parsed().render(ViewMode::Full, OutputFormat::Json),
        serde_json::json!({
            "id": "MS-001",
            "title": "Full milestone",
            "status": "open",
            "description": "A described milestone.",
            "acceptance_criteria": ["first criterion", "second criterion"],
            "release": "REL-001",
            "implement": ["REQ-002.008", "ADR-001"],
            "labels": ["alpha", "beta"],
            "references": ["REQ-002.002", "TECH-032"],
            "created_date": "2026-12-01T10:00:00Z",
            "updated_date": "2026-12-02T11:30:00Z"
        }),
    );
}

#[test]
fn should_render_only_the_identifier_title_and_criteria_for_ac_plain_text() {
    let rendered = parsed()
        .render(ViewMode::AcceptanceCriteria, OutputFormat::PlainText)
        .expect("ac plain text renders");
    assert_eq!(
        rendered,
        "MS-001: Full milestone
1. first criterion
2. second criterion"
    );
}

#[test]
fn should_render_only_id_title_and_criteria_for_ac_json() {
    assert_json(
        parsed().render(ViewMode::AcceptanceCriteria, OutputFormat::Json),
        serde_json::json!({
            "id": "MS-001",
            "title": "Full milestone",
            "acceptance_criteria": ["first criterion", "second criterion"]
        }),
    );
}
